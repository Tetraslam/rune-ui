use super::*;
use rune::{GrowthSpec, ScrollSpec};
use rune_ui::{SearchBar, SearchBarState, physics::ScrollAnchor};
use std::collections::VecDeque;
const LEVELS: [&str; 6] = ["All", "Trace", "Debug", "Info", "Warn", "Error"];
const WINDOW: usize = 10_000;
// Evict a page at once. Shifting the first key on every append makes Rune
// re-index all 10,000 keys at 30 Hz, even though only one row was added.
const PAGE: usize = 1_024;
const EVENTS: [(&str, &str); 12] = [
    ("edge-gateway", "POST /v1/batches   202 Accepted"),
    ("ingest", "Decoded envelope   codec=zstd"),
    ("journal", "Committed segment   quorum=3/3"),
    ("shard-router", "Resolved partition   zone=iad-03b"),
    ("indexer", "Merged posting lists   target=events"),
    ("replicator", "Applied checkpoint   peer=iad-03c"),
    ("auth-proxy", "Validated service token   scope=write"),
    ("compactor", "Sealed block   tier=warm"),
    ("journal", "Flushed page cache   fsync=ok"),
    ("ingest", "Forwarded batch   stream=metrics"),
    ("edge-gateway", "Drained queue   transport=h2"),
    ("replicator", "Heartbeat received   term=48"),
];
struct Event {
    level: usize,
    service: &'static str,
    message: &'static str,
}
fn event(i: usize) -> Event {
    let (service, message) = EVENTS[(i * 7 + i / 7) % EVENTS.len()];
    match i % 53 {
        31 => Event {
            level: 5,
            service: "edge-gateway",
            message: "POST /v1/batches   503 upstream reset",
        },
        5 | 17 | 42 => Event {
            level: 4,
            service: "journal",
            message: "Slow fsync   retry scheduled in 50 ms",
        },
        _ => Event {
            level: [3, 2, 3, 1, 3, 3, 2][i % 7],
            service,
            message,
        },
    }
}
fn time(i: usize) -> String {
    let ms = 51_510_000 + i * 100 / 3;
    format!(
        "{:02}:{:02}:{:02}.{:03}",
        ms / 3600000 % 24,
        ms / 60000 % 60,
        ms / 1000 % 60,
        ms % 1000
    )
}
fn trace(i: usize) -> String {
    format!("{:08x}", (i / 4).wrapping_mul(0x9e3779b9) as u32)
}
fn message(i: usize, e: &Event) -> String {
    format!(
        "{}   shard={:02}   {} ms",
        e.message,
        i % 32,
        1 + i * 17 % 89
    )
}
pub(super) struct Stream {
    pub search: SearchBarState,
    level: usize,
    rows: VecDeque<usize>,
    first: usize,
    next: usize,
    reading: Option<VecDeque<usize>>,
    anchor: ScrollAnchor,
    revision: u64,
    query: String,
    start: Option<f64>,
    delivered: usize,
}
impl Default for Stream {
    fn default() -> Self {
        let mut anchor = ScrollAnchor::default();
        anchor.sticky.enabled = true;
        anchor.sticky.at_bottom = true;
        Self {
            search: Default::default(),
            level: 0,
            rows: (0..WINDOW).collect(),
            first: 0,
            next: WINDOW,
            reading: None,
            anchor,
            revision: 0,
            query: String::new(),
            start: None,
            delivered: 0,
        }
    }
}
impl Stream {
    fn visible(&self) -> &VecDeque<usize> {
        self.reading.as_ref().unwrap_or(&self.rows)
    }
    fn follow(&mut self, at: bool) {
        self.anchor.user_scroll(f32::from(at), 1., !at);
        if at {
            self.reading = None;
        } else if self.reading.is_none() {
            // Freeze just the IDs. No unbounded backlog while a reader is away.
            self.reading = Some(self.rows.clone());
        }
    }
    fn matches(&self, i: usize) -> bool {
        let e = event(i);
        (self.level == 0 || self.level == e.level)
            && (self.query.is_empty()
                || format!(
                    "{} {} {} {} {}",
                    time(i),
                    LEVELS[e.level],
                    e.service,
                    trace(i),
                    message(i, &e)
                )
                .to_ascii_lowercase()
                .contains(&self.query))
    }
    fn filter(&mut self) {
        self.query = self.search.query().to_ascii_lowercase();
        self.reading = None;
        self.rows = (self.first..self.next)
            .filter(|i| self.matches(*i))
            .collect();
        self.revision += 1;
        self.anchor.jump_to_bottom();
    }
    fn append(&mut self, n: usize) {
        let end = self.next + n;
        let mut added = 0;
        for i in self.next..end {
            if self.matches(i) {
                self.rows.push_back(i);
                added += 1;
            }
        }
        self.next = end;
        self.anchor.appended(added);
        if end - self.first >= WINDOW + PAGE {
            self.first = end - WINDOW;
            while self.rows.front().is_some_and(|i| *i < self.first) {
                self.rows.pop_front();
            }
        }
    }
    pub fn tick(&mut self, now: f64, tx: &mut Tx) -> bool {
        let start = *self.start.get_or_insert(now);
        let due = ((now - start) * 30.) as usize;
        tx.wake_at(start + (due + 1) as f64 / 30.);
        let n = due.saturating_sub(self.delivered);
        self.delivered = due;
        if n > 0 {
            if n > WINDOW {
                self.next += n - WINDOW;
                self.first = self.next;
                self.rows.clear();
            }
            self.append(n.min(WINDOW));
        }
        // Native stick_bottom performs the offset change atomically with layout.
        if let Some((revision, _)) = self.anchor.pending() {
            self.anchor.complete(*revision);
        }
        n > 0
    }
}
fn line(p: Paint, i: usize, w: f32) -> El {
    let e = event(i);
    let ink = match e.level {
        5 => p.danger(),
        4 => p.warning(),
        3 => p.success(),
        _ => p.muted(),
    };
    let font = rune::TextStyle {
        size: 12.,
        line_height: 18.,
        ..p.mono()
    };
    let cell = |s: String, w: f32, ink| text(s).font(font).w(w).color(ink).truncate();
    row()
        .key(format!("event-{i}"))
        .h(27.)
        .w_full()
        .center_y()
        .px(20.)
        .hover(p.k.c.hover)
        .child(cell(time(i), 128., p.muted()))
        .child(cell(LEVELS[e.level].to_uppercase(), 80., ink))
        .child(cell(e.service.into(), 148., p.accent()))
        .children((w > 1000.).then(|| cell(trace(i), 112., p.muted())))
        .child(
            text(message(i, &e))
                .font(font)
                .color(p.text())
                .grow(1.)
                .min_w(0.)
                .truncate(),
        )
}
pub(super) fn body(s: &App, p: Paint, w: f32) -> El {
    let stream = &s.stream;
    let sticky = &stream.anchor.sticky;
    let tabs = TabBar::new(
        "level",
        LEVELS.map(|t| TabItem::new(t, t)).into(),
        LEVELS[stream.level],
    )
    .on_pick(|s: &mut App, t| {
        s.stream.level = LEVELS.iter().position(|v| *v == t).unwrap_or_default();
        s.stream.filter();
    })
    .build(p);
    let search = SearchBar::new("filter", &stream.search, |s: &mut App| &mut s.stream.search)
        .width((w * 0.28).min(420.))
        .always_open(true)
        .placeholder("Filter events   /")
        .on_change(|s, _| s.stream.filter())
        .build(p);
    let toolbar = row()
        .w_full()
        .px(20.)
        .h(58.)
        .center_y()
        .child(el().w(490.).child(tabs))
        .child(space())
        .child(search);
    let header = row()
        .px(20.)
        .h(38.)
        .center_y()
        .w_full()
        .child(tag(p, "TIME  /  UTC").w(128.))
        .child(tag(p, "LEVEL").w(80.))
        .child(tag(p, "SERVICE").w(148.))
        .children((w > 1000.).then(|| tag(p, "TRACE ID").w(112.)))
        .child(tag(p, "EVENT"));
    let rows = col()
        .key("events")
        .w_full()
        .growth(GrowthSpec::default())
        .virtual_rows_version((
            stream.revision,
            stream.visible().front().copied(),
            s.theme.id(),
            s.dark,
            w > 1000.,
        ))
        .virtual_rows_append_only()
        .virtual_rows(
            stream.visible().len(),
            27.,
            |s: &App, i| format!("event-{}", s.stream.visible()[i]).into(),
            move |s: &App, i| line(p, s.stream.visible()[i], w),
        );
    let viewport = col()
        .key(format!("tail-{}", stream.revision))
        .w_full()
        .grow(1.)
        .min_h(0.)
        .scroll(ScrollSpec { stick_bottom: true })
        .on_at_bottom(|s: &mut App, at| s.stream.follow(at))
        .child(rows);
    let footer = row()
        .w_full()
        .px(20.)
        .h(44.)
        .center_y()
        .gap(18.)
        .child(tag(p, format!("{} EVENTS", stream.visible().len())))
        .child(space())
        .child(if sticky.at_bottom {
            text("Live   /   30 events per second")
                .font(p.strong())
                .color(p.success())
        } else {
            action(
                p,
                "jump",
                format!("{} new   ·   Jump to live", sticky.unseen_count),
                |s, tx| {
                    s.stream.reading = None;
                    s.stream.anchor.jump_to_bottom();
                    tx.scroll_to_bottom_instant(format!("tail-{}", s.stream.revision));
                },
            )
        });
    col()
        .w_full()
        .h_full()
        .child(toolbar)
        .child(rule(p))
        .child(header)
        .child(rule(p))
        .children(stream.visible().is_empty().then(|| {
            row()
                .w_full()
                .h(100.)
                .center()
                .child(tag(p, "No events match this filter"))
        }))
        .child(viewport)
        .child(rule(p))
        .child(footer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eviction_keeps_the_readers_snapshot_until_reattachment() {
        let mut stream = Stream::default();
        stream.follow(false);
        for _ in 0..12 {
            stream.append(PAGE);
        }
        assert_eq!(stream.visible().front(), Some(&0));
        assert_eq!(stream.visible().back(), Some(&(WINDOW - 1)));
        assert_eq!(stream.rows.len(), WINDOW);
        assert_eq!(stream.anchor.sticky.unseen_count, PAGE * 12);
        stream.follow(true);
        assert_eq!(stream.visible().front(), Some(&(PAGE * 12)));
        assert_eq!(stream.anchor.sticky.unseen_count, 0);
    }
}
