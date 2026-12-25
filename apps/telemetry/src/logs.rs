use super::*;
use rune::{GrowthSpec, ScrollSpec};
use rune_ui::{SearchBar, SearchBarState, physics::ScrollAnchor};
use std::collections::VecDeque;
const LEVELS: [&str; 6] = ["All", "Trace", "Debug", "Info", "Warn", "Error"];
const WINDOW: usize = 10_000;
// Evict a page at once. Shifting the first key on every append makes Rune
// re-index all 10,000 keys at 30 Hz, even though only one row was added.
const PAGE: usize = 1_024;
// A sampled stream interleaves write traces with background maintenance.
// Each source supplies its own severity, operation and upper-tail latency.
const EVENTS: &[(&str, usize, &str, &str, usize)] = &[
    ("edge-gateway", 3, "POST /v1/batches", "202 Accepted", 84),
    ("ingest", 2, "Decode envelope", "codec=zstd", 68),
    ("journal", 3, "Commit segment", "quorum=3/3", 42),
    ("shard-router", 1, "Resolve partition", "cache=hit", 17),
    ("indexer", 2, "Merge postings", "index=events", 31),
    ("replicator", 3, "Apply checkpoint", "term=48", 57),
    ("auth-proxy", 1, "Validate service token", "scope=write", 9),
    ("compactor", 3, "Seal block", "tier=warm", 152),
    ("journal", 2, "Flush page cache", "fsync=ok", 42),
    ("ingest", 3, "Forward batch", "stream=metrics", 68),
    ("edge-gateway", 2, "Drain send queue", "transport=h2", 84),
    ("replicator", 1, "Receive heartbeat", "term=48", 7),
    ("indexer", 3, "Publish manifest", "schema=v6", 31),
    ("auth-proxy", 2, "Refresh signing keys", "issuer=edge", 9),
    ("shard-router", 3, "Renew lease", "ttl=30s", 17),
    ("compactor", 2, "Merge cold extents", "policy=retain", 152),
    ("ingest", 1, "Verify checksum", "crc32c=ok", 6),
];
pub(super) struct Event {
    pub level: usize,
    pub service: &'static str,
    pub message: String,
    pub node: String,
    pub trace: String,
    shard: usize,
    pub ms: usize,
}
// Keep display and search formatting identical, including separators between fields.
struct Fields {
    i: usize,
    service: &'static str,
    level: usize,
    op: &'static str,
    detail: &'static str,
    zone: &'static str,
    trace: usize,
    shard: usize,
    ms: usize,
}
fn fields(i: usize, incident: Incident) -> Fields {
    let slot = sample(i, 16);
    let trace = (i.saturating_sub(sample(i, 2) % 5)) / 2;
    let shard = sample(trace, 3) % 64;
    let zone = ["iad-03a", "iad-03b", "iad-03c"][sample(trace, 4) % 3];
    let (service, level, op, detail, tail) = match (incident, slot % 40) {
        (Incident::Alarm, 0..=3) => ("journal", 5, "Replica 07 outside quorum", "lag=92s", 116),
        (Incident::Alarm, 4..=8) => ("journal", 4, "Slow fsync on replica 07", "retry=50ms", 116),
        (Incident::Halted, 0..=22) => ("edge-gateway", 3, "Queue batch", "writes=halted", 5),
        (_, 0) => (
            "edge-gateway",
            5,
            "POST /v1/batches",
            "503 upstream reset",
            240,
        ),
        (_, 1..=3) => ("journal", 4, "Slow fsync", "retry=50ms", 83),
        _ => EVENTS[sample(i, 5) % EVENTS.len()],
    };
    let ms = if level >= 4 {
        tail
    } else {
        1 + (sample(i, 6) % tail) * (sample(i, 7) % tail) / tail
    };
    Fields {
        i,
        service,
        level,
        op,
        detail,
        zone,
        trace,
        shard,
        ms,
    }
}
impl Fields {
    fn message(&self) -> impl std::fmt::Display {
        let Self {
            i,
            service,
            op,
            detail,
            trace,
            ..
        } = *self;
        std::fmt::from_fn(move |f| {
            write!(f, "{op} · ")?;
            match service {
                "ingest" | "edge-gateway" => write!(
                    f,
                    "{detail} · batch={:06x} · rows={}",
                    sample(trace, 12) % 0xffffff,
                    128 + sample(trace, 13) % 4096
                ),
                "journal" | "replicator" => write!(
                    f,
                    "{detail} · lsn={:08x}",
                    0x8a220000 + i * 17 + sample(i, 12) % 17
                ),
                "auth-proxy" => {
                    write!(f, "{detail} · principal=svc-{:03}", sample(trace, 12) % 128)
                }
                "shard-router" => write!(f, "{detail} · map=v{} · peers=3", 134 + i / 2048),
                _ => write!(
                    f,
                    "{detail} · segment={:08x}",
                    sample(trace, 12) % 0xffffffff
                ),
            }
        })
    }
    fn node(&self) -> impl std::fmt::Display {
        std::fmt::from_fn(|f| write!(f, "{}-{:02}", self.zone, 1 + sample(self.i, 14) % 24))
    }
    fn trace(&self) -> impl std::fmt::Display {
        std::fmt::from_fn(|f| write!(f, "{:012x}", sample(self.trace, 8) & 0xffffffffffff))
    }
}
fn event(i: usize, incident: Incident) -> Event {
    let e = fields(i, incident);
    Event {
        level: e.level,
        service: e.service,
        message: e.message().to_string(),
        node: e.node().to_string(),
        trace: e.trace().to_string(),
        shard: e.shard,
        ms: e.ms,
    }
}
pub(super) fn arrival(i: usize) -> usize {
    // Sort arrivals inside each 100 ms bucket without requiring prior rows.
    let mut offsets = [
        sample(i / 3, 9) % 100,
        sample(i / 3, 10) % 100,
        sample(i / 3, 11) % 100,
    ];
    offsets.sort_unstable();
    51_510_000 + i / 3 * 100 + offsets[i % 3]
}
fn timestamp(i: usize) -> impl std::fmt::Display {
    let ms = arrival(i);
    std::fmt::from_fn(move |f| {
        write!(
            f,
            "{:02}:{:02}:{:02}.{:03}",
            ms / 3600000 % 24,
            ms / 60000 % 60,
            ms / 1000 % 60,
            ms % 1000
        )
    })
}
fn time(i: usize) -> String {
    timestamp(i).to_string()
}

// Lazy ring, bounded by the stream's retention window. No event strings or
// lowercase copies are allocated when typing, even on the first search.
struct SearchRow {
    level: usize,
    bytes: [u8; 192],
    len: usize,
}
impl SearchRow {
    fn new(i: usize, incident: Incident) -> Self {
        use std::io::Write;
        let e = fields(i, incident);
        let mut bytes = [0; 192];
        let mut dst = &mut bytes[..];
        // All fields are bounded fixture literals or fixed-width numeric IDs.
        assert!(
            write!(
                dst,
                "{} {} {} {} {} {} shard={:02} {} ms",
                timestamp(i),
                LEVELS[e.level],
                e.service,
                e.trace(),
                e.message(),
                e.node(),
                e.shard,
                e.ms
            )
            .is_ok()
        );
        let left = dst.len();
        Self {
            level: e.level,
            len: bytes.len() - left,
            bytes,
        }
    }
    fn matches(&self, level: usize, query: &[u8]) -> bool {
        (level == 0 || level == self.level)
            && (query.is_empty()
                || self.bytes[..self.len]
                    .windows(query.len())
                    .any(|w| w.eq_ignore_ascii_case(query)))
    }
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
    index: VecDeque<SearchRow>,
    incident: Incident,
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
            index: VecDeque::with_capacity(WINDOW + PAGE),
            incident: Incident::Clear,
            delivered: 0,
        }
    }
}
impl Stream {
    pub fn incident(&mut self, incident: Incident) {
        self.index.clear();
        self.incident = incident;
        self.filter();
    }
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
        self.index.is_empty()
            || self.index[i - self.first].matches(self.level, self.search.query().as_bytes())
    }
    fn filter(&mut self) {
        if self.level == 0 && self.search.query().is_empty() {
            self.index.clear();
        } else if self.index.is_empty() {
            self.index
                .extend((self.first..self.next).map(|i| SearchRow::new(i, self.incident)));
        }
        self.reading = None;
        self.rows.clear();
        for i in self.first..self.next {
            if self.matches(i) {
                self.rows.push_back(i);
            }
        }
        self.revision += 1;
        self.anchor.jump_to_bottom();
    }
    fn append(&mut self, n: usize) {
        let end = self.next + n;
        let mut added = 0;
        let indexed = self.level != 0 || !self.search.query().is_empty();
        if end - self.first >= WINDOW + PAGE {
            let first = end - WINDOW;
            self.index
                .drain(..(first - self.first).min(self.index.len()));
            self.first = first;
            while self.rows.front().is_some_and(|i| *i < self.first) {
                self.rows.pop_front();
            }
        }
        for i in self.next..end {
            if indexed {
                self.index.push_back(SearchRow::new(i, self.incident));
            }
            if self.matches(i) {
                self.rows.push_back(i);
                added += 1;
            }
        }
        self.next = end;
        self.anchor.appended(added);
    }
    pub fn tick(&mut self, elapsed: f64) -> bool {
        let due = (elapsed * 30.) as usize;
        let n = due.saturating_sub(self.delivered);
        self.delivered = due;
        if n > 0 {
            if n > WINDOW {
                self.next += n - WINDOW;
                self.first = self.next;
                self.rows.clear();
                self.index.clear();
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
fn line(p: Paint, i: usize, incident: Incident, wide: bool) -> El {
    let e = event(i, incident);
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
        .child(cell(time(i), 112., p.muted()))
        .child(cell(LEVELS[e.level].to_uppercase(), 64., ink))
        .child(cell(e.service.into(), 116., p.text()))
        .child(
            row()
                .key(format!("trace-{i}"))
                .role("link")
                .label(e.trace.clone())
                .focusable(true)
                .focus_ring(1., 1., p.accent())
                .h(25.)
                .center_y()
                .hover(p.k.c.hover)
                .child(cell(e.trace.clone(), 116., p.muted()))
                .on_press(move |s: &mut App| {
                    // A trace can only include neighbours within five event slots.
                    let rows = (i.saturating_sub(5)..=(i + 5).min(s.stream.next - 1))
                        .map(|j| (j, event(j, incident)))
                        .filter(|(_, row)| row.trace == e.trace)
                        .collect::<Vec<_>>();
                    s.trace.open_events(i, rows);
                    s.go("waterfall")
                }),
        )
        .child(
            text(e.message)
                .font(font)
                .color(p.text())
                .grow(1.)
                .min_w(0.)
                .truncate(),
        )
        .children(wide.then(|| cell(e.node, 94., p.muted())))
        .child(
            row()
                .w(68.)
                .justify_end()
                .child(text(format!("{:02}", e.shard)).font(font).color(p.muted())),
        )
        .child(
            row().w(88.).justify_end().child(
                text(format!("{} ms", e.ms))
                    .font(font)
                    .color(if e.level >= 4 { ink } else { p.text() }),
            ),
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
        .placeholder("Filter events")
        .on_change(|s, _| s.stream.filter())
        .build(p);
    let toolbar = row()
        .w_full()
        .px(20.)
        .h(58.)
        .center_y()
        .child(tabs.shrink().min_w(0.))
        .child(space())
        .child(search);
    let header = row()
        .px(20.)
        .h(38.)
        .center_y()
        .w_full()
        .child(tag(p, "TIME UTC").w(112.))
        .child(tag(p, "LEVEL").w(64.))
        .child(tag(p, "SERVICE").w(116.))
        .child(tag(p, "TRACE ID").w(116.))
        .child(tag(p, "MESSAGE").grow(1.))
        .children((w > 1080.).then(|| tag(p, "NODE").w(94.)))
        .child(row().w(68.).justify_end().child(tag(p, "SHARD")))
        .child(row().w(88.).justify_end().child(tag(p, "LATENCY")));
    let rows = col()
        .key("events")
        .w_full()
        .growth(GrowthSpec::default())
        .virtual_rows_version((
            stream.revision,
            stream.visible().front().copied(),
            p.theme.id(),
            p.dark(),
            p.density,
            w > 1080.,
        ))
        .virtual_rows_append_only()
        .virtual_rows(
            stream.visible().len(),
            27.,
            |s: &App, i| format!("event-{}", s.stream.visible()[i]).into(),
            move |s: &App, i| line(p, s.stream.visible()[i], s.stream.incident, w > 1080.),
        );
    let viewport = col()
        .key(format!("tail-{}", stream.revision))
        .w_full()
        .grow(1.)
        .min_h(0.)
        .scroll(ScrollSpec { stick_bottom: true })
        .on_at_bottom(|s: &mut App, at| s.stream.follow(at))
        .child(rows);
    let retained = stream.next - stream.first;
    let capacity = WINDOW + PAGE;
    let usage = format!("BUFFER · {} / {}", grouped(retained), grouped(capacity));
    let ring = rune_ui::ProgressRing::new("retention", retained as f32 / capacity as f32)
        .label("Log buffer utilization")
        .build(p);
    let footer = row()
        .w_full()
        .px(20.)
        .h(44.)
        .center_y()
        .gap(18.)
        .child(tag(
            p,
            format!("{} EVENTS", grouped(stream.visible().len())),
        ))
        .child(row().center_y().gap(8.).child(ring).child(tag(p, usage)))
        .child(space())
        .child(if sticky.at_bottom {
            text(if s.playing.is_some() {
                "Replaying · 30/s"
            } else {
                "Paused"
            })
            .font(p.strong())
            .color(p.success())
        } else {
            Button::new(if sticky.unseen_count == 0 {
                "Jump to latest".into()
            } else {
                format!("{} new · Jump to latest", grouped(sticky.unseen_count))
            })
            .key("jump")
            .on_press_tx(|s: &mut App, tx| {
                s.stream.reading = None;
                s.stream.anchor.jump_to_bottom();
                tx.scroll_to_bottom_instant(format!("tail-{}", s.stream.revision));
            })
            .build(p)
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
    fn replay_has_ordered_arrivals_and_incident_specific_faults() {
        for i in WINDOW - 100..WINDOW {
            assert!(time(i) <= time(i + 1));
        }
        let tail = WINDOW - 18..WINDOW;
        assert!(tail.clone().any(|i| event(i, Incident::Clear).level == 5));
        for level in [4, 5] {
            assert!(tail.clone().any(|i| {
                let e = event(i, Incident::Alarm);
                e.service == "journal" && e.level == level && e.message.contains("07")
            }));
        }
    }

    #[test]
    fn index_matches_display_including_cross_field_queries() {
        for incident in [Incident::Clear, Incident::Alarm, Incident::Halted] {
            for i in 0..512 {
                let e = event(i, incident);
                let text = format!(
                    "{} {} {} {} {} {} shard={:02} {} ms",
                    time(i),
                    LEVELS[e.level],
                    e.service,
                    e.trace,
                    e.message,
                    e.node,
                    e.shard,
                    e.ms
                );
                let row = SearchRow::new(i, incident);
                assert_eq!(&row.bytes[..row.len], text.as_bytes());
                assert!(row.matches(e.level, text.to_ascii_uppercase().as_bytes()));
                assert!(!row.matches(e.level + 1, b""));
                assert!(row.matches(0, b" SHARD="));
            }
        }
    }

    #[test]
    fn search_index_tracks_eviction_replay_jumps_and_incidents() {
        let mut stream = Stream::default();
        stream.search.edit.text = "WrItEs=HALTED".into();
        stream.filter();
        assert!(stream.rows.is_empty());
        stream.incident(Incident::Halted);
        assert!(!stream.rows.is_empty());
        stream.append(PAGE);
        stream.tick(1000.);
        stream.append(3);
        assert_eq!(stream.index.len(), stream.next - stream.first);
        for i in stream.first..stream.next {
            let e = event(i, Incident::Halted);
            assert_eq!(stream.matches(i), e.message.contains("writes=halted"));
        }
        stream.search.edit.text.clear();
        stream.filter();
        assert_eq!(stream.rows.len(), stream.next - stream.first);
    }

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
