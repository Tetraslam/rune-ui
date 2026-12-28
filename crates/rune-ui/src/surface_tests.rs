use rune::Color;

use super::*;
use crate::color::lightness;
use crate::theme::{Density, Paint};

fn paints() -> [Paint; 2] {
    [Paint::new(true, Density::Standard, 2.0), Paint::new(false, Density::Standard, 2.0)]
}

/// The rim's visible brightness over `ground`: what the eye compares along the edge.
fn seen(rim: Color, ground: Color) -> f32 {
    lightness(rune_kit::over(rim, ground))
}

#[test]
fn studio_casts_posts_two_shadows_exactly() {
    for (dark, contact, ambient) in [(false, 0.05, 0.07), (true, 0.40, 0.45)] {
        let p = Paint::themed(DirectionTheme::Studio, dark, Density::Standard, 2.0);
        for level in [SurfaceLevel::Panel, SurfaceLevel::Floating, SurfaceLevel::Overlay] {
            assert_eq!(level.drops(p), [(1.0, 2.0, contact), (10.0, 30.0, ambient)], "{level:?}");
            let shadows = level.shadows(p);
            assert_eq!(shadows.len(), 2);
            assert_eq!(shadows[0].color, p.shadow.alpha(contact), "{level:?} dark {dark}");
            assert!(shadows.iter().all(|s| s.x == 0.0 && !s.inset));
        }
        assert!(SurfaceLevel::Card.shadows(p).is_empty(), "a card lies on its sheet");
    }
}

#[test]
fn computah_throws_one_hard_shadow_and_only_from_what_floats() {
    for dark in [false, true] {
        let p = Paint::themed(DirectionTheme::Computah, dark, Density::Standard, 2.0);
        for level in SurfaceLevel::ALL {
            let shadows = level.shadows(p);
            assert_eq!(shadows.len(), usize::from(level.floats()), "{level:?}");
            assert!(shadows.iter().all(|s| (s.x, s.y, s.blur) == (2.0, 2.0, 0.0)), "{level:?}");
        }
    }
}

#[test]
fn only_floating_things_cast_outside_studio() {
    for theme in DirectionTheme::ALL.into_iter().filter(|t| *t != DirectionTheme::Studio) {
        for dark in [false, true] {
            let p = Paint::themed(theme, dark, Density::Standard, 2.0);
            for level in SurfaceLevel::ALL {
                assert_eq!(!level.shadows(p).is_empty(), level.floats(), "{} {level:?}", theme.id());
            }
        }
    }
}

#[test]
fn every_edge_is_one_flat_visible_line() {
    for theme in DirectionTheme::ALL {
        for dark in [false, true] {
            let p = Paint::themed(theme, dark, Density::Standard, 2.0);
            for level in SurfaceLevel::ALL {
                let (top, bottom) = level.rim(p);
                assert_eq!(top, bottom, "{} {level:?}", theme.id());
                let ground = level.fill(p);
                assert_ne!(seen(top, ground), lightness(ground), "{} {level:?}: the edge shows", theme.id());
            }
        }
    }
}

#[test]
fn every_surface_is_opaque() {
    for theme in DirectionTheme::ALL {
        for dark in [false, true] {
            let p = Paint::themed(theme, dark, Density::Standard, 2.0);
            for level in SurfaceLevel::ALL {
                assert_eq!(level.fill(p).a, 1.0, "{} {level:?}", theme.id());
            }
        }
    }
}

#[test]
fn words_keep_their_contrast_on_every_surface() {
    use crate::color::wcag;
    for theme in DirectionTheme::ALL {
        for dark in [false, true] {
            let p = Paint::themed(theme, dark, Density::Standard, 2.0);
            for level in SurfaceLevel::ALL {
                let fill = level.fill(p);
                assert!(wcag(p.text(), fill) >= 7.0, "{} {level:?} dark={dark}", theme.id());
                assert!(wcag(p.muted(), fill) >= 4.5, "{} {level:?} dark={dark}", theme.id());
            }
        }
    }
}

#[test]
fn the_header_rule_is_invisible_at_rest_and_whole_once_scrolled() {
    let (from, to) = SCROLL_RULE;
    assert_eq!(scroll_rule_opacity(0.0), 0.0);
    assert_eq!(scroll_rule_opacity(from), 0.0);
    assert_eq!(scroll_rule_opacity(to), 1.0);
    assert_eq!(scroll_rule_opacity(400.0), 1.0);
    // Rubber-banding past the top and nonsense never show it.
    assert_eq!(scroll_rule_opacity(-30.0), 0.0);
    assert_eq!(scroll_rule_opacity(f32::NAN), 0.0);
    let mid = scroll_rule_opacity((from + to) / 2.0);
    assert!((mid - 0.5).abs() < 1e-6, "a straight ramp: {mid}");
    let mut last = 0.0;
    for step in 0..=40 {
        let at = scroll_rule_opacity(step as f32 * 0.5);
        assert!(at >= last, "never steps back while scrolling down");
        last = at;
    }
}

#[derive(Default)]
struct Pane;

fn long_pane(_: &Pane, _: &mut rune::Cx<Pane>) -> rune::El {
    let p = Paint::new(true, Density::Standard, 2.0);
    let rows = (0..40).map(|at| rune::el().key(format!("row-{at}")).w_full().h(48.0));
    let body = rune::col().key("content").children(rows);
    rune::row()
        .key("root")
        .w_full()
        .h_full()
        .child(crate::settings::SettingsShell::new("General", body).build(p))
}

#[test]
fn the_header_rule_follows_the_body_scroll_without_a_view_rebuild() {
    let mut rt = rune::Runtime::new(Pane, long_pane, (960.0, 640.0), rune::Env::new(true, 2.0));
    rt.frame(0.0);
    let info = |rt: &rune::Runtime<Pane>, key: &str| rt.elements().into_iter().find(|e| e.key.as_deref() == Some(key));
    let rule = |rt: &rune::Runtime<Pane>| info(rt, "header-rule").map(|e| e.opacity);
    assert_eq!(rule(&rt), Some(0.0), "at rest the header and body are one sheet");
    rt.update(|_, tx| tx.scroll_to_y("body", 400.0));
    for at in 1..=30 {
        rt.frame(at as f64 / 60.0);
    }
    assert_eq!(rule(&rt), Some(1.0), "scrolled, the hairline separates the header");

    rt.update(|_, tx| tx.scroll_to_y("body", 0.0));
    for at in 31..=60 {
        rt.frame(at as f64 / 60.0);
    }
    assert_eq!(rule(&rt), Some(0.0), "back at the top it is gone again");
}

#[test]
fn the_settings_shell_builds_at_rest_and_scrolled() {
    for p in paints() {
        for y in [0.0, 10.0, 400.0, f32::NAN] {
            let _ = crate::settings::SettingsShell::new("General", rune::col().key("content")).scroll_y(y).build(p);
        }
        let _ = crate::settings::scroll_body(p, "body", rune::col().key("content"));
    }
}
#[test]
fn callout_rims_keep_their_hue_and_take_the_light_on_top() {
    for p in paints() {
        for tone in [crate::Tone::Accent, crate::Tone::Success, crate::Tone::Warning, crate::Tone::Danger] {
            let Some(state) = p.state(tone) else { continue };
            let (top, bottom) = callout_rim(p, state.border);
            assert!(lightness(top) > lightness(state.border) && lightness(state.border) > lightness(bottom));
            assert!(crate::color::delta_e(top, state.border) < 0.12, "{tone:?} rim stays in its family");
        }
    }
}

#[test]
fn apply_builds_every_level() {
    for p in paints() {
        for level in SurfaceLevel::ALL {
            let _ = apply(rune::col().key("s"), p, level, p.m.radii.lg);
        }
    }
}
#[test]
fn a_control_field_lights_a_step_while_active_and_keeps_its_contact_line() {
    for p in paints() {
        let (rest, lit) = (control_fill(p, false), control_fill(p, true));
        assert_ne!(rest, lit, "dark: {}", p.dark());
        let seen = |c: Color| lightness(rune_kit::over(c, p.k.c.bg_base));
        if p.dark() {
            assert!(seen(lit) > seen(rest));
        } else {
            assert!(seen(lit) < seen(rest));
            assert_eq!(rest, p.spec.bg_control, "at rest a light field takes bg_control");
        }
        assert!((seen(lit) - seen(rest)).abs() < 0.09, "dark: {}", p.dark());
        let contact = control_contact(p);
        assert!(contact.a > 0.0 && contact.a <= 0.3);
    }
}

#[test]
fn a_key_legend_is_eighteen_points_with_a_five_point_corner_and_a_lip() {
    let p = Paint::themed(DirectionTheme::Studio, false, Density::Standard, 2.0);
    let caps = mini_caps(p, "keys", &["k"], KBD_H);
    let cap = &caps.children[0];
    assert_eq!((KBD_H, KBD_RADIUS), (18.0, 5.0));
    assert_eq!(cap.vis.fill, p.spec.bg_card);
    assert_eq!(cap.vis.shadows.len(), 1, "one lip");
}

#[test]
fn control_field_and_mini_caps_build_in_both_appearances() {
    for p in paints() {
        for active in [false, true] {
            let _ = control_field(rune::row().key("field"), p, p.m.radii.md, active);
        }
        for h in [16.0, 18.0, 20.0] {
            let _ = mini_caps(p, "keys", &["⌘", "k"], h);
        }
        let none: [&str; 0] = [];
        let _ = mini_caps(p, "keys", &none, 18.0);
        assert!(tint(p, 0.07, 0.045).a > 0.0);
    }
}

/// What the window paints for a rim `c` authored for sRGB blending, over `ground`: the sRGB
/// pixel a browser would show, which a linear-light window must reproduce.
fn srgb_pixel(c: Color, ground: Color) -> Color {
    crate::color::mix_srgb(ground, c.alpha(1.0), c.a)
}

/// Linear-light source-over: what a window that blends in linear light paints for `c` on `bg`.
fn linear_over(c: Color, bg: Color) -> Color {
    let m = |f: f32, b: f32| c.a * f + (1.0 - c.a) * b;
    Color { r: m(c.r, bg.r), g: m(c.g, bg.g), b: m(c.b, bg.b), a: 1.0 }
}

/// A paint for a window that blends in sRGB (`true`) or in linear light (`false`), its kit
/// resolved for that mode. Call the surface functions under the same `with_blend`, as a view
/// does.
fn paint_blending(srgb: bool, dark: bool) -> Paint {
    rune::theme::with_blend(srgb, || Paint::new(dark, Density::Standard, 2.0))
}

fn linear<R>(f: impl FnOnce() -> R) -> R {
    rune::theme::with_blend(false, f)
}

#[test]
fn rims_paint_the_same_edge_whichever_way_the_window_blends() {
    assert!(rune::theme::with_blend(true, rune::theme::blends_srgb), "a window blends in sRGB by default");
    assert!(!linear(rune::theme::blends_srgb));
    for dark in [false, true] {
        let srgb = paint_blending(true, dark);
        let linear_p = paint_blending(false, dark);
        for level in SurfaceLevel::ALL {
            let (a_top, a_bottom) = level.rim(srgb);
            let (l_top, l_bottom) = linear(|| level.rim(linear_p));
            let ground = level.fill(srgb);
            for (authored, resolved) in [(a_top, l_top), (a_bottom, l_bottom)] {
                let want = srgb_pixel(authored, ground);
                let got = linear_over(resolved, ground);
                let off = crate::color::delta_e(got, want);
                assert!(off < 0.01, "{level:?} dark={dark}: the linear rim lands {off:.4} off the sRGB pixel");
            }
        }
    }
}

#[test]
fn controls_and_their_shadows_are_blend_correct_too() {
    for dark in [false, true] {
        let srgb = paint_blending(true, dark);
        let linear_p = paint_blending(false, dark);
        let page = srgb.k.c.bg_base;
        for active in [false, true] {
            let authored = control_fill(srgb, active);
            let resolved = linear(|| control_fill(linear_p, active));
            if authored.a < 1.0 {
                assert_ne!(authored, resolved, "dark={dark} active={active}: a wash re-solves");
                let off = crate::color::delta_e(linear_over(resolved, page), srgb_pixel(authored, page));
                assert!(off < 0.01, "dark={dark} active={active}: a control's wash keeps its pixel, {off:.4} off");
            }
        }
        let ground = page;
        let (a_top, a_bottom) = control_rim(srgb);
        let (l_top, l_bottom) = linear(|| control_rim(linear_p));
        for (authored, resolved) in [(a_top, l_top), (a_bottom, l_bottom)] {
            let off = crate::color::delta_e(linear_over(resolved, ground), srgb_pixel(authored, ground));
            assert!(off < 0.01, "a control's rim keeps its pixel: {off:.4}");
        }
        let authored = control_contact(srgb);
        let resolved = linear(|| control_contact(linear_p));
        let off = crate::color::delta_e(linear_over(resolved, page), srgb_pixel(authored, page));
        assert!(off < 0.01, "the contact line keeps its pixel: {off:.4}");
    }
}