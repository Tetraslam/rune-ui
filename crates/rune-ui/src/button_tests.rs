use rune::{App, AppSpec, Color, Cx, El, Env, Runtime, Tx, col};

use super::*;
use crate::color::{lightness, mix_srgb, stevens, wcag};
use crate::surface::SurfaceLevel;
use crate::theme::Density;

/// WCAG 2.1 floor and Stevens |Φ| floor: body copy, and quiet or status copy.
const BODY: (f32, f32) = (7.0, 75.0);
const QUIET: (f32, f32) = (4.5, 55.0);

fn paints() -> [Paint; 2] {
    [Paint::new(true, Density::Standard, 2.0), Paint::new(false, Density::Standard, 2.0)]
}

fn gate(what: &str, fg: Color, bg: Color, (min_wcag, min_phi): (f32, f32)) {
    let (ratio, phi) = (wcag(fg, bg), stevens(fg, bg));
    assert!(ratio >= min_wcag, "{what}: WCAG {ratio:.2} < {min_wcag}");
    assert!(phi.abs() >= min_phi, "{what}: |Φ| {:.1} < {min_phi}", phi.abs());
}

/// The grounds a button sits on: a lifted card, the panel, the window, and a modal's glass over
/// the panel.
fn grounds(p: Paint) -> [(&'static str, Color); 4] {
    let c = &p.k.c;
    let glass = SurfaceLevel::Overlay.fill(p);
    [
        ("card", SurfaceLevel::Card.fill(p)),
        ("panel", c.bg_base),
        ("window", c.bg_deep),
        ("overlay", mix_srgb(c.bg_base, glass.alpha(1.0), glass.a)),
    ]
}

fn floor(tone: ButtonTone) -> (f32, f32) {
    match tone {
        ButtonTone::Neutral | ButtonTone::Ghost => BODY,
        ButtonTone::Primary | ButtonTone::GhostMuted | ButtonTone::Danger => QUIET,
    }
}

#[test]
fn every_tone_reads_at_rest_hovered_and_pressed_on_every_ground() {
    for p in paints() {
        for tone in ButtonTone::ALL {
            let m = tone.material(p);
            for (ground, bg) in grounds(p) {
                let states = ["rest", "hover", "pressed"].into_iter().zip(m.seen(bg)).zip(m.inks());
                for ((state, fill), ink) in states {
                    let what = format!("dark {} {tone:?} {state} on {ground}", p.dark());
                    gate(&what, ink, fill, floor(tone));
                    let glyph = if state == "rest" { m.icon } else { m.lit.unwrap_or(m.icon) };
                    assert!(wcag(glyph, fill) >= 3.0, "{what}: icon");
                }
            }
        }
    }
}

#[test]
fn the_primary_stands_out_and_keeps_contrast_in_every_theme() {
    for p in paints() {
        let m = ButtonTone::Primary.material(p);
        assert_eq!(m.fill, p.spec.primary_fill);
        assert_eq!(m.ink, p.spec.primary_ink);
        assert!(wcag(m.ink, m.fill) >= 4.5, "dark {}: primary ink contrast", p.dark());
    }
}

#[test]
fn tones_take_the_active_themes_fills() {
    for p in paints() {
        assert_eq!(ButtonTone::Primary.material(p).fill, p.spec.primary_fill);
        assert_eq!(ButtonTone::Neutral.material(p).fill, p.spec.bg_control);
    }
}

#[test]
fn hover_and_press_step_visibly_from_rest() {
    for p in paints() {
        for tone in [ButtonTone::Primary, ButtonTone::Neutral] {
            let [rest, hover, pressed] = tone.material(p).seen(p.k.c.bg_base).map(lightness);
            let what = format!("dark {} {tone:?}", p.dark());
            assert!(pressed < rest, "{what}: a press settles below rest ({pressed:.3} vs {rest:.3})");
            assert!((hover - rest).abs() > 0.005, "{what}: hover shifts visibly");
        }
    }
}

#[test]
fn the_danger_wash_steps_from_twelve_to_eighteen_to_twenty_two_percent() {
    for p in paints() {
        let c = &p.k.c;
        let [rest, hover, pressed] = ButtonTone::Danger.material(p).seen(c.bg_base);
        let (r, h, pr) = DANGER_WASH;
        for (state, seen, share) in [("rest", rest, r), ("hover", hover, h), ("pressed", pressed, pr)] {
            let want = mix_srgb(c.bg_base, c.danger.icon, share);
            let off = crate::color::delta_e(seen, want);
            assert!(off < 0.004, "dark {} danger {state}: ΔE {off:.4} from a {share} wash", p.dark());
        }
    }
}

#[test]
fn every_rim_is_lit_from_above() {
    for p in paints() {
        for tone in ButtonTone::ALL {
            let m = tone.material(p);
            let Some((top, bottom)) = m.rim else {
                assert!(matches!(tone, ButtonTone::Ghost | ButtonTone::GhostMuted), "{tone:?} needs an edge");
                continue;
            };
            let [fill, ..] = m.seen(p.k.c.bg_base);
            let seen = |rim: Color| lightness(rune_kit::over(rim, fill));
            assert!(seen(top) > seen(bottom), "dark {} {tone:?}: the top edge catches the light", p.dark());
        }
    }
}

#[test]
fn dark_rims_stay_quiet_and_nothing_glints() {
    let [dark, _] = paints();
    for tone in [ButtonTone::Primary, ButtonTone::Neutral] {
        let m = tone.material(dark);
        let (top, _) = m.rim.expect("a raised button has an edge");
        assert!(top.a <= 0.25, "{tone:?}: a machined edge, never a glowing one ({})", top.a);
        assert!(m.glint.is_none(), "{tone:?}: no catch-light stacked on the rim in dark");
    }
}

#[test]
fn ghosts_have_no_surface_until_the_pointer_arrives() {
    for p in paints() {
        for tone in [ButtonTone::Ghost, ButtonTone::GhostMuted] {
            let m = tone.material(p);
            assert_eq!(m.fill.a, 0.0);
            assert!(m.rim.is_none() && m.glint.is_none() && m.contact.is_none());
            assert!(m.hover.a > 0.0 && m.pressed.a > m.hover.a, "{tone:?}: a wash that deepens under a press");
        }
        let (ghost, muted) = (ButtonTone::Ghost.material(p), ButtonTone::GhostMuted.material(p));
        assert_eq!((ghost.ink, muted.ink), (p.text(), p.muted()));
        assert_eq!(muted.lit, Some(p.text()), "a muted ghost brightens to body ink under the pointer");
    }
}

#[test]
fn sizes_are_the_kits_push_buttons_so_rows_never_change_height() {
    for profile in Density::ALL {
        for dark in [false, true] {
            let p = Paint::new(dark, profile, 2.0);
            let table = p.k.metrics.button.unwrap_or_else(|| ButtonMetrics::kit(p.k));
            assert_eq!(ButtonSize::Regular.height(p), table.large.height);
            assert_eq!(ButtonSize::Small.height(p), table.regular.height);
            assert_eq!(ButtonSize::Regular.height(p), 28.0, "{profile:?}");
            assert_eq!(ButtonSize::Small.height(p), 24.0, "{profile:?}");
            assert_eq!((ButtonSize::Regular.padding_x(), ButtonSize::Small.padding_x()), (12.0, 8.0));
            assert_eq!((ButtonSize::Regular.radius(p), ButtonSize::Small.radius(p)), (p.m.radii.md, p.m.radii.sm));
        }
    }
}

#[test]
fn inner_edges_moves_every_outer_hairline_inside_and_keeps_soft_drops() {
    let ring = Shadow { spread: 0.5, color: Color::WHITE.alpha(0.2), ..Shadow::default() };
    let sliver = Shadow { y: -0.5, color: Color::WHITE.alpha(0.1), ..Shadow::default() };
    let drop = Shadow { y: 1.0, blur: 2.0, color: Color::BLACK.alpha(0.4), ..Shadow::default() };
    let glint = Shadow { y: 0.5, color: Color::WHITE.alpha(0.1), inset: true, ..Shadow::default() };
    let moved = inner_edges(&[sliver, ring, drop, glint]);
    assert_eq!(moved[0], glint, "a sliver above becomes a glint along the top inner edge");
    assert_eq!(moved[1], Shadow { inset: true, ..ring });
    assert_eq!((moved[2], moved[3]), (drop, glint));
}

#[derive(Default)]
struct Host {
    presses: u32,
    dark: bool,
}

fn view(s: &Host, cx: &mut Cx<Host>) -> El {
    let p = Paint::new(s.dark, Density::Standard, cx.env().scale);
    let live = Button::new("Save").tone(ButtonTone::Primary).key("save").on_press(|h: &mut Host| h.presses += 1);
    let off = Button::new("Off").key("off").disabled(true).on_press(|h: &mut Host| h.presses += 100);
    let tx = Button::new("Allow…").key("allow").label("Allow Microphone").min_width(120.0).on_press_tx(
        |h: &mut Host, _: &mut Tx| {
            h.presses += 10;
        },
    );
    col().key("root").padding(20.0).gap(8.0).child(live.build(p)).child(off.build(p)).child(tx.build(p))
}

fn runtime() -> Runtime<Host> {
    let spec = AppSpec::new("buttons", (320.0, 200.0), Host::default, view);
    let mut rt = App::new(spec).headless_runtime((320.0, 200.0), Env::new(true, 2.0));
    rt.frame(0.0);
    rt
}

fn info(rt: &Runtime<Host>, key: &str) -> rune::ElementInfo {
    match rt.elements().into_iter().find(|e| e.key.as_deref() == Some(key)) {
        Some(found) => found,
        None => panic!("no element keyed {key}"),
    }
}

#[test]
fn a_button_presses_says_its_name_and_a_disabled_one_does_neither() {
    let mut rt = runtime();
    rt.click("save");
    rt.frame(0.1);
    assert_eq!(rt.state.presses, 1);
    rt.click("allow");
    rt.frame(0.2);
    assert_eq!(rt.state.presses, 11, "on_press_tx runs too");
    rt.click("off");
    rt.frame(0.3);
    assert_eq!(rt.state.presses, 11, "a disabled button ignores the press");

    let (save, off, allow) = (info(&rt, "save"), info(&rt, "off"), info(&rt, "allow"));
    assert_eq!((save.role, save.label.as_deref(), save.focusable), ("button", Some("Save"), true));
    assert_eq!(allow.label.as_deref(), Some("Allow Microphone"), "the spoken label carries its context");
    assert!(allow.rect[2] >= 120.0, "min_width holds: {:?}", allow.rect);
    assert!(!off.focusable, "a disabled button never takes focus");
    assert!((off.layer_opacity - DISABLED_ALPHA).abs() < 1e-6 && save.layer_opacity == 1.0);
    assert_eq!(save.rect[3], 28.0, "a regular button is the kit's large push button");
    let p = Paint::new(true, Density::Standard, 2.0);
    assert_eq!(save.radius, p.m.radii.md);
}

#[test]
fn builds_every_tone_size_and_state_in_both_appearances() {
    for dark in [false, true] {
        for reduced in [false, true] {
            let p = Paint::new(dark, Density::Standard, 2.0).with_reduced_motion(reduced);
            for tone in ButtonTone::ALL {
                for size in ButtonSize::ALL {
                    for disabled in [false, true] {
                        let _ = Button::new("Save")
                            .tone(tone)
                            .size(size)
                            .icon(p.k.glyph.check)
                            .disabled(disabled)
                            .on_press(|_: &mut Host| {})
                            .build(p);
                    }
                }
                let _ = dress(rune::row(), p, tone, p.m.radii.md, true);
            }
        }
    }
}
// ---------------------------------------------------------------------------------------------
// The builder: both press-handler forms, a rolling label, focus opt-out, help and a shortcut.

#[derive(Default)]
struct Rig {
    plain: u32,
    with_tx: u32,
    legacy: u32,
    copied: bool,
}

fn rig_view(s: &Rig, cx: &mut Cx<Rig>) -> El {
    let p = Paint::new(true, Density::Standard, cx.env().scale);
    let plain = Button::new("Plain").key("plain").on_press(|r: &mut Rig| r.plain += 1);
    let with_tx = Button::new("With tx").key("with-tx").on_press(|r: &mut Rig, tx: &mut Tx| {
        r.with_tx += 1;
        tx.instant();
    });
    let legacy = Button::new("Legacy").key("legacy").on_press_tx(|r: &mut Rig, _: &mut Tx| r.legacy += 1);
    let handler = Button::new("Handler").key("handler").on_press(TxHandler::new(|r: &mut Rig, _: &mut Tx| r.plain += 10));
    let label = if s.copied { "Copied" } else { "Copy password" };
    let copy = Button::new(label).key("copy").rolling("copy-label").on_press(|r: &mut Rig| r.copied = true);
    let quiet = Button::new("Quiet").key("quiet").focusable(false).on_press(|r: &mut Rig| r.plain += 100);
    let locked = Button::new("Off").key("locked").focusable(true).disabled(true);
    let lock = Button::new("Lock").key("lock").help("Lock the vault").shortcut("cmd+l");
    let search = Button::new("Search").key("search").shortcut("cmd+k");
    let hint = Button::new("Info").key("hint").help("Only help");
    col()
        .key("root")
        .padding(20.0)
        .gap(4.0)
        .children([plain, with_tx, legacy, handler, copy, quiet, locked, lock, search, hint].map(|b| b.build(p)))
}

fn rig() -> Runtime<Rig> {
    let size = (360.0, 480.0);
    let spec = AppSpec::new("button builder", size, Rig::default, rig_view);
    let mut rt = App::new(spec).headless_runtime(size, Env::new(true, 2.0));
    rt.frame(0.0);
    rt
}

fn rig_info(rt: &Runtime<Rig>, key: &str) -> rune::ElementInfo {
    match rt.elements().into_iter().find(|e| e.key.as_deref() == Some(key)) {
        Some(found) => found,
        None => panic!("no element keyed {key}"),
    }
}

#[test]
fn on_press_takes_a_state_closure_a_tx_closure_or_a_handler_and_on_press_tx_still_works() {
    let mut rt = rig();
    let mut t = 0.0;
    for key in ["plain", "with-tx", "legacy", "handler"] {
        rt.click(key);
        t += 0.1;
        rt.frame(t);
    }
    assert_eq!((rt.state.plain, rt.state.with_tx, rt.state.legacy), (11, 1, 1));
}

#[test]
fn a_rolling_label_rolls_in_place_of_the_plain_label() {
    let mut rt = rig();
    let has = |rt: &Runtime<Rig>, path: &str| rt.elements().into_iter().any(|e| e.path == path);
    assert!(has(&rt, "root/copy/copy-label"), "the label is the rolling text");
    assert!(!has(&rt, "root/copy/label"), "no plain label beside it");
    assert_eq!(rig_info(&rt, "copy").label.as_deref(), Some("Copy password"));
    let ink = ButtonTone::Neutral.material(Paint::new(true, Density::Standard, 2.0)).ink;
    let glyphs: Vec<_> = rt.elements().into_iter().filter(|e| e.path.starts_with("root/copy/copy-label/")).collect();
    assert!(!glyphs.is_empty() && glyphs.iter().all(|e| e.text_color.is_none_or(|c| c == ink)), "in the tone's ink");

    rt.click("copy");
    for i in 1..=40 {
        rt.frame(0.1 + f64::from(i) / 60.0);
    }
    assert!(rt.state.copied);
    assert_eq!(rig_info(&rt, "copy").label.as_deref(), Some("Copied"), "the button says its new label");
    assert!(has(&rt, "root/copy/copy-label"));
}

#[test]
fn a_rolling_label_builds_under_reduce_motion_in_every_tone() {
    for reduced in [false, true] {
        let p = Paint::new(true, Density::Standard, 2.0).with_reduced_motion(reduced);
        for tone in ButtonTone::ALL {
            let _ = Button::new("Copied").tone(tone).rolling("roll").on_press(|_: &mut Rig| {}).build(p);
        }
    }
}

#[test]
fn focusable_false_keeps_a_live_button_out_of_focus_but_pressable() {
    let mut rt = rig();
    assert!(!rig_info(&rt, "quiet").focusable, "opted out of keyboard focus");
    assert!(rig_info(&rt, "plain").focusable, "focusable by default");
    assert!(!rig_info(&rt, "locked").focusable, "a disabled button never takes focus");
    rt.click("quiet");
    rt.frame(0.1);
    assert_eq!(rt.state.plain, 100, "it still presses");
}

#[test]
fn help_and_shortcut_make_the_tooltip_and_the_description() {
    let rt = rig();
    let keys = format_shortcut("cmd+l");
    assert!(!keys.is_empty() && keys != "cmd+l", "an accelerator is written as the platform shows it");
    let lock = rig_info(&rt, "lock");
    assert_eq!(lock.help, Some(format!("Lock the vault  {keys}")));
    assert_eq!(lock.description.as_deref(), Some("Lock the vault"));
    let search = rig_info(&rt, "search");
    assert_eq!(search.help, Some(format!("Search  {}", format_shortcut("cmd+k"))), "the label stands in for help");
    assert_eq!(search.description, None);
    let hint = rig_info(&rt, "hint");
    assert_eq!((hint.help.as_deref(), hint.description.as_deref()), (Some("Only help"), Some("Only help")));
    assert_eq!(rig_info(&rt, "plain").help, None, "no tooltip unless asked");
}

#[test]
fn tooltip_skips_blank_parts() {
    assert_eq!(tooltip(None, "Save", None), None);
    assert_eq!(tooltip(Some("  "), "Save", None), None);
    assert_eq!(tooltip(Some("Saves it"), "Save", Some(" ")), Some("Saves it".to_owned()));
    assert_eq!(tooltip(None, "", Some("⌘S")), Some("⌘S".to_owned()));
}

// ---------------------------------------------------------------------------------------------
// The six directions.

fn directions() -> impl Iterator<Item = Paint> {
    crate::DirectionTheme::ALL
        .into_iter()
        .flat_map(|theme| [false, true].map(|dark| Paint::themed(theme, dark, Density::Standard, 1.25)))
}

fn part<'a>(el: &'a El, key: &str) -> Option<&'a El> {
    el.children.iter().find(|c| c.key_ref() == Some(key))
}

#[test]
fn labels_read_at_rest_hovered_and_pressed_in_every_direction() {
    for p in directions() {
        for tone in [ButtonTone::Primary, ButtonTone::Neutral, ButtonTone::Ghost, ButtonTone::GhostMuted] {
            let m = tone.material(p);
            for (state, (fill, ink)) in ["rest", "hover", "pressed"].into_iter().zip(m.seen(p.spec.bg_panel).into_iter().zip(m.inks())) {
                let ratio = wcag(ink, fill);
                assert!(ratio >= 4.5, "{:?} dark={} {tone:?} {state}: {ratio:.2}", p.theme, p.dark());
            }
        }
    }
}

#[test]
fn dither_curtain_travels_from_the_left_and_reverses_without_layout() {
    let p = Paint::themed(Dither, true, Density::Standard, 1.25);
    let mut rt = Runtime::new(p, |p, _| {
        col().size(240., 90.).child(Button::new("Send").key("send").build(*p).w(180.))
    }, (240., 90.), Env::new(true, 1.25));
    rt.check_live_only(false);
    let advance = |rt: &mut Runtime<Paint>, n| {
        for _ in 0..n { rt.frame(1. / 120.); }
        rt.presented("wash").unwrap().0
    };
    rt.pointer_move(210., 70.);
    let rest = advance(&mut rt, 40);
    let stats = (rt.stats.rebuilds, rt.stats.relayouts);
    let baseline = rt.presented("label").unwrap().0[1];
    rt.pointer_move(100., 16.);
    let middle = advance(&mut rt, 7);
    let end = advance(&mut rt, 40);
    assert!(rest[2] < middle[2] && middle[2] < end[2], "{rest:?} {middle:?} {end:?}");
    assert!((middle[0] - end[0]).abs() < 0.1);
    assert!(rt.presented("label").unwrap().0[1] < baseline);
    rt.pointer_move(210., 70.);
    assert_eq!(advance(&mut rt, 40), rest);
    assert_eq!(stats, (rt.stats.rebuilds, rt.stats.relayouts));
}

#[test]
fn dither_draws_the_curtain_under_the_copy() {
    for dark in [false, true] {
        let p = Paint::themed(Dither, dark, Density::Standard, 2.0);
        let button = Button::new("Extract").icon(p.k.glyph.check).build(p);
        let at = |key: &str| button.children.iter().position(|c| c.key_ref() == Some(key));
        assert_eq!((at("curtain"), at("halo")), (Some(0), Some(1)));
        assert!(at("icon") > at("halo") && at("label") > at("halo"));
        assert!(part(&Button::new("Off").disabled(true).build(p), "curtain").is_none(), "a disabled button does not answer");
    }
}

#[test]
fn computah_reverses_on_hover_and_rings_only_the_default_action() {
    for dark in [false, true] {
        let p = Paint::themed(Computah, dark, Density::Standard, 1.25);
        let default = Button::new("OK").tone(ButtonTone::Primary).build(p);
        assert_eq!(default.vis.fill, p.spec.bg_control);
        assert_eq!(default.vis.radius, PUSH_RADIUS);
        assert_eq!(default.vis.cold.hover_fill, Some(p.text()));
        assert!(part(&default, "default-ring").is_some());
        assert_eq!(part(&default, "label").and_then(|l| l.vis.cold.group_color), Some(p.spec.bg_panel));
        assert!(part(&Button::new("Cancel").build(p), "default-ring").is_none());
        let latched = Button::new("Grid").active(true).build(p);
        assert_eq!(latched.vis.fill, p.spec.primary_fill);
        assert!(part(&latched, "default-ring").is_none());
    }
}

#[test]
fn key_legends_on_a_primary_face_match_its_label() {
    for p in directions() {
        let button = Button::new("Send").label("Send reply").tone(ButtonTone::Primary).shortcut_caps(&["Ctrl", "Enter"]).build(p);
        assert_eq!(button.label_ref(), Some("Send reply  Ctrl Enter"));
        let ink = |el: Option<&El>| el.and_then(|e| e.text.as_ref()).map(|t| t.color);
        let cap = part(&button, "shortcut").map(|chord| &chord.children[0]);
        let Some(label) = ink(part(&button, "label")) else { panic!("{:?}: no label", p.theme) };
        assert_eq!(ink(cap.map(|c| &c.children[0])), Some(label));
        let face = rune_kit::over(button.vis.fill, p.spec.bg_panel);
        let ground = cap.map_or(face, |c| rune_kit::over(c.vis.fill, face));
        assert!(wcag(label, ground) >= 4.5, "{:?} dark={}", p.theme, p.dark());
    }
}
