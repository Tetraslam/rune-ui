//! The six directions in both appearances, and Specimen in all twenty palettes: exact tokens,
//! contrast floors, polarity, type roles, density invariants and kit wiring.

use super::*;
use crate::color::{self, Cvd, StatusPalette, delta_e, luminance, simulate, srgb, stevens, wcag};

/// Every spec the kit can resolve: ten from the plain directions, twenty from Specimen.
fn every_spec() -> Vec<(String, &'static ThemeSpec)> {
    let plain = DirectionTheme::ALL.into_iter().filter(|&t| t != DirectionTheme::Specimen);
    let mut specs: Vec<_> = plain
        .flat_map(|t| [false, true].map(|dark| (format!("{} dark={dark}", t.id()), t.spec(dark))))
        .collect();
    specs.extend(SpecimenPalette::ALL.map(|p| (p.id().to_owned(), ThemeSpec::for_specimen_palette(p))));
    specs
}

#[test]
fn six_directions_have_unique_ids_and_round_trip() {
    assert_eq!(THEME_COUNT, 6);
    assert_eq!(DirectionTheme::ALL.map(DirectionTheme::id), ["studio", "editorial", "specimen", "drafting", "computah", "dither"]);
    assert_eq!(DirectionTheme::VANGUARD, DirectionTheme::all());
    assert_eq!(DirectionTheme::default(), DirectionTheme::Studio);
    for (i, theme) in DirectionTheme::ALL.into_iter().enumerate() {
        assert_eq!(theme.index(), i);
        assert_eq!(DirectionTheme::from_id(theme.id()), Some(theme));
        assert!(!theme.label().is_empty() && !theme.summary().is_empty());
        for dark in [false, true] {
            assert_eq!(theme.spec(dark).dark, dark, "{}", theme.id());
        }
    }
    assert_eq!(DirectionTheme::from_id("blueprint"), Some(DirectionTheme::Drafting));
    assert_eq!(DirectionTheme::from_id("pico-8"), None);
}

#[test]
fn specimen_palettes_round_trip_and_pair_across_appearances() {
    use SpecimenPalette::*;
    let mut ids = std::collections::BTreeSet::new();
    for (i, palette) in SpecimenPalette::ALL.into_iter().enumerate() {
        assert_eq!(palette.index(), i);
        assert!(ids.insert(palette.id()));
        for name in [palette.id().to_owned(), palette.label().to_owned(), format!("{palette:?}"), palette.id().replace('-', "_")] {
            assert_eq!(SpecimenPalette::parse(&name), Some(palette), "{name}");
        }
        assert_eq!(palette.for_dark(palette.dark()), palette);
        for dark in [false, true] {
            assert_eq!(palette.for_dark(dark).dark(), dark, "{palette:?}");
        }
        let spec = ThemeSpec::for_specimen_palette(palette);
        assert_eq!(spec.dark, palette.dark());
        assert!(std::ptr::eq(spec, ThemeSpec::for_specimen_palette(palette)), "specs are cached");
    }
    assert_eq!(SpecimenPalette::default(), OxidePhosphor);
    assert_eq!(SpecimenPalette::parse(""), None);
    assert_eq!(SpecimenPalette::parse("oxide"), None);
    for (dark, palette) in [(true, OxidePhosphor), (false, BraunPutty)] {
        assert!(std::ptr::eq(DirectionTheme::Specimen.spec(dark), ThemeSpec::for_specimen_palette(palette)));
    }
}

#[test]
fn specimen_palettes_are_told_apart() {
    for (i, a) in SpecimenPalette::ALL.into_iter().enumerate() {
        for &b in &SpecimenPalette::ALL[..i] {
            let (x, y) = (ThemeSpec::for_specimen_palette(a), ThemeSpec::for_specimen_palette(b));
            let apart = delta_e(x.bg_panel, y.bg_panel) + delta_e(x.accent, y.accent);
            assert!(apart > 0.05, "{a:?} and {b:?} differ by {apart:.3}");
        }
    }
}

/// The colours the vision fixes. Contrast calibration must not move them.
#[test]
fn fixed_tokens_survive_calibration() {
    use DirectionTheme::*;
    // (direction, dark, window, panel, ink, muted, accent)
    for (theme, dark, window, panel, ink, muted, accent) in [
        (Editorial, false, 0xf4f0e6, 0xfcfbf7, 0x1a1715, 0x514b45, 0x7e222b),
        (Editorial, true, 0x12100e, 0x1a1714, 0xefeae0, 0x9e9589, 0xd87266),
        (Drafting, false, 0xf4f1e8, 0xfbf9f4, 0x1e1d1a, 0x5e5b54, 0xc43c24),
        (Drafting, true, 0x141514, 0x1b1c1b, 0xe8e5dc, 0x96938a, 0xe58a3c),
        (Computah, true, 0x101110, 0x171817, 0xdfddd6, 0x8e8c85, 0xc99b63),
    ] {
        let s = theme.spec(dark);
        let got = [s.bg_window, s.bg_panel, s.ink, s.ink_muted, s.accent, s.accent_ink];
        assert_eq!(got, [window, panel, ink, muted, accent, accent].map(srgb), "{theme:?} dark={dark}");
    }
    let card = Computah.spec(false);
    assert_eq!([card.bg_window, card.bg_panel, card.ink], [0xdcdad4, 0xfbfbf9, 0x1a1a18].map(srgb));
    for (dark, ground, substrate, accent) in [(true, 0x07090d, 0x132634, 0xa3d9a5), (false, 0xf2f4f3, 0xdce4e0, 0x13795b)] {
        let s = Dither.spec(dark);
        assert_eq!([s.bg_window, s.bg_control, s.accent, s.accent_ink], [ground, substrate, accent, accent].map(srgb));
    }
    let day = Studio.spec(false);
    assert_eq!(
        [day.bg_window, day.bg_panel, day.ink, day.ink_muted, day.ink_ghost, day.shadow_color],
        [0xf5f5f3, 0xfefefc, 0x17181c, 0x464850, 0xa9acb3, 0x1b2030].map(srgb)
    );
    // `post` sets this tier at 3.7:1. It is small text here, so it is darkened to the floor.
    assert!(wcag(srgb(0x7b7e87), day.bg_window) < 4.5 && delta_e(day.ink_faint, srgb(0x7b7e87)) < 0.09);
    let night = Studio.spec(true);
    assert_eq!(
        [night.bg_window, night.bg_panel, night.ink, night.ink_muted, night.ink_faint, night.ink_ghost],
        [0x0e0d0c, 0x1a1917, 0xeceae4, 0xbdbab3, 0x8b8881, 0x5f5c57].map(srgb)
    );
}

#[test]
fn every_spec_holds_contrast_and_polarity() {
    for (tag, s) in every_spec() {
        assert_eq!(luminance(s.ink) > luminance(s.bg_panel), s.dark, "{tag}: polarity");
        let grounds = [("window", s.bg_window), ("sidebar", s.bg_sidebar), ("panel", s.bg_panel), ("card", s.bg_card)];
        for (name, bg) in grounds {
            for (role, ink, floor) in
                [("body", s.ink, 7.0), ("muted", s.ink_muted, 4.5), ("faint", s.ink_faint, 4.5), ("accent", s.accent_ink, 4.5)]
            {
                let ratio = wcag(ink, bg);
                assert!(ratio >= floor, "{tag}: {role} on {name} is {ratio:.2}, under {floor}");
            }
        }
        for (role, ink, bg, floor) in [
            ("body on control", s.ink, s.bg_control, 7.0),
            ("muted on control", s.ink_muted, s.bg_control, 4.5),
            ("primary", s.primary_ink, s.primary_fill, 4.5),
            ("on accent", s.accent_on, s.accent, 4.5),
            ("selected", s.select_ink, s.select_fill, 4.5),
            ("selected meta", s.select_muted, s.select_fill, 4.5),
            ("header", s.header_ink, s.header_fill, 4.5),
            ("focus", s.focus, s.bg_panel, 3.0),
        ] {
            let ratio = wcag(ink, bg);
            assert!(ratio >= floor, "{tag}: {role} is {ratio:.2}, under {floor}");
        }
        // Hierarchy: each tier is quieter than the one above it.
        let tiers = [s.ink, s.ink_muted, s.ink_faint, s.ink_ghost].map(|c| wcag(c, s.bg_panel));
        assert!(tiers.windows(2).all(|t| t[0] > t[1]), "{tag}: ink tiers {tiers:?}");
        for role in [s.status.success, s.status.warning, s.status.danger, s.status.info] {
            let st = role.over(s.bg_card);
            assert!(wcag(st.fg, s.bg_card) >= 4.4 && wcag(st.fg, st.bg) >= 4.4, "{tag}: status ink");
            assert!(wcag(st.icon, s.bg_card) >= 3.0, "{tag}: status mark");
        }
        assert!(s.radii.non_decreasing(), "{tag}: radii");
    }
}

#[test]
fn computah_highlights_reach_both_the_spec_and_kit() {
    for dark in [false, true] {
        for (i, accent) in ComputahAccent::ALL.into_iter().enumerate() {
            let p = Paint::themed_with_inks(DirectionTheme::Computah, dark, Density::Compact, 1.25, SpecimenPalette::default(), accent);
            assert_eq!(p.spec.accent, p.categorical_ink(i));
            assert_eq!(p.categorical_ink(i + 6), p.categorical_ink(i));
            assert_eq!(p.k.c.icon_accent, p.spec.accent_ink);
            assert_eq!(p.k.c.border_focus, p.spec.focus);
            assert!(wcag(p.spec.accent_ink, p.spec.bg_panel) >= 4.5);
        }
    }
}

#[test]
fn only_editorial_sets_a_serif() {
    use rune::tok::Family;
    for (tag, s) in every_spec() {
        let named = s.type_voice.families().into_iter().any(|f| matches!(f, Family::Named(_)));
        assert_eq!(named, tag.starts_with("editorial"), "{tag}");
    }
    for dark in [false, true] {
        let voice = DirectionTheme::Editorial.spec(dark).type_voice;
        assert_eq!([voice.display_family, voice.reading_family], [crate::fonts::SERIF; 2]);
        assert_eq!([voice.body_family, voice.label_family], [Family::Sans; 2]);
        let p = Paint::themed(DirectionTheme::Editorial, dark, Density::Roomy, 2.);
        assert_eq!((p.headline().size, p.headline().tracking), (26., -0.45));
        assert_eq!((p.reading().size, p.reading().line_height), (16.5, 26.));
        assert!(p.description().italic && p.description().family == crate::fonts::SERIF);
        assert_eq!(p.meta().family, Family::Mono);
    }
}

#[test]
fn corners_follow_the_direction() {
    let paint = |theme| Paint::themed(theme, false, Density::Standard, 2.0);
    assert_eq!(paint(DirectionTheme::Computah).round(14.0), 0.0, "a square direction rounds nothing");
    assert_eq!(paint(DirectionTheme::Studio).round(14.0), 14.0, "a soft direction keeps a modal's corner");
    let crisp = paint(DirectionTheme::Specimen);
    assert!(crisp.round(14.0) <= crisp.spec.radii.xl + 2.0, "a crisp direction caps it near its own largest");
    for theme in DirectionTheme::ALL {
        let p = paint(theme);
        assert_eq!(p.m.radii, p.spec.radii);
        assert!(p.round(p.spec.radii.lg) <= p.spec.radii.lg, "{}: rounding never grows a corner", theme.id());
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

#[test]
fn every_direction_bundles_the_faces_it_sets_type_in() {
    use rune::tok::Family;
    for theme in DirectionTheme::ALL {
        let voice = theme.spec(false).type_voice;
        let files = theme.fonts();
        for core in crate::fonts::CORE {
            assert!(files.contains(core), "{}: missing a core face", theme.id());
        }
        for family in voice.families() {
            if let Family::Named(name) = family {
                let needed = crate::fonts::files(family);
                assert!(!needed.is_empty(), "{}: no font file registered for {name}", theme.id());
                for file in needed {
                    assert!(files.contains(file), "{}: {name} is not bundled", theme.id());
                }
            }
        }
        // Nothing is listed twice, and the whole set stays inside the full registry.
        for (at, file) in files.iter().enumerate() {
            assert!(!files[..at].contains(file), "{}: a face is listed twice", theme.id());
            assert!(crate::fonts::FONTS.contains(file), "{}: a face outside FONTS", theme.id());
        }
    }
}

#[test]
fn type_roles_keep_their_order_in_every_direction() {
    for theme in DirectionTheme::ALL {
        let p = Paint::themed(theme, false, Density::Standard, 2.0);
        let tag = theme.id();
        // A headline never sets smaller than a content title, nor a title smaller than a caption.
        assert!(p.headline().size >= p.display().size, "{tag}: headline under display");
        assert!(p.display().size >= p.title().size, "{tag}: display under title");
        assert!(p.title().size >= p.meta().size.min(p.row_title().size), "{tag}: title under body");
        // Every role has a line that holds its own type.
        for (role, style) in [
            ("title", p.title()),
            ("display", p.display()),
            ("headline", p.headline()),
            ("label", p.label()),
            ("row", p.row_title()),
            ("description", p.description()),
            ("meta", p.meta()),
            ("reading", p.reading()),
        ] {
            assert!(style.size >= 9.0, "{tag}: {role} at {} is too small to read", style.size);
            assert!(style.line_height >= style.size, "{tag}: {role} line {} under its size {}", style.line_height, style.size);
        }
    }
}

#[test]
fn data_ramp_separates_all_four_series_in_every_theme() {
    for &theme in DirectionTheme::all() {
        for dark in [false, true] {
            let data = Paint::themed(theme, dark, Density::Standard, 2.0).data_ramp();
            for (i, &a) in data.iter().enumerate() {
                for &b in &data[..i] {
                    assert!(
                        (luminance(a) - luminance(b)).abs() > 0.06 && delta_e(a, b) > 0.07,
                        "{theme:?} dark={dark}: {a:?} vs {b:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn workspace_backdrop_tracks_the_host_renderer() {
    use rune::{Env, RendererKind, Runtime};
    assert_eq!(Paint::new(false, Density::Standard, 1.).renderer, RendererKind::Gpu);
    let mut rt = Runtime::new(
        crate::WorkspaceState::new(DirectionTheme::Dither, false),
        |ws, cx| {
            let p = ws.paint(cx);
            assert_eq!(p.renderer, cx.renderer_kind());
            assert_eq!(Paint::from_cx(cx, None, ws.density).renderer, p.renderer);
            rune::el().key("root").size(320., 200.).children(crate::ornament::backdrop(p))
        },
        (320., 200.),
        Env::new(false, 1.),
    );
    for renderer in [RendererKind::Gpu, RendererKind::Cpu, RendererKind::Gpu] {
        rt.set_renderer_kind(renderer);
        rt.frame(0.016);
        assert!(rt.presented("atmosphere").is_some());
        // Only the CPU art has a source subtree under the shaded layer.
        let fallback = rt.elements().iter().any(|e| !e.exiting && e.path.contains("/atmosphere/warp/"));
        assert_eq!(fallback, renderer.is_cpu(), "{renderer:?}");
    }
}
