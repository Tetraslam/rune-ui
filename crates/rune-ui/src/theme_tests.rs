//! Exhaustive theme tests across all 27 directions × 2 appearances (54 complete themes):
//! WCAG contrast floors, light/dark polarity, status readability, density invariants, and kit wiring.

use super::*;
use crate::color::{self, Cvd, StatusPalette, delta_e, luminance, simulate, stevens, wcag};

#[test]
fn light_header_and_sidebar_inks_clear_their_painted_grounds() {
    use crate::color::srgb;
    let nerv = DirectionTheme::EvangelionNerv.spec(false);
    assert_eq!((nerv.primary_fill, nerv.primary_ink), (srgb(0xc83e00), rune::Color::WHITE));
    assert!(wcag(nerv.primary_fill, nerv.primary_ink) >= 5.);
    let aero = DirectionTheme::FrutigerAero.spec(false);
    assert!(wcag(aero.status.success.ink, srgb(0x71c1f3)) >= 4.6);
    let wood = DirectionTheme::UkiyoeWoodblock.spec(false);
    let sky = color::mix_srgb(wood.material.backdrop.unwrap().0, srgb(0x123f68), 0.24);
    for ink in [wood.ink_muted, wood.ink_faint] {
        assert!(wcag(ink, sky) >= 4.5);
    }
}

#[test]
fn all_27_directions_have_unique_ids_and_round_trip() {
    let mut ids = std::collections::BTreeSet::new();
    for theme in DirectionTheme::ALL {
        assert!(ids.insert(theme.id()), "duplicate theme id: {}", theme.id());
        assert_eq!(DirectionTheme::from_id(theme.id()), Some(theme));
        assert!(!theme.label().is_empty());
        assert!(!theme.summary().is_empty());
    }
    assert_eq!(ids.len(), THEME_COUNT);
    assert_eq!(THEME_COUNT, 27);
    assert_eq!(DirectionTheme::VANGUARD, &DirectionTheme::ALL[..24]);
    assert_eq!(DirectionTheme::EXPERIMENTAL, &DirectionTheme::ALL[24..]);
    use DirectionTheme::*;
    assert_eq!(&DirectionTheme::VANGUARD[20..], &[GameBoyDmg, TransitSignage, ReceiptThermal, EditorialGrandeur]);
    assert_eq!(DirectionTheme::EXPERIMENTAL, &[HandDrawnSketch, Neobrutalism, Pico8]);
    for (i, t) in DirectionTheme::ALL.into_iter().enumerate() {
        assert_eq!(t.index(), i);
        assert_eq!(t.tier() == crate::surface::ThemeTier::Vanguard, i < 24);
    }
    assert_eq!(DirectionTheme::from_id("native-material"), Some(DirectionTheme::RawText));
}

#[test]
fn kinetic_slab_preserves_all_four_hit_corners() {
    use rune::{Env, Runtime, el};
    let mut rt = Runtime::new(
        0,
        |_, _| {
            let p = Paint::themed(DirectionTheme::KineticMenu, true, Density::Standard, 2.);
            let row = el().key("target").absolute(8., 8.).size(144., 48.).on_press(|n: &mut i32| *n += 1);
            el().size(160., 64.).child(crate::ornament::selected(row, p, 0.))
        },
        (160., 64.),
        Env::new(true, 2.),
    );
    rt.frame(0.);
    // Include the two-point shadow: it must not extend the active rectangle.
    for (i, (x, y)) in [(8.25, 8.25), (151.75, 8.25), (8.25, 55.75), (151.75, 55.75), (153., 32.), (80., 57.)].into_iter().enumerate() {
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame((i + 1) as f64 * 0.02);
        assert_eq!(rt.state, (i as i32 + 1).min(4), "{x}, {y}: {:?}", rt.presented("target"));
    }
}

#[test]
fn vanguard_registers_rules_and_slabs_keep_distinct_inks() {
    use crate::surface::{SurfaceLevel, control_rim};
    use DirectionTheme::*;
    use color::srgb;

    let print = EditorialGrandeur.spec(false);
    assert_eq!(print.accent, srgb(0x7a1f2b));
    assert!(wcag(print.accent, print.bg_window) >= 7.);
    assert_eq!(print.idiom.divider, Divider::Double);
    assert_eq!(ReceiptThermal.spec(false).idiom.divider, Divider::Dashed);
    for dark in [false, true] {
        let archive = MuseumArchive.spec(dark);
        let deco = ArtDeco.spec(dark);
        assert_eq!(archive.accent, srgb(if dark { 0x7fa7d4 } else { 0x25466b }));
        assert!(delta_e(archive.accent, deco.accent) > 0.15);
        assert!(wcag(deco.accent, deco.bg_window) >= 4.5);
        assert_eq!(deco.select_fill, color::mix_srgb(deco.bg_panel, deco.accent, 0.11));
        assert!(wcag(deco.select_muted, deco.select_fill) >= 4.5);
    }
    let p = Paint::themed(KineticMenu, true, Density::Standard, 2.);
    let (ink, meta) = crate::ornament::selected_inks(p);
    assert_eq!((ink, meta), (srgb(0x0c0c0e), srgb(0x0c0c0e)));
    assert!(wcag(meta, p.spec.select_fill) >= 4.5);
    assert_eq!(SurfaceLevel::Panel.rim(p).0, srgb(0x484852));
    assert_eq!(SurfaceLevel::Card.rim(p).0, srgb(0xf6f6f4));
    assert_eq!(control_rim(p).0, srgb(0xf6f6f4));
    let swiss = SwissTypographic.spec(false);
    assert_eq!((swiss.border_width, swiss.border_strong), (1., srgb(0)));
    assert_ne!(swiss.border, swiss.border_strong);
}

#[test]
fn vanguard_chrome_keeps_its_material_in_both_appearances() {
    use crate::surface::SurfaceLevel;
    for dark in [false, true] {
        let paint = |theme| Paint::themed(theme, dark, Density::Standard, 1.25);
        let mac = paint(DirectionTheme::RetroClassicMac).spec;
        assert_eq!(mac.select_fill, color::srgb(if dark { 0xf0f4fa } else { 0 }));
        assert_eq!(mac.select_ink, color::srgb(if dark { 0x101216 } else { 0xffffff }));
        assert!(wcag(mac.select_ink, mac.select_fill) >= 7.);
        for surface in [mac.bg_panel, mac.bg_window, mac.bg_card, mac.bg_sidebar] {
            assert!(wcag(mac.ink, surface) >= 7.);
        }
        let win = paint(DirectionTheme::RetroWin95);
        let face = color::srgb(if dark { 0x4f5864 } else { 0xc0c0c0 });
        assert_eq!(win.spec.bg_window, face);
        let well = color::srgb(if dark { 0x1b2028 } else { 0xffffff });
        assert_eq!(win.spec.bg_well, Some(well));
        assert_eq!(crate::surface::control_fill(win, false), well);
        for level in SurfaceLevel::ALL {
            assert_eq!(level.fill(win), face);
            assert!(level.drops(paint(DirectionTheme::UkiyoeWoodblock)).is_empty());
        }
        let nerv = paint(DirectionTheme::EvangelionNerv);
        if dark {
            assert_eq!(nerv.spec.select_fill, color::srgb(0x1f0e03));
        }
        for theme in [DirectionTheme::BraunFunctionalism, DirectionTheme::SwissTypographic] {
            let spec = paint(theme).spec;
            let info = spec.status.info.signal;
            for neighbor in [spec.ink, spec.accent, spec.status.success.signal] {
                assert!(delta_e(info, neighbor) > 0.10, "{theme:?}: indistinct budget segments");
            }
            assert!(wcag(info, spec.bg_panel) >= 3.);
        }
        assert_eq!(nerv.danger(), nerv.spec.status.danger.signal);
        assert_ne!(nerv.danger(), nerv.accent());
        assert_ne!(nerv.muted(), nerv.accent());
        assert_eq!(SurfaceLevel::Panel.backdrop_blur(paint(DirectionTheme::FrutigerAero)), Some(10.));
    }
}

#[test]
fn signal_inks_and_knockouts_survive_contrast_calibration() {
    use DirectionTheme::*;
    use color::srgb;
    let rain = RetroWin95.spec(true);
    assert_eq!(rain.header_fill, srgb(0x244a8a));
    assert_eq!(rain.select_fill, srgb(0x193c80));
    assert!(wcag(rain.select_fill, rain.bg_sidebar) >= 1.25);
    assert_eq!(rain.select_ink, srgb(0xffffff));
    assert_eq!(rain.accent_ink, srgb(0xb0d6ff));
    let bevel = [rain.bevel_light, rain.bg_panel, rain.bevel_dark, rain.border_strong];
    assert!(bevel.windows(2).all(|pair| luminance(pair[0]) - luminance(pair[1]) >= 0.038));
    assert_eq!(SwissTypographic.spec(true).accent_ink, srgb(0xff3b30));
    assert_eq!(Lens.spec(true).select_fill, srgb(0x1e3c59));
    for dark in [false, true] {
        let transit = Paint::themed(TransitSignage, dark, Density::Standard, 2.);
        let s = transit.spec;
        assert!(s.idiom.band_titles);
        assert_ne!(s.select_fill, s.header_fill);
        if !dark {
            assert_eq!(s.select_fill, srgb(0x0039a6));
            assert_eq!(s.select_ink, srgb(0xffffff));
        }
        let editorial = EditorialGrandeur.spec(dark);
        assert_eq!(editorial.idiom.tab, TabStyle::Underline);
        assert_ne!(editorial.select_fill, editorial.bg_panel);
        assert!(wcag(s.header_fill, s.header_ink) >= 7.);
        for role in [s.status.success, s.status.warning, s.status.danger, s.status.info] {
            assert!(wcag(crate::ornament::ink_on(transit, role.signal), role.signal) >= 4.5);
        }
        let lcd = GameBoyDmg.spec(dark);
        assert_eq!(lcd.select_fill, srgb(if dark { 0x78c8a0 } else { 0x0f380f }));
        assert_eq!(lcd.select_ink, srgb(if dark { 0x0b1a16 } else { 0xc4cfa1 }));
        assert!(wcag(lcd.select_fill, lcd.select_ink) >= 7.);
        for bg in [lcd.bg_control, lcd.bg_sidebar, lcd.bg_panel, lcd.bg_card, lcd.bg_window] {
            assert!(wcag(lcd.ink, bg) >= 7.);
            for ink in [lcd.ink_muted, lcd.ink_faint, lcd.accent_ink] {
                assert!(wcag(ink, bg) >= 4.5);
            }
        }
        let win = RetroWin95.spec(dark).type_voice;
        assert_eq!(win.body_family, crate::fonts::WIN95);
        assert_eq!(win.reading_family, rune::tok::Family::Sans);
        assert!(!TufteDataInk.spec(dark).type_voice.label_italic);
        let hardware = HardwareSpecimen.spec(dark);
        assert_ne!(hardware.accent, hardware.status.success.signal);
        assert_ne!(hardware.accent, hardware.status.info.signal);
        let aero = FrutigerAero.spec(dark);
        assert_eq!(aero.select_ink, srgb(0xffffff));
        assert_eq!(aero.select_fill, srgb(if dark { 0x074382 } else { 0x0756a6 }));
        let highlight = color::mix_srgb(aero.select_fill, aero.select_ink, 0.08);
        assert!(wcag(aero.select_muted, highlight) >= 4.5);
        assert!(aero.detail_sheet);
    }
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
                assert!(muted >= 4.5, "{tag}: muted ink on {name} has contrast {muted:.2} < 4.5");
                let faint = wcag(spec.ink_faint, bg);
                assert!(faint >= 4.5, "{tag}: faint ink on {name} has contrast {faint:.2} < 4.5");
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

#[test]
fn every_direction_bundles_the_faces_it_sets_type_in() {
    use rune::tok::Family;
    for theme in DirectionTheme::ALL {
        let voice = theme.spec(false).type_voice;
        let files = theme.fonts();
        for core in crate::fonts::CORE {
            assert!(files.contains(core), "{}: missing a core face", theme.id());
        }
        for family in [voice.display_family, voice.body_family, voice.label_family, voice.meta_family, voice.reading_family, voice.mono_family] {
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
        // A pixel face only ever sets on its own grid.
        let snap = p.spec.type_voice.snap;
        if snap > 0.0 {
            for style in [p.title(), p.display(), p.label(), p.row_title(), p.meta(), p.tag()] {
                assert!((style.size / snap).fract().abs() < 1e-3, "{tag}: {} is off the pixel grid", style.size);
            }
        }
    }
}

#[test]
fn corners_follow_the_direction() {
    let square = Paint::themed(DirectionTheme::RetroWin95, false, Density::Standard, 2.0);
    assert_eq!(square.round(14.0), 0.0, "a square direction rounds nothing");
    let soft = Paint::themed(DirectionTheme::Lens, false, Density::Standard, 2.0);
    assert_eq!(soft.round(14.0), 14.0, "a soft direction keeps a modal's corner");
    let crisp = Paint::themed(DirectionTheme::HardwareSpecimen, false, Density::Standard, 2.0);
    assert!(crisp.round(14.0) <= crisp.spec.radii.xl + 2.0, "a crisp direction caps it near its own largest");
    for theme in DirectionTheme::ALL {
        let p = Paint::themed(theme, true, Density::Standard, 2.0);
        assert!(p.round(p.spec.radii.lg) <= p.spec.radii.lg, "{}: rounding never grows a corner", theme.id());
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
        crate::WorkspaceState::new(DirectionTheme::RisographZine, false),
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
        let fallback = rt.elements().iter().any(|e| !e.exiting && e.path.ends_with("/atmosphere/material"));
        assert_eq!(fallback, renderer.is_cpu(), "{renderer:?}");
    }
}

#[test]
fn spot_inks_survive_contrast_calibration() {
    use DirectionTheme::*;
    for theme in [RisographZine, IlluminatedManuscript, ArtDeco, MuseumArchive, KineticMenu, EditorialGrandeur] {
        for dark in [false, true] {
            let s = theme.spec(dark);
            let [_, a, b, _] = s.accent.to_oklab();
            let [_, x, y, _] = s.accent_ink.to_oklab();
            let chroma = (a.hypot(b) - x.hypot(y)).abs();
            let hue = (a * y - b * x).atan2(a * x + b * y).to_degrees().abs();
            assert!(chroma <= 0.05 && hue <= 12., "{theme:?} dark={dark}: {chroma}, {hue}");
            assert!(wcag(s.accent_on, s.accent) >= 4.5);
            for bg in [s.bg_card, s.bg_panel, s.bg_sidebar] {
                assert!(wcag(s.accent_ink, bg) >= 4.5);
            }
        }
    }
}

#[test]
fn experimental_copy_and_knockouts_hold_contrast() {
    use DirectionTheme::*;
    use crate::color::srgb;
    for dark in [false, true] {
        for &theme in DirectionTheme::EXPERIMENTAL {
            let p = Paint::themed(theme, dark, Density::Standard, 2.);
            let s = p.spec;
            if s.idiom.badge == BadgeStyle::Solid {
                for role in [s.status.success, s.status.warning, s.status.danger, s.status.info] {
                    assert!(wcag(crate::ornament::ink_on(p, role.signal), role.signal) >= 4.5);
                }
            }
            for bg in [s.bg_window, s.bg_panel, s.bg_sidebar, s.bg_card, s.bg_control] {
                assert!(wcag(s.ink, bg) >= 7., "{theme:?} dark={dark}: body");
                assert!(wcag(s.accent_ink, bg) >= 4.5, "{theme:?} dark={dark}: accent");
            }
            for (ink, bg) in [(s.header_ink, s.header_fill), (s.select_ink, s.select_fill), (s.primary_ink, s.primary_fill)] {
                assert!(wcag(ink, bg) >= 4.5, "{theme:?} dark={dark}: knockout");
            }
        }
        let console = Pico8.spec(dark);
        assert_eq!(console.accent_ink, srgb(if dark { 0x29adff } else { 0x7e2553 }));
        assert_eq!(console.bg_window, srgb(if dark { 0x1d2b53 } else { 0xfff1e8 }));
        assert_eq!(console.header_ink, srgb(if dark { 0xfff1e8 } else { 0x000000 }));
    }
}

#[test]
fn paper_popovers_keep_hit_targets_full_size_and_print_buttons_keep_a_short_throw() {
    use crate::motion::{Arrival, arrival};
    use DirectionTheme::*;
    for dark in [false, true] {
        let sketch = Paint::themed(HandDrawnSketch, dark, Density::Standard, 2.);
        // A nested 26 pt citation link must stay at least 24 pt tall throughout entry.
        assert!(matches!(arrival(sketch), Arrival::Travel { scale: 1.0, .. }));
        let print = Paint::themed(Neobrutalism, dark, Density::Standard, 2.);
        assert_eq!(print.spec.border_width, 2.);
        assert_eq!(crate::motion::hard_sink(print), 1.25);
    }
}
