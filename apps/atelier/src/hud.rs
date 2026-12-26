use super::*;
use rune_ui::{Badge, Segmented, SurfaceLevel, Tone, Tooltip, motion, popover::Placement, surface};
pub fn bay(e: El, p: Paint) -> El {
    surface::apply_fill(
        e,
        p,
        SurfaceLevel::Overlay,
        p.round(p.m.radii.md),
        p.spec.bg_overlay,
    )
}
pub fn overlays(s: &Atelier, p: Paint, [w, h]: [f32; 2], layers: &mut Vec<El>) -> Vec<El> {
    let mut rail = col().key("tools").padding(4.).gap(3.);
    for (t, id, name, k, glyph) in TOOLS {
        let key = format!("tool-{id}");
        let active = t == s.tool;
        let inset = if active && p.theme == DirectionTheme::RetroClassicMac {
            1.5
        } else {
            0.
        };
        let button = Button::icon_only(&key, glyph, name)
            .tone(if active {
                ButtonTone::Primary
            } else {
                ButtonTone::Ghost
            })
            .active(active)
            .on_press(move |s: &mut Atelier| s.activate(t))
            .build(p)
            .size(38., 38.)
            .pr(3.)
            .pb(3.)
            .child(
                text(k)
                    .font(rune::TextStyle {
                        size: 8.5,
                        line_height: 10.,
                        ..p.mono()
                    })
                    .color(match (active, p.theme) {
                        (false, _) => p.muted(),
                        (true, DirectionTheme::RawText | DirectionTheme::TufteDataInk) => {
                            p.accent()
                        }
                        (true, DirectionTheme::RetroWin95) => p.text(),
                        _ => ButtonTone::Primary.material(p).ink,
                    })
                    .pin(None, None, Some(4. + inset), Some(3. + inset))
                    .inert()
                    .a11y_hidden(),
            );
        rail = rail.child(
            Tooltip {
                key: &key,
                label: &format!("{name}   {k}"),
                group: &s.tips,
                now: s.ws.now,
            }
            .placed(
                p,
                button,
                |s: &mut Atelier| &mut s.tips,
                layers,
                Placement::Right,
            ),
        );
    }
    let view_height = p.m.row_h_compact;
    let views = Segmented::new(
        "projection",
        &["ISO", "TOP", "FRONT", "RIGHT"],
        Some(s.camera.proj as usize),
    )
    .label("Projection")
    .width(Some(252.));
    let views = if views.labels_fit(p) {
        views
    } else {
        views.fit()
    }
    .on_pick(|s: &mut Atelier, i, _| s.camera.proj = VIEWS[i])
    .build(p);
    let sheet = Button::new("Blueprint")
        .key("open-blueprint")
        .icon(&icons::BLUEPRINT)
        .shortcut_caps(&["Space"])
        .on_press(Atelier::sheet)
        .build(p);
    let snap = Button::new(if s.snap { "SNAP 5 mm" } else { "FREE" })
        .key("snap-toggle")
        .size(ButtonSize::Small)
        .active(s.snap)
        .on_press(|s: &mut Atelier| s.snap = !s.snap)
        .build(p);
    let coords = row()
        .center_y()
        .h(34.)
        .gap(8.)
        .px(6.)
        .child(snap)
        .child(
            text("X +000.00  Y +000.00  Z +000.00 mm")
                .key("coords")
                .live_text(&s.coords)
                .font(rune::TextStyle {
                    size: 11.,
                    ..p.mono()
                })
                .color(p.text())
                .w(240.)
                .inert(),
        )
        .child(
            text(format!("{:.0}%", s.camera.zoom / 4.2 * 100.))
                .font(p.meta())
                .color(p.muted()),
        );
    let mut out = vec![
        bay(rail, p).absolute(14., h / 2. - 120.),
        bay(row().padding(4.).child(views), p).absolute(14., 14.),
        bay(row().padding(4.).child(sheet.w(166.).h(view_height)), p).absolute(w - 188., 14.),
        if p.theme == DirectionTheme::RetroWin95 {
            surface::bevel(coords.fill(p.spec.bg_panel), p, false)
        } else {
            bay(coords, p)
        }
        .absolute(14., h - 48.),
    ];
    let right = w - 14. - inspector::panel_width(p);
    if s.inspector_open {
        out.push(inspector::panel(s, p).absolute(right, 80.));
    }
    if s.tool.command() {
        out.push(
            card(s, p)
                .absolute(right, h - 217.)
                .transition(motion::modal_panel(p)),
        );
    } else if let Some(first) = s.selected().next() {
        let count = s.selected().count();
        let name = if count == 1 {
            s.nodes
                .iter()
                .find(|n| n.id == first)
                .map(|n| n.name.clone())
                .unwrap_or_default()
        } else {
            format!("{count} bodies")
        };
        let mut pill = row()
            .key("context-pill")
            .center_y()
            .gap(4.)
            .h(38.)
            .px(6.)
            .child(
                text(name)
                    .font(p.strong())
                    .color(p.text())
                    .w(98.)
                    .truncate(),
            );
        for (t, id, label, k, glyph) in TOOLS[2..5].iter().copied() {
            pill = pill.child(
                Button::icon_only(format!("pill-{id}"), glyph, label)
                    .help(format!("{label}   {k}"))
                    .size(ButtonSize::Small)
                    .tone(ButtonTone::Ghost)
                    .on_press(move |s: &mut Atelier| s.activate(t))
                    .build(p)
                    .w(34.),
            );
        }
        pill = pill
            .child(
                Button::icon_only("pill-sheet", &icons::BLUEPRINT, "Sheet")
                    .tone(ButtonTone::Ghost)
                    .on_press(Atelier::sheet)
                    .build(p)
                    .w(34.),
            )
            .child(
                Button::icon_only("pill-hide", &icons::EYE_OFF, "Hide")
                    .tone(ButtonTone::Ghost)
                    .on_press(|s: &mut Atelier| s.action("hide"))
                    .build(p)
                    .w(34.),
            );
        out.push(
            bay(pill, p)
                .absolute(w - 318., h - 52.)
                .transition(motion::modal_panel(p)),
        );
    }
    out
}

fn card(s: &Atelier, mut p: Paint) -> El {
    p.m.row_h_compact = p.m.row_h_compact.max(32.);
    let fillet = s.tool == Tool::Fillet;
    let title = row()
        .center_y()
        .child(
            text(if fillet {
                "Fillet Edges"
            } else {
                "Chamfer Edges"
            })
            .font(p.strong())
            .color(p.text()),
        )
        .child(el().grow(1.))
        .child(
            Badge::new("4 edges")
                .tone(if p.theme == DirectionTheme::SwissTypographic {
                    Tone::Neutral
                } else {
                    Tone::Accent
                })
                .build(p),
        );
    let cont = Segmented::new(
        "fillet-continuity",
        &["G1 Arc", "G2 Curvature"],
        Some(s.g2 as usize),
    )
    .label("Edge continuity")
    .width(Some(244.))
    .disabled(s.locked(BASE) || s.locked("fillet"))
    .on_pick(|s: &mut Atelier, i, _| {
        let before = s.params();
        s.g2 = i == 1;
        s.record(before, "Continuity");
    })
    .build(p);
    let actions = row()
        .gap(6.)
        .child(
            Button::new("Cancel")
                .key("cancel")
                .shortcut_caps(&["Esc"])
                .size(ButtonSize::Small)
                .tone(ButtonTone::Ghost)
                .on_press(|s: &mut Atelier| s.finish(false))
                .build(p)
                .min_h(28.)
                .grow(1.),
        )
        .child(
            Button::new("Apply")
                .key("apply")
                .shortcut_caps(&["Enter"])
                .size(ButtonSize::Small)
                .tone(ButtonTone::Primary)
                .on_press(|s: &mut Atelier| s.finish(true))
                .build(p)
                .min_h(28.)
                .grow(1.),
        );
    bay(
        col()
            .key("command-card")
            .w(inspector::panel_width(p))
            .px(14.)
            .py(12.)
            .gap(8.)
            .child(title)
            .child(cont)
            .child(if fillet {
                inspector::parameter::<0>(s, p, "cmd-radius")
            } else {
                inspector::parameter::<1>(s, p, "cmd-bevel")
            })
            .child(actions),
        p,
    )
}
