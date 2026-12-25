//! Instruments consume facts. A missing vote, a negative sample and a stopped process are
//! not requests for human intervention. Only the application can supply an ActionBand.
use crate::{DirectionTheme, Paint, color::srgb};
use rune::{Color, El, Key, Shape, Tx, canvas, col, row, text};

fn console(p: Paint) -> bool {
    p.theme == DirectionTheme::EvangelionNerv
}
const DIGITS: [u8; 10] = [0x3f, 0x06, 0x5b, 0x4f, 0x66, 0x6d, 0x7d, 0x07, 0x7f, 0x6f];
/// The six corners are constructed before applying the common 0.12 shear to the dial.
fn bar(x: f32, y: f32, len: f32, t: f32, vertical: bool, h: f32) -> [[f32; 2]; 6] {
    let r = t / 2.;
    [[0., 0.], [r, -r], [len - r, -r], [len, 0.], [len - r, r], [r, r]].map(|[u, v]| {
        let (dx, dy) = if vertical { (v, u) } else { (u, v) };
        [x + dx + 0.12 * (h - y - dy), y + dy]
    })
}
pub struct SevenSeg<'a> {
    pub value: &'a str,
    pub height: f32,
}
impl SevenSeg<'_> {
    pub fn build(self, p: Paint) -> El {
        let h = self.height.max(16.);
        let w = h * 0.5;
        let t = (h * 0.11).max(2.);
        let r = t / 2.;
        let plain = || {
            text(self.value.to_owned())
                .font(p.tabular(rune::TextStyle {
                    size: h * 0.84,
                    line_height: h,
                    ..p.display()
                }))
                .color(p.text())
                .nowrap()
        };
        if !console(p) || self.value.is_empty() {
            return plain();
        }
        let off = if p.dark() {
            srgb(0x1a0d03)
        } else {
            p.spec.accent.alpha(0.09)
        };
        let mut shape = Shape::new();
        let mut x = 0.;
        for ch in self.value.chars() {
            if ch == ':' {
                for y in [h * 0.32, h * 0.70] {
                    let d = t * 0.55;
                    shape = shape.rect([x + 0.11 * h + 0.12 * (h - y) - d, y - d, 2. * d, 2. * d], p.accent());
                }
                x += h * 0.22;
                continue;
            }
            let mask = match ch {
                '0'..='9' => DIGITS[ch as usize - '0' as usize],
                '-' | '−' => 64,
                ' ' => 0,
                _ => return plain(),
            };
            let a = r + 0.15 * t;
            let b = h * 0.5 + 0.15 * t;
            for (i, (left, top, vertical)) in [
                (r, r, false),
                (w - r, a, true),
                (w - r, b, true),
                (r, h - r, false),
                (r, b, true),
                (r, a, true),
                (r, h / 2., false),
            ]
            .into_iter()
            .enumerate()
            {
                let length = if vertical { h / 2. - r - 0.3 * t } else { w - t };
                shape = shape.fill(
                    bar(x + left, top, length, t, vertical, h),
                    if mask & (1 << i) != 0 { p.accent() } else { off },
                );
            }
            x += w + h * 0.18;
        }
        let width = x + h * 0.12 - if self.value.ends_with(':') { 0. } else { h * 0.18 };
        canvas(shape.view_box(width, h))
            .size(width, h)
            .role("img")
            .label(self.value.to_owned())
    }
}

pub struct SharedEdgeStrip<'a> {
    pub key: &'a str,
    pub labels: &'a [&'a str],
    pub active: Option<usize>,
}
impl SharedEdgeStrip<'_> {
    pub fn readout(self, p: Paint) -> El {
        self.draw::<()>(p, None)
    }
    pub fn selector<S: 'static>(self, p: Paint, pick: fn(&mut S, usize)) -> El {
        self.draw(p, Some(pick))
    }
    fn draw<S: 'static>(self, p: Paint, pick: Option<fn(&mut S, usize)>) -> El {
        let n = self.labels.len();
        let active = self.active.filter(|&i| i < n);
        let mut strip = row()
            .key(self.key.to_owned())
            .w_full()
            .gap(-1.)
            .role(if pick.is_some() { "radiogroup" } else { "group" });
        for (i, &label) in self.labels.iter().enumerate() {
            let lit = active == Some(i);
            let solid = lit && pick.is_some();
            let line = if lit { p.accent() } else { p.spec.border };
            // The inactive neighbour yields its joining edge, so the active outline always
            // paints above it without changing tab order or the size of either cell.
            let left = if i > 0 && active == Some(i - 1) { 0. } else { 1. };
            let mut cell = row()
                .key(format!("{}-{i}", self.key))
                .grow(1.)
                .w(0.)
                .min_w(0.)
                .h(if pick.is_some() { 28. } else { 20. })
                .center()
                .border_sides([1., 1., 1., left], line)
                .child(text(p.format_label(label)).font(p.label()).truncate().color(if solid {
                    p.accent_on()
                } else if lit {
                    p.accent()
                } else if console(p) && p.dark() {
                    p.faint()
                } else {
                    p.muted()
                }));
            if solid {
                cell = cell.fill(p.accent_fill());
            }
            if let Some(f) = pick {
                let id = self.key.to_owned();
                cell = cell
                    .role("radio")
                    .checked(lit)
                    .label(label.to_owned())
                    .focusable(i == active.unwrap_or(0))
                    .focus_ring(1., 1., p.accent())
                    .on_press(move |s: &mut S| f(s, i))
                    .on_key(move |s: &mut S, e, tx| {
                        let j = match e.key {
                            Key::Left | Key::Up => (i + n - 1) % n,
                            Key::Right | Key::Down => (i + 1) % n,
                            Key::Home => 0,
                            Key::End => n - 1,
                            _ => return false,
                        };
                        f(s, j);
                        tx.focus(format!("{id}-{j}"), true);
                        true
                    });
            }
            strip = strip.child(cell);
        }
        strip
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Vote {
    Approve,
    Refuse,
    Unknown,
}
pub struct VoteCells<'a>(pub [(&'a str, Vote); 3]);
impl VoteCells<'_> {
    pub fn build(self, p: Paint) -> El {
        let mut cells = row().w_full().gap(4.);
        for (i, (label, vote)) in self.0.into_iter().enumerate() {
            let (mark, word, ink) = match vote {
                Vote::Approve => ("+", "approved", p.success()),
                // An accent can be the same mint as approval. Refusal alone is
                // not an alarm: invert the neutral ink instead of spending red.
                Vote::Refuse => ("×", "refused", p.text()),
                Vote::Unknown => ("?", "unknown", p.muted()),
            };
            let mut cell = row()
                .key(i.to_string())
                .grow(1.)
                .min_w(0.)
                .w(0.)
                .h(24.)
                .center()
                .gap(4.)
                .label(format!("{label}: {word}"))
                .border(1., ink);
            if vote == Vote::Refuse {
                cell = cell.fill(ink);
            }
            let fg = if vote == Vote::Refuse { p.spec.bg_panel } else { ink };
            cells = cells.child(
                cell.child(text(mark).font(p.strong()).color(fg))
                    .child(text(p.format_label(label)).font(p.label()).color(fg).truncate()),
            );
        }
        cells
    }
}
/// Mount with `.children(request.map(|band| band.build(...)))` instead of an ordinary
/// status heading. No dismissal timer or automatic navigation.
pub struct ActionBand<'a> {
    pub title: &'a str,
    pub cause: &'a str,
    pub remedy: &'a str,
    pub action: &'a str,
}
impl ActionBand<'_> {
    pub fn build<S: 'static>(self, p: Paint, key: &str, act: impl Fn(&mut S, &mut Tx) + 'static) -> El {
        let loud = console(p);
        let signal = if loud { srgb(0xff2a1a) } else { p.danger() };
        let on_signal = if crate::color::wcag(Color::BLACK, signal) >= 4.5 { Color::BLACK } else { Color::WHITE };
        let title = text(self.title.to_owned())
            .wrap()
            .w_full()
            .font(if loud { rune::TextStyle { size: 42., line_height: 48., ..p.display() } } else { p.title() })
            .color(on_signal);
        let heading = row().w_full().px(12.).py(6.).fill(signal).child(title);
        let line = if loud && p.dark() { signal } else { p.danger() };
        let button = row()
            .key(format!("{key}-action"))
            .role("button")
            .label(self.action.to_owned())
            .focusable(true)
            .focus_ring(1., 2., p.accent())
            .border(1., line)
            .px(12.)
            .py(6.)
            .center()
            .hover(line.alpha(0.12))
            .on_press(act)
            .child(text(self.action.to_owned()).font(p.strong()).color(line).wrap());
        col().key(key.to_owned()).role("alert").w_full().child(heading).child(
            col()
                .w_full()
                .padding(12.)
                .gap(6.)
                .child(
                    text(self.cause.to_owned())
                        .w_full()
                        .font(p.row_title())
                        .color(p.text())
                        .wrap(),
                )
                .child(
                    text(self.remedy.to_owned())
                        .w_full()
                        .font(p.strong())
                        .color(line)
                        .wrap(),
                )
                .child(button),
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shear_preserves_chamfer() {
        for vertical in [false, true] {
            let pts = bar(0., 0., 20., 4., vertical, 40.);
            let [x, y] = pts[0];
            let [u, v] = pts[1];
            assert!(((u - x + 0.12 * (v - y)).abs() - (v - y).abs()).abs() < 1e-5);
        }
    }
    #[test]
    fn segments() {
        assert_eq!(DIGITS.map(u8::count_ones), [6, 2, 5, 5, 4, 5, 6, 3, 7, 6]);
    }
}
#[cfg(test)]
mod runtime_tests {
    use super::*;
    use crate::Density;
    use rune::{Cx, Env, Key, KeyEvent, Runtime};
    struct Host {
        theme: DirectionTheme,
        dark: bool,
        picked: usize,
        action: bool,
    }
    fn view(s: &Host, _: &mut Cx<Host>) -> El {
        let p = Paint::themed(s.theme, s.dark, Density::Compact, 2.);
        let selector = SharedEdgeStrip {
            key: "scope",
            labels: &["All", "Week", "Day"],
            active: Some(s.picked),
        }
        .selector(p, |s: &mut Host, i| s.picked = i);
        let votes = VoteCells([
            ("Input", Vote::Approve),
            ("Output", Vote::Refuse),
            ("Audit", Vote::Unknown),
        ]);
        let alert = ActionBand {
            title: "Write failed",
            cause: "No space left on the backup volume.",
            remedy: "Choose a different destination, then retry the copy.",
            action: "Choose destination",
        };
        col()
            .size(420., 500.)
            .child(selector)
            .child(votes.build(p))
            .child(
                SevenSeg {
                    value: "12:03",
                    height: 36.,
                }
                .build(p),
            )
            .children(
                s.action
                    .then(|| alert.build(p, "alert", |s: &mut Host, _| s.action = false)),
            )
    }
    #[test]
    fn only_an_explicit_request_mounts_an_action() {
        let mut rt = Runtime::new(
            Host {
                theme: DirectionTheme::EvangelionNerv,
                dark: true,
                picked: 0,
                action: false,
            },
            view,
            (420., 500.),
            Env::new(true, 2.),
        );
        rt.frame(0.);
        assert!(rt.presented("alert-action").is_none());
        let a = rt.presented("scope-0").unwrap().0;
        let b = rt.presented("scope-1").unwrap().0;
        assert!((a[0] + a[2] - b[0] - 1.).abs() < 0.5, "{a:?}, {b:?}");
        rt.update(|s, tx| {
            s.action = true;
            tx.focus("scope-0", true)
        });
        rt.frame(0.1);
        rt.key(KeyEvent {
            key: Key::Right,
            mods: Default::default(),
        });
        rt.frame(0.2);
        assert_eq!(rt.state.picked, 1);
        rt.click("alert-action");
        rt.frame(0.3);
        assert!(!rt.state.action);
    }
    #[test]
    fn fallback_instruments_fit_every_direction() {
        for theme in DirectionTheme::ALL {
            for dark in [true, false] {
                let mut rt = Runtime::new(
                    Host {
                        theme,
                        dark,
                        picked: 1,
                        action: true,
                    },
                    view,
                    (420., 500.),
                    Env::new(dark, 2.),
                );
                rt.frame(0.);
                let [x, y, w, h] = rt.presented("alert-action").unwrap().0;
                assert!(x >= 0. && y >= 0. && x + w <= 420. && y + h <= 500., "{theme:?}");
            }
        }
    }
}
