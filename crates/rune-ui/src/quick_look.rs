//! Single-artifact or gallery lightbox over the standard modal layer.
use crate::{Button, ButtonTone, ModalSheet, Paint, ScrimBounds};
use rune::{El, Key, col, row, text};
use std::rc::Rc;

type Select<S> = Rc<dyn Fn(&mut S, usize)>;

pub struct QuickLook<S> {
    key: String,
    media: El,
    caption: String,
    meta: Option<String>,
    trigger: Option<String>,
    close: Rc<dyn Fn(&mut S)>,
    index: usize,
    count: usize,
    select: Option<Select<S>>,
}
impl<S: 'static> QuickLook<S> {
    pub fn new(
        key: impl Into<String>,
        media: El,
        caption: impl Into<String>,
        close: impl Fn(&mut S) + 'static,
    ) -> Self {
        Self {
            key: key.into(),
            media,
            caption: caption.into(),
            meta: None,
            trigger: None,
            close: Rc::new(close),
            index: 0,
            count: 1,
            select: None,
        }
    }
    pub fn meta(mut self, meta: impl Into<String>) -> Self {
        self.meta = Some(meta.into());
        self
    }
    pub fn focus_return(mut self, key: impl Into<String>) -> Self {
        self.trigger = Some(key.into());
        self
    }
    /// Only construct the current media element. Navigation stops at the ends.
    pub fn gallery(
        mut self,
        index: usize,
        count: usize,
        select: impl Fn(&mut S, usize) + 'static,
    ) -> Self {
        self.count = count.max(1);
        self.index = index.min(self.count - 1);
        self.select = Some(Rc::new(select));
        self
    }
    pub fn mount(self, p: Paint, layer: &mut Vec<El>) {
        let Self {
            key,
            media,
            caption,
            meta,
            trigger,
            close,
            index,
            count,
            select,
        } = self;
        const MARGIN: f32 = 24.;
        let mut bar = row()
            .w_full()
            .center_y()
            .gap(6.)
            .py(10.)
            .px(MARGIN)
            .border_sides([p.hair, 0., 0., 0.], p.spec.border)
            .child(
                col()
                    .min_w(0.)
                    .grow(1.)
                    .shrink()
                    .child(text(&caption).key(format!("{key}-caption")).font(p.strong()).color(p.text()).truncate())
                    .children(meta.map(|m| text(m).font(p.meta()).color(p.muted()).truncate())),
            );
        if let Some(f) = &select
            && count > 1
        {
            let prev = f.clone();
            let next = f.clone();
            bar = bar
                .child(
                    Button::new("‹")
                        .key(format!("{key}-prev"))
                        .label("Previous")
                        .tone(ButtonTone::Ghost)
                        .disabled(index == 0)
                        .on_press(move |s: &mut S| prev(s, index.saturating_sub(1)))
                        .build(p),
                )
                .child(
                    text(format!("{} / {count}", index + 1))
                        .font(p.tabular(p.meta()))
                        .color(p.muted()),
                )
                .child(
                    Button::new("›")
                        .key(format!("{key}-next"))
                        .label("Next")
                        .tone(ButtonTone::Ghost)
                        .disabled(index + 1 == count)
                        .on_press(move |s: &mut S| next(s, index + 1))
                        .build(p),
                );
        }
        let restore = trigger.clone();
        let close = move |s: &mut S, tx: &mut rune::Tx| {
            close(s);
            if let Some(id) = &restore {
                tx.focus_when_shown(id.clone(), true)
            }
        };
        let dismiss = close.clone();
        let space = close.clone();
        bar = bar.child(
            Button::new("Close")
                .key(format!("{key}-close"))
                .tone(ButtonTone::Ghost)
                .on_press_tx(dismiss)
                .build(p),
        );
        // A fixed drawing supplies its own extent. Percentage-sized media
        // (including aspect-fit previews) still needs a bounded viewport.
        let size = media.style.size();
        let mut panel = col().w_full().max_h(900.).shrink().min_h(0.);
        let mut stage = col().w_full().min_h(0.).shrink().clip_soft(0.).center();
        if size.height.into_raw().is_length() {
            let width = size.width.into_raw().resolve_to_option(None).unwrap_or(1200.);
            panel = panel.max_w((width + 2. * MARGIN).clamp(420., 1200.));
            // Centering supplies the side margins, which can give way first
            // when a wide drawing already occupies the entire viewport.
            stage = stage.py(MARGIN);
        } else {
            panel = panel.max_w(1200.).h_full();
            stage = stage.grow(1.);
        }
        let panel = panel
            .key(format!("{key}-panel"))
            .role("dialog")
            .label(caption)
            .focusable(true)
            .child(stage.child(media))
            .child(bar)
            .on_key_preview(move |s: &mut S, e, tx| {
                if matches!(&e.key,Key::Text(t) if t==" ") {
                    space(s, tx);
                    return true;
                }
                let Some(select) = &select else { return false };
                let next = match e.key {
                    Key::Left => index.saturating_sub(1),
                    Key::Right => (index + 1).min(count - 1),
                    _ => return false,
                };
                if next != index {
                    select(s, next)
                }
                true
            });
        let mut sheet = ModalSheet::new(key, panel)
            .bounds(ScrimBounds::Window)
            .on_close_tx(close);
        if let Some(key) = trigger {
            sheet = sheet.focus_return(key)
        }
        sheet.mount(p, layer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_sheet_has_balanced_margins() {
        let mut rt = rune::Runtime::new((), |_, _| {
            let p = Paint::new(false, crate::Density::Standard, 1.).with_reduced_motion(true);
            let mut layers = vec![];
            QuickLook::new("look", rune::el().key("sheet").size(960., 580.), "Drawing", |_: &mut ()| {})
                .mount(p, &mut layers);
            col().w_full().h_full().children(layers)
        }, (1280., 960.), rune::Env::new(false, 1.));
        rt.frame(0.);
        let [x, y, w, h] = rt.presented("look-panel").unwrap().0;
        let sheet = rt.presented("sheet").unwrap().0;
        assert_eq!(sheet, [x + 24., y + 24., 960., 580.]);
        assert_eq!(rt.presented("look-caption").unwrap().0[0], sheet[0]);
        assert_eq!(w, 1008.);
        assert!((670. ..710.).contains(&h), "{h}");
    }

    #[test]
    fn navigation_and_return() {
        type Model = (bool, usize);
        for exit in [Key::Escape, Key::Text(" ".into())] {
            let mut rt = rune::Runtime::new(
                (false, 0usize),
                |s, _| {
                    let p =
                        Paint::new(false, crate::Density::Standard, 1.).with_reduced_motion(true);
                    let mut layers = vec![];
                    if s.0 {
                        QuickLook::new("look", text("Media"), "Title", |s: &mut Model| s.0 = false)
                            .gallery(s.1, 2, |s, i| s.1 = i)
                            .focus_return("open")
                            .mount(p, &mut layers)
                    }
                    col()
                        .w_full()
                        .h_full()
                        .child(
                            Button::new("Open")
                                .key("open")
                                .on_press(|s: &mut Model| s.0 = true)
                                .build(p),
                        )
                        .children(layers)
                },
                (600., 400.),
                rune::Env::new(false, 1.),
            );
            rt.frame(0.);
            rt.click("open");
            rt.frame(0.02);
            rt.frame(0.02);
            for (key, i) in [(Key::Right, 1), (Key::Right, 1), (Key::Left, 0), (exit, 0)] {
                rt.key(rune::KeyEvent {
                    key,
                    mods: rune::Mods::default(),
                });
                rt.frame(0.02);
                assert_eq!(rt.state.1, i)
            }
            rt.frame(0.02);
            assert!(!rt.state.0);
            assert_eq!(rt.presented_focus_key(), Some("open"));
        }
    }
}
