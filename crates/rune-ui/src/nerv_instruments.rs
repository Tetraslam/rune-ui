//! Instruments consume facts. A missing vote, a negative sample and a stopped process are
//! not requests for human intervention. Only the application can supply an ActionBand.
use crate::{DirectionTheme, Paint, color::srgb};
use rune::{Color, El, Key, Shape, Tx, canvas, col, row, text};
use std::rc::Rc;

fn console(p: Paint) -> bool {
    p.theme == DirectionTheme::EvangelionNerv
}
pub(crate) fn hazard(p: Paint) -> El {
    use crate::material::{Print, Texture, printed};
    printed(rune::el().key("hazard").w_full().h(4.).fill(p.danger()).inert().a11y_hidden(),
        Print::new(Texture::Hazard, Color::BLACK, 1.), p.hair, 0.)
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
pub struct Dial<'a>(SevenSeg<'a>, bool);
impl Dial<'_> {
    #[track_caller]
    pub fn build(self, p: Paint) -> El {
        self.0.draw(p, self.1)
    }
}
impl<'a> SevenSeg<'a> {
    pub fn alarm(self, on: bool) -> Dial<'a> {
        Dial(self, on)
    }
    #[track_caller]
    pub fn build(self, p: Paint) -> El {
        self.draw(p, false)
    }
    #[track_caller]
    fn draw(self, p: Paint, alarm: bool) -> El {
        let id = format!("dial:{}", std::panic::Location::caller());
        let lit = if alarm { p.danger() } else { p.accent() };
        let h = self.height.max(16.);
        let w = h * 0.5;
        let t = (h * 0.11).max(2.);
        let r = t / 2.;
        let plain = || {
            text(self.value.to_owned())
                .font(p.tabular(rune::TextStyle {
                    italic: false,
                    size: h * 0.84,
                    line_height: h,
                    ..p.display()
                }))
                .color(if alarm { lit } else { p.text() })
                .key(id.clone())
                .nowrap()
        };
        if !console(p) || self.value.is_empty() {
            return plain();
        }
        let off = if p.dark() { srgb(0x1a0d03) } else { p.spec.ink.alpha(0.065) };
        let mut shape = Shape::new();
        let mut x = 0.;
        for ch in self.value.chars() {
            if matches!(ch, ':' | '.' | ',') {
                let dots: &[f32] = if ch == ':' {
                    &[0.32, 0.70]
                } else if ch == ',' {
                    &[0.80]
                } else {
                    &[0.92]
                };
                for y in dots.iter().map(|v| v * h) {
                    let d = t * 0.55;
                    shape = shape.rect([x + 0.104 * h + 0.12 * (h - y) - d, y - d, 2. * d, 2. * d], lit);
                }
                if ch == ',' {
                    shape = shape.fill([[x + 0.075 * h, 0.84 * h], [x + 0.175 * h, 0.84 * h], [x + 0.05 * h, h]], lit);
                }
                x += h * 0.26;
                continue;
            }
            if ch == '+' {
                shape = shape
                    .fill(bar(x + r, h / 2., w - t, t, false, h), lit)
                    .fill(bar(x + w / 2., h * 0.28, h * 0.44, t, true, h), lit);
                x += w + h * 0.18;
                continue;
            }
            if ch == '%' {
                for (u, v) in [(0.17, 0.14), (0.35, 0.66)] {
                    shape = shape.rounded_rect([x + h * u, h * v, h * 0.2, h * 0.2], t, lit);
                }
                shape = shape.fill(
                    [[x, h * 0.89], [x + h * 0.5, h * 0.08], [x + h * 0.61, h * 0.08], [x + h * 0.11, h * 0.89]],
                    lit,
                );
                x += w + h * 0.18;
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
                shape = shape.fill(bar(x + left, top, length, t, vertical, h), if mask & (1 << i) != 0 { lit } else { off });
            }
            x += w + h * 0.18;
        }
        let width = if self.value.ends_with([':', '.', ',']) { x } else { x - h * 0.06 };
        canvas(shape.view_box(width, h))
            .key(id)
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
type Pick<S> = Rc<dyn Fn(&mut S, usize)>;
impl SharedEdgeStrip<'_> {
    pub fn readout(self, p: Paint) -> El {
        self.draw::<()>(p, None)
    }
    pub fn selector<S: 'static>(self, p: Paint, pick: impl Fn(&mut S, usize) + 'static) -> El {
        self.draw(p, Some(Rc::new(pick)))
    }
    fn draw<S: 'static>(self, p: Paint, pick: Option<Pick<S>>) -> El {
        let n = self.labels.len();
        let active = self.active.filter(|&i| i < n);
        let mut strip = row()
            .key(self.key.to_owned())
            .w_full()
            .role(if pick.is_some() { "radiogroup" } else { "group" });
        if pick.is_some() {
            strip = strip.focus_group().focus_group_axis(rune::FocusGroupAxis::Horizontal)
                .focus_group_active(format!("{}-{}", self.key, active.unwrap_or(0)));
        }
        for (i, &label) in self.labels.iter().enumerate() {
            let lit = active == Some(i);
            use DirectionTheme::*;
            let solid = lit && (pick.is_some() || matches!(p.theme, SwissTypographic | RawText));
            let ink = if lit { p.accent() } else if console(p) && p.dark() { p.faint() } else { p.muted() };
            let cell = row().key(format!("{}-{i}", self.key)).grow(1.).w(0.).min_w(0.)
                .h(if pick.is_some() { 28. } else { 20. }).center();
            let copy = p.format_label(label);
            let (cell, fg) = match p.theme {
                TufteDataInk => (if lit { cell.border_sides([0., 0., p.hair, 0.], p.text()) } else { cell }, ink),
                RawText | SwissTypographic if solid => (cell.fill(p.text()), p.spec.bg_panel),
                RawText => (cell, ink),
                RetroWin95 => (crate::surface::bevel(cell.fill(p.spec.bg_panel), p, !lit), p.text()),
                FrutigerAero if solid => (crate::surface::aqua_gel(cell, p, 9.), Color::WHITE),
                EvangelionNerv | BraunFunctionalism if solid && !p.dark() =>
                    (cell.fill(crate::color::srgb(0xd84600)), Color::WHITE),
                _ => {
                    // Exactly one cell owns each joint. An active cell always owns both edges.
                    let left = f32::from(i == 0 || lit);
                    let right = f32::from(active != Some(i + 1));
                    let cell = cell.border_sides([1., right, 1., left], if lit { p.accent() } else { p.spec.border });
                    if solid { (cell.fill(p.accent_fill()), p.accent_on()) } else { (cell, ink) }
                }
            };
            let copy = if lit && p.theme == RawText { format!("[{copy}]") } else { copy };
            let mut cell = cell.child(text(copy).font(p.label()).truncate().color(fg));
            if let Some(f) = &pick {
                let press = f.clone();
                let f = f.clone();
                cell = crate::interact::focus_ring(crate::motion::tactile_press(cell, p), p, 1.);
                let id = self.key.to_owned();
                cell = cell
                    .role("radio")
                    .checked(lit)
                    .label(label.to_owned())
                    .focusable(true)
                    .hover(crate::surface::tint(p, 0.10, 0.06))
                    .on_press(move |s: &mut S| press(s, i))
                    .on_key(move |s: &mut S, e, tx| {
                        if e.mods.cmd || e.mods.ctrl || e.mods.alt {
                            return false;
                        }
                        if e.key == Key::Enter || matches!(&e.key,Key::Text(t) if t==" ") {
                            if !tx.key_repeat() {
                                f(s, i);
                            }
                            return true;
                        }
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
pub struct VoteCells<T>(pub T);
fn inverse(signal: Color) -> Color {
    if crate::color::wcag(Color::BLACK, signal) >= 4.5 {
        Color::BLACK
    } else {
        Color::WHITE
    }
}
impl<'a, T: AsRef<[(&'a str, Vote)]>> VoteCells<T> {
    #[track_caller]
    pub fn build(self, p: Paint) -> El {
        let mut cells = row().key(format!("votes:{}", std::panic::Location::caller())).w_full().gap(4.);
        for (i, &(label, vote)) in self.0.as_ref().iter().enumerate() {
            let (mark, word, ink) = match vote {
                Vote::Approve => ("+", "approved", p.success()),
                Vote::Refuse => ("×", "refused", p.danger()),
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
                .label(format!("{label}: {word}"));
            cell = match p.theme {
                DirectionTheme::TufteDataInk => cell,
                DirectionTheme::RawText => {
                    let label = format!("[{mark} {}]", p.format_label(label));
                    cells = cells.child(cell.child(text(label).font(p.label()).color(ink).truncate()));
                    continue;
                }
                DirectionTheme::RetroWin95 => crate::surface::bevel(cell.fill(p.spec.bg_panel), p, vote != Vote::Refuse),
                _ => cell.border(1., ink),
            };
            if vote == Vote::Refuse {
                cell = cell.fill(ink);
            }
            let fg = if vote == Vote::Refuse { inverse(ink) } else { ink };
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
        let signal = if loud {
            p.danger()
        } else {
            srgb(if p.dark() { 0xff3725 } else { 0xc51b12 })
        };
        let on_signal = inverse(signal);
        let rail = if loud { 20. } else { 12. };
        // Shape at 84% advance and restore the cap height vertically. Wrapping uses
        // the actual compressed advance, not the width of the unscaled headline.
        let squeeze = if loud { 0.84 } else { 1. };
        let title = text(self.title.to_owned())
            .wrap()
            .w_full()
            .font(if loud {
                rune::TextStyle {
                    size: 42. * squeeze,
                    line_height: 42.,
                    tracking: -0.7,
                    ..p.display()
                }
            } else {
                p.title()
            })
            .scale_xy(1., 1. / squeeze)
            .color(on_signal);
        let heading = row().w_full().px(rail).py(6.).fill(signal).child(title);
        let line = p.danger();
        let act = Rc::new(act);
        let keys = act.clone();
        let button = row()
            .key(format!("{key}-action"))
            .role("button")
            .label(self.action.to_owned())
            .focusable(true)
            .fill(signal)
            .px(12.)
            .py(6.)
            .center()
            .hover_brightness(1.06)
            .on_press(move |s: &mut S, tx: &mut Tx| act(s, tx))
            .on_key(move |s: &mut S, e, tx| {
                if e.mods.cmd || e.mods.ctrl || e.mods.alt {
                    return false;
                }
                if e.key == Key::Enter || matches!(&e.key,Key::Text(t) if t==" ") {
                    if !tx.key_repeat() {
                        keys(s, tx);
                    }
                    return true;
                }
                false
            })
            .child(text(self.action.to_owned()).font(p.strong()).color(on_signal).wrap());
        let button = crate::interact::focus_ring(crate::motion::tactile_press(button, p), p, 2.);
        col()
            .key(key.to_owned())
            .role("alert")
            .fill(p.spec.bg_panel)
            .border(1., signal)
            .w_full()
            .children(console(p).then(|| hazard(p)))
            .child(heading)
            .child(
                col()
                    .w_full()
                    .px(rail)
                    .py(10.)
                    .gap(6.)
                    .child(text(self.cause.to_owned()).w_full().font(p.row_title()).color(p.text()).wrap())
                    .child(text(self.remedy.to_owned()).w_full().font(p.strong()).color(line).wrap())
                    .child(row().w_full().child(button)),
            )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn orange_selectors_knock_out_the_active_legend() {
        for theme in [DirectionTheme::EvangelionNerv, DirectionTheme::BraunFunctionalism] {
            let p = Paint::themed(theme, false, crate::Density::Standard, 1.);
            let strip = SharedEdgeStrip { key: "range", labels: &["ALL", "DAY"], active: Some(0) }
                .selector(p, |_: &mut (), _| {});
            let active = &strip.children[0];
            assert_eq!(active.vis.fill, crate::color::srgb(0xd84600));
            assert_eq!(active.children[0].text.as_ref().unwrap().color, Color::WHITE);
        }
    }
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
        let votes = VoteCells([("Input", Vote::Approve), ("Output", Vote::Refuse), ("Audit", Vote::Unknown)]);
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
                    value: "+12:03.4%",
                    height: 36.,
                }
                .build(p),
            )
            .children(s.action.then(|| alert.build(p, "alert", |s: &mut Host, _| s.action = false)))
    }
    #[test]
    #[ignore = "requires a headless GPU for vector canvas rasterization"]
    fn decimal_alarm_plate() -> Result<(), String> {
        use rune::{App, AppSpec, tooling::HeadlessStepperConfig};
        let spec = AppSpec::new(
            "Decimal proof",
            (420., 120.),
            || false,
            |&dark, _| {
                let p = Paint::themed(DirectionTheme::EvangelionNerv, dark, Density::Compact, 2.);
                col().size(420., 120.).center().fill(p.spec.bg_panel).child(
                    SevenSeg {
                        value: "+1,042.3%",
                        height: 58.,
                    }
                    .alarm(true)
                    .build(p),
                )
            },
        );
        let mut gpu = App::new(spec).headless_stepper(HeadlessStepperConfig::default().size(420., 120.).scale(2.))?;
        for dark in [false, true] {
            gpu.runtime_mut().update(move |state, _| *state = dark);
            gpu.step_frames(2)?;
            let rgba = gpu.read_rgba_buffer()?.bytes;
            let reds = rgba.as_chunks::<4>().0.iter().filter(|c| c[0] > 165 && c[1] < 65 && c[2] < 55).count();
            assert!(reds > 6000, "{reds} alarm pixels");
            if let Some(dir) = std::env::var_os("RUNE_INSTRUMENT_PROOFS") {
                let frame = rune::FramePixels {
                    width: 840,
                    height: 240,
                    scale: 2.,
                    rgba: rgba.into(),
                };
                std::fs::write(std::path::PathBuf::from(dir).join(format!("decimal-{dark}.png")), frame.to_png().unwrap()).unwrap();
            }
        }
        gpu.finish()?;
        Ok(())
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
        assert!((a[0] + a[2] - b[0]).abs() < 0.5, "{a:?}, {b:?}");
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
        assert!(rt.presented("alert-action").unwrap().0[2] < 300.);
        rt.click("alert-action");
        rt.frame(0.3);
        assert!(!rt.state.action);
    }
    #[test]
    fn keyboard_activates_unselected_strip_and_remedy() {
        for key in [Key::Enter, Key::Text(" ".into())] {
            let mut rt = Runtime::new(
                Host {
                    theme: DirectionTheme::EvangelionNerv,
                    dark: true,
                    picked: usize::MAX,
                    action: true,
                },
                view,
                (420., 500.),
                Env::new(true, 1.25),
            );
            rt.frame(0.);
            for id in ["scope-0", "alert-action"] {
                rt.update(move |_, tx| tx.focus(id, true));
                rt.frame(0.02);
                let ev = KeyEvent {
                    key: key.clone(),
                    mods: Default::default(),
                };
                rt.key(ev.clone());
                let _released = rt.key_up(ev);
                rt.frame(0.02);
            }
            assert_eq!(rt.state.picked, 0);
            assert!(!rt.state.action);
        }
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
