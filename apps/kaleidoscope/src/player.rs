use super::*;
use rune::{El, Icon, ScrollSpec, col, el, icon, row, text};
use rune_ui::{controls_extra::ReorderList, physics::Detent};
macro_rules! glyph {
    ($name:ident,$path:literal) => {
        pub static $name: Icon = Icon {
            name: stringify!($name),
            view: 24.,
            body: concat!("<path fill=\"currentColor\" d=\"", $path, "\"/>"),
        };
    };
}
glyph!(PLAY, "M7.5 3L22.5 12 7.5 21Z");
glyph!(PAUSE, "M5 4H10V20H5ZM14 4H19V20H14Z");
glyph!(PREV, "M4 5H7V19H4ZM19 5V19L8 12Z");
glyph!(NEXT, "M17 5H20V19H17ZM5 5V19L16 12Z");
glyph!(
    SOUND,
    "M2 9H6L12 4V20L6 15H2ZM15 7Q21 12 15 17V14Q17 12 15 10ZM18 4Q28 12 18 20V17Q24 12 18 7Z"
);
pub struct Player {
    pub id: usize,
    pub playing: bool,
    last: Option<f64>,
    volume: f32,
    mute: bool,
    scrub: ScrubberState,
}
impl Default for Player {
    fn default() -> Self {
        Self {
            id: 0,
            playing: false,
            last: None,
            volume: 0.68,
            mute: false,
            scrub: Default::default(),
        }
    }
}
impl Library {
    pub fn position(&self) -> f32 {
        self.editions[self.player.id].position
    }
    pub(super) fn toggle(&mut self) {
        if self.position() >= duration(self.player.id) {
            self.seek(0.)
        }
        self.player.playing = !self.player.playing;
        self.player.last = None
    }
    pub(super) fn play(&mut self, id: usize) {
        self.player.id = id;
        self.player.playing = false;
        self.toggle();
        self.queue.retain(|&i| i != id);
        self.refresh()
    }
    pub(super) fn seek(&mut self, t: f32) {
        let id = self.player.id;
        let old = self.position();
        let end = duration(id);
        let next = t.clamp(0., end);
        self.editions[id].position = next;
        if (old == 0.) != (next == 0.) || (old == end) != (next == end) {
            self.refresh()
        }
    }
    fn chapter(&mut self, forward: bool) {
        let length = duration(self.player.id);
        let pos = self.position();
        if forward {
            if let Some((_, v)) = CHAPTERS.iter().find(|(_, v)| v * length > pos + 0.1) {
                self.seek(v * length)
            } else {
                self.finish()
            }
        } else {
            self.seek(
                CHAPTERS
                    .iter()
                    .rev()
                    .find(|(_, v)| v * length < pos - 2.)
                    .map_or(0., |(_, v)| v * length),
            )
        }
    }
    fn finish(&mut self) {
        self.seek(duration(self.player.id));
        if let Some(&next) = self.queue.first() {
            self.play(next)
        } else {
            self.player.playing = false
        }
    }
}
const PLAYBACK: rune::WakeKey = rune::WakeKey::new(0x706c6179);
pub fn tick(s: &mut Library, now: f64, tx: &mut Tx) -> bool {
    let changed =
        s.ws.tick(now, tx, &mut [&mut s.player.scrub, &mut s.preview]);
    if !s.player.playing || s.player.scrub.dragging {
        s.player.last = None;
        tx.cancel_wake(PLAYBACK);
        return changed;
    }
    let last = s.player.last.unwrap_or(now);
    let old = s.position();
    let pos = (f64::from(old) + (now - last).max(0.)) as f32;
    if pos >= duration(s.player.id) {
        s.finish();
        if s.player.playing {
            s.player.last = Some(now);
            tx.wake_at_key(PLAYBACK, now + 1. - f64::from(s.position().fract()));
        } else {
            tx.cancel_wake(PLAYBACK);
        }
        return true;
    }
    s.seek(pos);
    // Carry forward only the time actually represented by the f32 position.
    // Frequent pointer polls during a long film must not accumulate rounding drift.
    let represented = last + f64::from(pos - old);
    s.player.last = Some(represented);
    tx.wake_at_key(PLAYBACK, represented + 1. - f64::from(pos.fract()));
    changed || old.trunc() != pos.trunc() || (old == 0. && pos > 0.)
}
fn timeline(s: &Library, p: Paint, w: f32) -> El {
    let len = duration(s.player.id);
    let marks = CHAPTERS.map(|(label, fraction)| Detent {
        label,
        value: len * fraction,
        capture_pt: 5.,
    });
    TimeScrubber::new("timeline", &s.player.scrub, |s: &mut Library| {
        &mut s.player.scrub
    })
    .value(s.position())
    .duration(len)
    .keyboard_step(10.)
    .width(w)
    .detents(&marks)
    .on_seek(Library::seek)
    .on_toggle(Library::toggle)
    .preview_size(140., 126.)
    .preview(|t| {
        let chapter = marks
            .iter()
            .rev()
            .find(|d| d.value <= t)
            .map_or("", |d| d.label);
        col()
            .key("seek-preview")
            .center()
            .child(
                art::still(s.player.id, true)
                    .size(128., 72.)
                    .clip_rounded(p.round(4.)),
            )
            .child(text(stamp(t)).font(p.tabular(p.strong())).color(p.text()))
            .child(text(chapter).font(p.meta()).color(p.muted()))
    })
    .build(p)
    .a11y_value(stamp(s.position()))
    // The transport shares a rounded thumb with the volume control. The SDK
    // playhead underneath still handles the detent pulse and every input path.
    .child(
        el().key("thumb")
            .absolute((w * s.position() / len - 2.).clamp(0., w - 4.), 6.)
            .size(4., 16.)
            .radius(p.round(2.))
            .fill(p.text())
            .inert()
            .a11y_hidden(),
    )
}
fn queue(s: &Library, p: Paint, layer: &mut Vec<El>) -> El {
    let mut rows = ReorderList::new("up-next-list", 56.);
    for &id in s.queue.iter().filter(|_| s.queue_open) {
        let item = row()
            .key(format!("next-{id}"))
            .gap(10.)
            .center_y()
            .h(52.)
            .child(
                art::still(id, true)
                    .size(68., 38.)
                    .clip_rounded(p.round(4.)),
            )
            .child(
                col()
                    .grow(1.)
                    .min_w(0.)
                    .child(
                        text(&s.editions[id].title)
                            .font(p.strong())
                            .color(p.text())
                            .truncate(),
                    )
                    .child(
                        text(format!("{} · {} min", FILMS[id].year, FILMS[id].minutes))
                            .font(p.tabular(p.meta()))
                            .color(p.muted()),
                    ),
            )
            .focusable(true)
            .focus_ring(1., 0., p.accent())
            .hover(p.k.c.hover)
            .on_press(move |s: &mut Library| {
                s.play(id);
                s.queue_open = false
            })
            .child(
                Button::icon_only(
                    format!("remove-{id}"),
                    &icons::CLOSE,
                    format!("Remove {}", s.editions[id].title),
                )
                .on_press(move |s: &mut Library| {
                    s.queue.retain(|i| *i != id);
                    s.refresh()
                })
                .build(p),
            );
        rows = rows.item(id.to_string(), &s.editions[id].title, item);
    }
    let mut list = rows
        .build(p, |s: &mut Library, key, next| {
            let Ok(id) = key.parse::<usize>() else { return };
            if let Some(i) = s.queue.iter().position(|v| *v == id) {
                s.queue.remove(i);
                s.queue.insert(next.min(s.queue.len()), id);
                s.refresh();
            }
        })
        .max_h(358.)
        .scroll(ScrollSpec::default());
    // Keep the SDK grip key (drag focus target), expose the stable host hit box too.
    for (row, id) in list.children.iter_mut().zip(&s.queue) {
        let [grip, content] = row.children.as_mut_slice() else {
            continue;
        };
        // Alt+arrow remains available both on the title and on the grip.
        if let Some(keys) = grip.cold.focus.key.clone() {
            *content = std::mem::replace(content, el()).on_key_handler(rune::KeyHandler(keys));
        }
        *grip = el()
            .key(format!("reorder-{id}"))
            .child(std::mem::replace(grip, el()).role("button").h(40.));
    }
    if s.queue.is_empty() {
        list = list.child(
            text("Choose a title and press Q to add it.")
                .font(p.row_title())
                .color(p.muted()),
        )
    }
    let minutes: usize = s.queue.iter().map(|&id| FILMS[id].minutes).sum();
    let mut header = row().w_full().center_y().child(
        col()
            .grow(1.)
            .child(text("Up Next").font(p.strong()).color(p.text()))
            .child(
                text(format!(
                    "{} {} · {}h {:02}m",
                    s.queue.len(),
                    if s.queue.len() == 1 {
                        "title"
                    } else {
                        "titles"
                    },
                    minutes / 60,
                    minutes % 60
                ))
                .font(p.tabular(p.meta()))
                .color(p.muted()),
            ),
    );
    if !s.queue.is_empty() {
        header = header.child(
            Button::new("Clear")
                .key("clear-queue")
                .label("Clear queue")
                .tone(ButtonTone::Ghost)
                .size(ButtonSize::Small)
                .on_press(|s: &mut Library| {
                    s.queue.clear();
                    s.refresh()
                })
                .build(p),
        );
    }
    let start = layer.len();
    let trigger = Popover::new("up-next")
        .label("Up Next")
        .placement(popover::Placement::TopEnd)
        .width(350.)
        .child(header)
        .non_blocking_dismiss(true)
        .trigger(
            row()
                .h(34.)
                .px(8.)
                .gap(7.)
                .center_y()
                .radius(p.round(6.))
                .hover(p.k.c.hover)
                .focusable(true)
                .on_press(Library::toggle_queue)
                .child(icon(&icons::LAYERS, 17.).color(p.text()))
                .child(
                    text(format!("Up Next  {}", s.queue.len()))
                        .font(p.strong())
                        .color(p.text()),
                ),
        )
        .child(list)
        .open(s.queue_open)
        .on_close(|s: &mut Library| s.queue_open = false)
        .build(p.k, layer);
    view::float_surfaces(p, &mut layer[start..]);
    trigger
}
pub fn dock(s: &Library, p: Paint, width: f32, layer: &mut Vec<El>) -> El {
    let id = s.player.id;
    let playing = s.player.playing;
    let compact = width < 1050.;
    let w = (width - if compact { 652. } else { 784. }).max(124.);
    let info = row()
        .gap(12.)
        .center_y()
        .w(if compact { 144. } else { 208. })
        .on_press(move |s: &mut Library| {
            s.go(usize::from(id >= SERIES));
            s.pick(id, false, false);
            s.detail.open = true
        })
        .child(
            art::still(id, false)
                .size(38., 57.)
                .clip_rounded(p.round(4.)),
        )
        .child(
            col()
                .grow(1.)
                .min_w(0.)
                .child(
                    text(&s.editions[id].title)
                        .truncate()
                        .font(p.strong())
                        .color(p.text()),
                )
                .child(
                    text(if playing { "Playing" } else { "Paused" })
                        .font(p.meta())
                        .color(p.muted()),
                ),
        );
    let clock = |t| {
        text(stamp(t))
            .font(p.tabular(p.meta()))
            .color(p.muted())
            .nowrap()
    };
    let (glyph, label) = if playing {
        (&PAUSE, "Pause")
    } else {
        (&PLAY, "Play")
    };
    let play = Button::icon_only("play-pause", glyph, label)
        .circle()
        .tone(ButtonTone::Primary)
        .on_press(Library::toggle)
        .build(p)
        .size(40., 40.)
        .radius(p.round(20.));
    let mute = if s.player.mute { "Unmute" } else { "Mute" };
    let opacity = match p.spec.surface_style {
        SurfaceStyle::SoftBloom => 0.64,
        SurfaceStyle::BevelClassic | SurfaceStyle::PixelStep | SurfaceStyle::HardOffset => 1.,
        _ => 0.84,
    };
    surface::apply_fill(
        row(),
        p,
        SurfaceLevel::Panel,
        0.,
        p.spec.bg_panel.alpha(opacity),
    )
    .key("transport")
    .h(84.)
    .w_full()
    .px(20.)
    .gap(if compact { 4. } else { 10. })
    .center_y()
    .child(info)
    .child(
        Button::icon_only("Previous chapter", &PREV, "Previous chapter")
            .on_press(|s: &mut Library| s.chapter(false))
            .build(p),
    )
    .child(play)
    .child(
        Button::icon_only("Next chapter", &NEXT, "Next chapter")
            .on_press(|s: &mut Library| s.chapter(true))
            .build(p),
    )
    .child(el().grow(1.))
    .child(clock(s.position()))
    .child(timeline(s, p, w))
    .child(clock(duration(id)))
    .child(el().grow(1.))
    .child(
        Button::icon_only(mute, &SOUND, mute)
            .on_press(|s: &mut Library| s.player.mute = !s.player.mute)
            .build(p),
    )
    .child(
        Slider::new("volume", if s.player.mute { 0. } else { s.player.volume })
            .label("Volume")
            .hide_label()
            .width(if compact { 68. } else { 94. })
            .on_change(|s: &mut Library, v, _| {
                s.player.volume = v;
                s.player.mute = false
            })
            .build_paint(p.with_reduced_motion(true))
            .press_offset(0., 0.),
    )
    .child(queue(s, p, layer))
}
