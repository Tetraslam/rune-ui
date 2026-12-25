use super::*;
use rune::{Drag, El, Icon, Phase, ScrollSpec, col, el, icon, row, text};
use rune_ui::physics::{Detent, Hitstop};
macro_rules! glyph {
    ($name:ident,$path:literal) => {
        pub static $name: Icon = Icon {
            name: stringify!($name),
            view: 24.,
            body: concat!("<path fill=\"currentColor\" d=\"", $path, "\"/>"),
        };
    };
}
glyph!(PLAY, "M6 3L21 12 6 21Z");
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
    hit: Hitstop,
    dragging: bool,
    hover: Option<f32>,
}
impl Default for Player {
    fn default() -> Self {
        Self {
            id: 0,
            playing: false,
            last: None,
            volume: 0.68,
            mute: false,
            hit: Hitstop::default(),
            dragging: false,
            hover: None,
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
    fn scrub(&mut self, d: &mut Drag, tx: &mut Tx, reduced: bool) {
        let len = duration(self.player.id);
        if d.cancelled() {
            self.seek(d.data);
            self.player.dragging = false;
            return;
        }
        if matches!(d.phase, Phase::Down) {
            tx.focus("timeline", true);
            d.data = self.position();
            self.player.dragging = true
        }
        let w = d.w.max(1.);
        let marks = CHAPTERS.map(|(label, v)| Detent {
            label,
            value: v * w,
            capture_pt: 5.,
        });
        let mods = d.press_mods();
        let raw = if mods.shift {
            d.data / len * w + d.dx * 0.1
        } else {
            d.x
        };
        let snap =
            self.player
                .hit
                .evaluate(raw, &marks, mods.alt || mods.shift, tx.clock(), reduced);
        self.seek(len * (snap.value / w));
        self.player.hover = Some(self.position() / len);
        if matches!(d.phase, Phase::Up) {
            self.player.dragging = false
        }
    }
}
pub fn tick(s: &mut Library, now: f64, tx: &mut Tx) -> bool {
    let changed = TickGroup([&mut s.toasts, &mut s.player.hit, &mut s.preview]).tick(now, tx);
    if !s.player.playing || s.player.dragging {
        s.player.last = None;
        return changed;
    }
    let delta = now - s.player.last.replace(now).unwrap_or(now);
    let pos = s.position() + delta.max(0.) as f32;
    if pos >= duration(s.player.id) {
        s.finish()
    } else {
        s.seek(pos)
    }
    tx.wake_at(now + 0.1);
    true
}
fn timeline(s: &Library, p: Paint, w: f32) -> El {
    let len = duration(s.player.id);
    let x = w * s.position() / len;
    let mut rail = el()
        .key("timeline")
        .role("slider")
        .label("Seek")
        .range_value(s.position() as f64, 0., len as f64)
        .range_step(10.)
        .on_set_value(|s: &mut Library, v, _| s.seek(v as f32))
        .focusable(true)
        .focus_ring(1., 1., p.accent())
        .size(w, 28.)
        .on_drag(move |s: &mut Library, d: &mut Drag, tx: &mut Tx| s.scrub(d, tx, p.reduced_motion))
        .on_pointer_move_local(|s: &mut Library, ev: rune::PointerEvent, _: &mut Tx| {
            if !s.player.dragging {
                s.player.hover = Some((ev.x / ev.w.max(1.)).clamp(0., 1.))
            }
        })
        .on_hover_change(|s: &mut Library, over, _| {
            if !over {
                s.player.hover = None
            }
        })
        .on_key(|s: &mut Library, e, _| {
            let t = s.position();
            match e.key {
                Key::Left => s.seek(t - 10.),
                Key::Right => s.seek(t + 10.),
                Key::Text(ref t) if t == " " => s.toggle(),
                Key::Home => s.seek(0.),
                Key::End => s.seek(duration(s.player.id)),
                _ => return false,
            }
            true
        })
        .child(
            el().absolute(0., 12.)
                .size(w, 4.)
                .radius(2.)
                .fill(p.text().alpha(0.23)),
        )
        .child(
            el().absolute(0., 12.)
                .size(x, 4.)
                .radius(2.)
                .fill(p.accent()),
        );
    for (_, v) in &CHAPTERS[1..] {
        let tick = el()
            .absolute(w * v - 1., 10.)
            .size(2., 8.)
            .fill(p.text().alpha(0.68));
        // The played portion can invert the polarity of the rail.
        rail = rail.child(if w * v < x {
            tick.child(
                el().absolute(0., 2.)
                    .size(2., 4.)
                    .fill(ornament::ink_on(p, p.accent())),
            )
        } else {
            tick
        });
    }
    if let Some(t) = s.player.hover {
        let name = CHAPTERS
            .iter()
            .rev()
            .find(|(_, at)| *at <= t)
            .map_or("", |v| v.0);
        rail = rail.child(
            col()
                .key("seek-preview")
                .absolute((t * w - 70.).clamp(0., (w - 140.).max(0.)), -130.)
                .w(140.)
                .h(126.)
                .radius(p.round(7.))
                .fill(p.spec.bg_card)
                .border(1., p.spec.border_strong)
                .center()
                .inert()
                .child(
                    art::still(s.player.id, true)
                        .size(128., 72.)
                        .clip_rounded(p.round(4.)),
                )
                .child(
                    text(stamp(t * len))
                        .font(p.tabular(p.strong()))
                        .color(p.text()),
                )
                .child(text(name).font(p.meta()).color(p.muted())),
        )
    }
    let r = 6. + s.player.hit.pulse * 2.;
    rail.child(
        el().key("seek-thumb")
            .absolute(x - r, 14. - r)
            .size(r * 2., r * 2.)
            .radius(r)
            .fill(p.accent())
            .border(1., p.spec.bg_card),
    )
}
fn queue(s: &Library, p: Paint, layer: &mut Vec<El>) -> El {
    let mut list = col()
        .w_full()
        .gap(4.)
        .max_h(358.)
        .scroll(ScrollSpec::default());
    if s.queue.is_empty() {
        list = list.child(
            text("Choose a title and press Q to add it.")
                .font(p.row_title())
                .color(p.muted()),
        )
    }
    let open = s.layers.hit("queue").is_some();
    for (index, &id) in s.queue.iter().enumerate().filter(|_| open) {
        let item = row()
            .key(format!("next-{id}"))
            .gap(10.)
            .center_y()
            .h(52.)
            .w_full()
            .child(
                el().key(format!("reorder-{id}"))
                    .size(16., 40.)
                    .center()
                    .label("Reorder")
                    .child(icon(&icons::LAYERS, 13.).color(p.muted()))
                    .on_drag(move |s: &mut Library, d: &mut Drag, _: &mut Tx| {
                        if matches!(d.phase, Phase::Down) {
                            d.data = index as f32;
                            return;
                        }
                        let Some(at) = s.queue.iter().position(|&i| i == id) else {
                            return;
                        };
                        let steps = if d.cancelled() {
                            0.
                        } else {
                            (d.dy / 56.).round()
                        };
                        let next = ((d.data + steps) as usize).min(s.queue.len() - 1);
                        if at != next {
                            s.queue.remove(at);
                            s.queue.insert(next, id);
                            s.refresh()
                        }
                    }),
            )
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
                        text(format!("{}  ·  {} min", FILMS[id].year, FILMS[id].minutes))
                            .font(p.meta())
                            .color(p.muted()),
                    ),
            )
            .focusable(true)
            .focus_ring(1., 0., p.accent())
            .hover(p.k.c.hover)
            .on_press(move |s: &mut Library| {
                s.play(id);
                s.close("queue")
            })
            .on_key(move |s: &mut Library, e, _| {
                if !e.mods.alt {
                    return false;
                }
                let next = match e.key {
                    Key::Up => index.saturating_sub(1),
                    Key::Down => (index + 1).min(s.queue.len() - 1),
                    _ => return false,
                };
                s.queue.swap(index, next);
                s.refresh();
                true
            })
            .child(
                view::tool(p, "Remove", &icons::CLOSE).on_press(move |s: &mut Library| {
                    s.queue.retain(|i| *i != id);
                    s.refresh()
                }),
            );
        list = list.child(item)
    }
    Popover::new("up-next")
        .title(format!("Up Next   ·   {}", s.queue.len()))
        .width(336.)
        .surface_fill(p.spec.bg_card)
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
        .open(s.layers.hit("queue").is_some())
        .on_close(|s: &mut Library| s.close("queue"))
        .build(p.k, layer)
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
    let mut volume = p.k.clone();
    volume.c.knob = p.accent();
    volume.c.bg_accent = p.accent();
    volume.c.border_base = p.spec.bg_card;
    volume.c.layer_03 = p.text().alpha(0.23);
    volume.elevation.knob = Default::default();
    row()
        .key("transport")
        .h(84.)
        .w_full()
        .px(20.)
        .gap(if compact { 4. } else { 10. })
        .center_y()
        .fill(p.spec.bg_card)
        .child(
            el().absolute(0., 0.)
                .w_full()
                .h(p.hair)
                .fill(p.spec.border_strong),
        )
        .child(info)
        .child(
            view::tool(p, "Previous chapter", &PREV).on_press(|s: &mut Library| s.chapter(false)),
        )
        .child(
            button::dress(
                el().key("play-pause")
                    .label(if playing { "Pause" } else { "Play" })
                    .size(40., 40.)
                    .center(),
                p,
                ButtonTone::Primary,
                p.round(20.),
                true,
            )
            .focusable(true)
            .on_press(Library::toggle)
            .child(icon(if playing { &PAUSE } else { &PLAY }, 21.).color(p.spec.primary_ink)),
        )
        .child(view::tool(p, "Next chapter", &NEXT).on_press(|s: &mut Library| s.chapter(true)))
        .child(el().grow(1.))
        .child(clock(s.position()))
        .child(timeline(s, p, w))
        .child(clock(duration(id)))
        .child(el().grow(1.))
        .child(
            view::tool(p, if s.player.mute { "Unmute" } else { "Mute" }, &SOUND)
                .on_press(|s: &mut Library| s.player.mute = !s.player.mute),
        )
        .child(
            Slider::new("volume", if s.player.mute { 0. } else { s.player.volume })
                .control_size(rune_kit::ControlSize::Mini)
                .label("Volume")
                .hide_label()
                .width(if compact { 68. } else { 94. })
                .on_change(|s: &mut Library, v, _| {
                    s.player.volume = v;
                    s.player.mute = false
                })
                .build(&volume),
        )
        .child(queue(s, p, layer))
}
