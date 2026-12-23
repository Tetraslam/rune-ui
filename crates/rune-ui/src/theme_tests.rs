//! Exhaustive theme tests across all 43 directions × 2 appearances (86 complete themes):
//! WCAG contrast floors, light/dark polarity, status readability, density invariants, and kit wiring.

use super::*;
use crate::color::{self, Cvd, StatusPalette, delta_e, luminance, simulate, stevens, wcag};

#[test]
fn all_43_directions_have_unique_ids_and_round_trip() {
    let mut ids = std::collections::BTreeSet::new();
    for theme in DirectionTheme::ALL {
        assert!(ids.insert(theme.id()), "duplicate theme id: {}", theme.id());
        assert_eq!(DirectionTheme::from_id(theme.id()), Some(theme));
        assert!(!theme.label().is_empty());
        assert!(!theme.summary().is_empty());
    }
    assert_eq!(ids.len(), THEME_COUNT);
    assert_eq!(THEME_COUNT, 43);
}

#[test]
fn every_direction_in_both_appearances_holds_wcag_and_polarity() {
    for theme in DirectionTheme::ALL {
        for dark in [false, true] {
            let spec = theme.spec(dark);
            let p = Paint::themed(theme, dark, Density::Standard, 2.0);
            let tag = format!("{} ({})", theme.id(), if dark { "dark" } else { "light" });

            // 1. Polarity check: dark themes have lighter ink than ground; light themes have darker ink.
            if dark {
                assert!(
                    luminance(spec.ink) > luminance(spec.bg_panel),
                    "{tag}: dark theme ink must be lighter than panel"
                );
            } else {
                assert!(
                    luminance(spec.ink) < luminance(spec.bg_panel),
                    "{tag}: light theme ink must be darker than panel"
                );
            }

            // 2. Primary ink contrast across panel, card, sidebar, window.
            for (name, bg) in [
                ("panel", spec.bg_panel),
                ("card", spec.bg_card),
                ("sidebar", spec.bg_sidebar),
                ("window", spec.bg_window),
            ] {
                let ratio = wcag(spec.ink, bg);
                assert!(ratio >= 4.5, "{tag}: ink on {name} has contrast {ratio:.2} < 4.5");
            }

            // 3. Muted & faint text floors on panel and card.
            for (name, bg) in [("panel", spec.bg_panel), ("card", spec.bg_card)] {
                let muted = wcag(spec.ink_muted, bg);
                assert!(muted >= 4.4, "{tag}: muted ink on {name} has contrast {muted:.2} < 4.4");
                let faint = wcag(spec.ink_faint, bg);
                assert!(faint >= 3.0, "{tag}: faint ink on {name} has contrast {faint:.2} < 3.0");
            }

            // 4. Accent ink on panel & card, and primary button ink on primary fill.
            let accent_ratio = wcag(spec.accent_ink, spec.bg_card);
            assert!(accent_ratio >= 4.4, "{tag}: accent_ink on card has contrast {accent_ratio:.2}");
            let primary_ratio = wcag(spec.primary_ink, spec.primary_fill);
            assert!(primary_ratio >= 4.4, "{tag}: primary_ink on primary_fill has contrast {primary_ratio:.2}");

            // 5. Status roles read cleanly on card and on their own wash.
            let c = &p.k.c;
            for (role_name, st) in [
                ("success", c.success),
                ("warning", c.warning),
                ("danger", c.danger),
                ("info", c.info),
            ] {
                let on_card = wcag(st.fg, spec.bg_card);
                let on_wash = wcag(st.fg, st.bg);
                assert!(on_card >= 4.4, "{tag}: {role_name} ink on card = {on_card:.2}");
                assert!(on_wash >= 4.4, "{tag}: {role_name} ink on wash = {on_wash:.2}");
            }

            // 6. Radii invariant.
            assert!(spec.radii.non_decreasing(), "{tag}: radii must be non-decreasing");
            assert_eq!(p.m.radii, spec.radii);
        }
    }
}

#[test]
fn density_profiles_round_trip_and_hold_order() {
    for density in Density::ALL {
        assert_eq!(Density::from_index(density.index()), density);
    }
    assert_eq!(Density::from_index(99), Density::Standard);
    const { assert!(COMPACT.row_h < STANDARD.row_h && STANDARD.row_h < ROOMY.row_h) };
    const { assert!(COMPACT.gutter < STANDARD.gutter && STANDARD.gutter < ROOMY.gutter) };
}

#[test]
fn paint_guards_hairline_and_builds_all_kits() {
    assert_eq!(Paint::new(false, Density::Standard, 0.0).hair, 1.0);
    assert_eq!(Paint::new(true, Density::Compact, 2.0).hair, 0.5);
    for density in Density::ALL {
        for dark in [false, true] {
            let k = kit(dark, density);
            assert_eq!(k.dark, dark);
            assert!(k.metrics.checkbox.is_some());
        }
    }
}

#[test]
fn stevens_and_cvd_helpers_behave_consistently() {
    let black = Color::BLACK;
    let white = Color::WHITE;
    assert!(stevens(black, white) > 90.0);
    assert!(stevens(white, black) < -90.0);
    assert!((wcag(black, white) - 21.0).abs() < 0.05);

    for dark in [false, true] {
        let pal = StatusPalette::for_appearance(dark);
        let [ok, warn, danger] = pal.triple();
        for cvd in Cvd::ALL {
            for (a, b) in [(ok.ink, warn.ink), (warn.ink, danger.ink), (ok.ink, danger.ink)] {
                let d = delta_e(simulate(a, cvd), simulate(b, cvd));
                assert!(d >= 0.04, "CVD {cvd:?} dark={dark} delta_e={d:.4}");
            }
        }
    }
    let _ = color::lightness(white);
}
