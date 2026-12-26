use super::*;
use rune::{Phase, Shape, canvas, icon};
use rune_ui::{
    ProgressRing, SegmentedTrack, TreeView,
    controls_extra::ParamRow,
    lens,
    popover::{ContextEntry, ContextItem},
    tree::TreeItem,
};

fn selected_action_ink(p: Paint) -> rune::Color {
    // NERV's tree uses an inverted cursor instead of the list's outline.
    match (p.theme, p.dark()) {
        (DirectionTheme::EvangelionNerv, false) | (DirectionTheme::RetroWin95, _) => {
            rune::Color::WHITE
        }
        (DirectionTheme::EvangelionNerv, true) => p.accent_on(),
        _ => rune_ui::ornament::selected_inks(p).0,
    }
}

#[test]
fn nerv_tree_actions_match_the_inverted_cursor() {
    let theme = DirectionTheme::EvangelionNerv;
    for (dark, expected) in [(false, rune::Color::WHITE), (true, rune::Color::BLACK)] {
        let p = Paint::themed(theme, dark, theme.recommended_density(), 2.);
        assert_eq!(selected_action_ink(p), expected);
    }
}

fn tree(s: &Atelier, p: Paint) -> El {
    let hovered = s.hovered_node.clone();
    let nodes = s.nodes.clone();
    TreeView::from_model(lens!(Atelier=>tree), String::as_str)
        .row(move |_, r| {
            let Some(n) = nodes.iter().find(|n| n.id == r.id) else {
                return TreeItem::new(r.id).icon(&rune_ui::icons::FOLDER);
            };
            let toggle = |lock: bool| {
                let id = n.id.clone();
                let (key, verb, glyph) = if lock {
                    if n.locked {
                        ("lock", "Unlock", &icons::LOCK)
                    } else {
                        ("lock", "Lock", &icons::UNLOCK)
                    }
                } else if n.visible {
                    ("vis", "Hide", &icons::EYE)
                } else {
                    ("vis", "Show", &icons::EYE_OFF)
                };
                let exceptional = if lock { n.locked } else { !n.visible };
                let color = if r.selected {
                    selected_action_ink(p)
                } else if exceptional {
                    viewport::accent(p)
                } else if hovered.as_deref() == Some(r.id) {
                    p.text()
                } else {
                    p.muted().alpha(0.38)
                };
                el().key(format!("{key}-{id}"))
                    .size(24., 24.)
                    .center()
                    .role("button")
                    .label(format!("{verb} {}", n.name))
                    .focusable(true)
                    .on_press(move |s: &mut Atelier| {
                        s.edit(
                            if lock { "lock" } else { "hide" },
                            std::slice::from_ref(&id),
                        )
                    })
                    .child(icon(glyph, 15.).color(color).a11y_hidden())
            };
            let item = TreeItem::new(&n.name)
                .icon(
                    [
                        &icons::SOLID,
                        &icons::SKETCH,
                        &icons::DATUM,
                        &icons::MODIFIER,
                    ][n.group],
                )
                .trailing(row().gap(2.).child(toggle(false)).child(toggle(true)));
            // Let TreeView choose selected ink against the actual composited row fill.
            if r.selected {
                item
            } else {
                item.icon_color(p.text())
                    .label_color(if n.visible { p.text() } else { p.muted() })
            }
        })
        .configure(|t| {
            t.on_menu(|s, id, pt, _| {
                if !GROUPS.contains(&id) {
                    s.outliner_menu(id, pt)
                }
            })
        })
        .build(p, s)
        .on_pointer_move_local(|s: &mut Atelier, _, tx| {
            s.hovered_node = s
                .nodes
                .iter()
                .find(|n| tx.is_hovered(&n.id))
                .map(|n| n.id.clone());
        })
        .on_hover_change(|s: &mut Atelier, inside, _| {
            if !inside {
                s.hovered_node = None;
            }
        })
}
fn context(s: &Atelier, p: Paint, layers: &mut Vec<El>) {
    if !s.menu.is_open() {
        return;
    }
    let entries = [
        ("isolate", "Isolate Body", ""),
        ("hide", "Toggle Visibility", "H"),
        ("lock", "Toggle Lock", "L"),
        ("", "", ""),
        ("duplicate", "Duplicate", "D"),
        ("focus", "Focus in Viewport", "."),
        ("", "", ""),
        ("delete", "Delete", "X"),
    ]
    .map(|(id, title, k)| {
        if id.is_empty() {
            ContextEntry::Separator
        } else {
            let item = ContextItem::new(title)
                .key(id)
                .danger(id == "delete")
                .on_select_tx(move |s: &mut Atelier, _| s.action(id));
            ContextEntry::item(if k.is_empty() {
                item
            } else {
                item.shortcut_keybind(rune_kit::Keybind::new(&[k]))
            })
        }
    });
    s.menu.mount(
        p,
        "outliner-menu",
        entries.into(),
        |s: &mut Atelier| &mut s.menu,
        layers,
    );
}
pub fn sidebar(s: &Atelier, p: Paint, h: f32, cx: &Cx<Atelier>, layers: &mut Vec<El>) -> El {
    context(s, p, layers);
    let w = s.ws.sidebar.width;
    let head = col()
        .padding(14.)
        .gap(10.)
        .child(
            row()
                .center_y()
                .gap(8.)
                .child(
                    icon(&icons::SOLID, 26.)
                        .color(viewport::accent(p))
                        .a11y_hidden(),
                )
                .child(
                    text("ATELIER")
                        .font(rune::TextStyle {
                            size: 17.,
                            tracking: 1.5,
                            ..p.strong()
                        })
                        .color(p.text()),
                ),
        )
        .child(
            text("BRKT-04   /   REV C")
                .font(p.tabular(p.meta()))
                .color(p.muted()),
        )
        .child(
            Button::new("Find")
                .key("search")
                .icon(&rune_ui::icons::SEARCH)
                .shortcut_caps(&["Ctrl", "K"])
                .on_press(|s: &mut Atelier| s.ws.palette.open())
                .build(p)
                .w_full(),
        );
    let n = s.effective();
    let faces = s
        .nodes
        .iter()
        .filter(|o| o.visible && o.group == 0)
        .map(|o| if o.kind == "boss-collar" { 66 } else { 6 })
        .sum::<usize>();
    let arcs = if n.fillet > 0. && s.visible(BASE) {
        32
    } else {
        0
    };
    let constraints = s
        .nodes
        .iter()
        .filter(|o| o.visible)
        .map(|o| match o.group {
            1 => 5,
            2 => 2,
            _ => 0,
        })
        .sum::<usize>();
    let count = n.instances as usize;
    // Keep the constraint key distinct when the theme uses its accent for info.
    let arc_ink = if p.theme == DirectionTheme::SwissTypographic {
        p.accent()
    } else {
        viewport::accent(p)
    };
    let info = p.spec.status.info.signal;
    let constraint_ink = if info == arc_ink || info == p.text() {
        rune_ui::color::srgb(if p.dark() { 0x81b4de } else { 0x426999 })
    } else {
        info
    };
    let mut track = SegmentedTrack::new("geom-budget").height(6.);
    let mut legend = row().center_y().gap(9.);
    for (label, value, unit, color) in [
        ("Faces", faces, "F", p.text()),
        ("Fillet arcs", arcs, "R", arc_ink),
        ("Constraints", constraints, "C", constraint_ink),
        ("Array instances", count, "×", p.spec.status.success.signal),
    ] {
        track = track.segment(label, value as f32, color);
        legend = legend.child(
            row()
                .center_y()
                .gap(4.)
                .child(el().size(5., 5.).radius(2.5).fill(color).a11y_hidden())
                .child(
                    text(format!("{value}{unit}"))
                        .font(p.tabular(p.meta()))
                        .color(p.muted()),
                ),
        );
    }
    let budget = col()
        .gap(9.)
        .px(14.)
        .py(12.)
        .child(p.section_label("Geometry budget"))
        .child(track.build(p))
        .child(legend);
    // Snap the scrollport, not the rows: never leave half a label above the rule.
    let mut outliner = p;
    if outliner.density == rune_ui::Density::Roomy && h < 880. {
        outliner.density = rune_ui::Density::Standard;
    }
    let stride = match outliner.density {
        rune_ui::Density::Compact => 25.,
        rune_ui::Density::Standard => 31.,
        rune_ui::Density::Roomy => 39.,
    };
    let frame = if p.spec.bg_well.is_some() {
        2. * rune_ui::surface::WELL_INSET + 4.
    } else {
        0.
    };
    let trim = cx
        .layout_with("outliner-slot", move |r| (r[3] - frame).max(0.) % stride)
        .unwrap_or_default();
    let (glyph, label) = if p.dark() {
        (&rune_ui::icons::SUN, "Light mode")
    } else {
        (&rune_ui::icons::MOON, "Dark mode")
    };
    let foot = row()
        .px(6.)
        .py(8.)
        .center_y()
        .child(
            Button::new(if w < 218. {
                "Theme"
            } else {
                s.ws.theme.label()
            })
            .icon(&rune_ui::icons::PALETTE)
            .key("direction")
            .label("Change theme")
            .size(ButtonSize::Small)
            .tone(ButtonTone::GhostMuted)
            .on_press_tx(|s: &mut Atelier, tx| {
                s.ws.palette.open();
                s.ws.run_builtin("direction", tx);
            })
            .build(p),
        )
        .child(el().grow(1.))
        .child(
            Button::icon_only("mode", glyph, label)
                .tone(ButtonTone::GhostMuted)
                .on_press_tx(|s: &mut Atelier, tx| s.ws.toggle_dark(tx))
                .build(p),
        );
    col()
        .key("sidebar")
        .size(w, h)
        .fill(p.spec.bg_sidebar)
        .border_sides([0., p.hair, 0., 0.], p.spec.border)
        .child(head)
        .child(p.divider().key("header-rule"))
        .child(
            col()
                .px(8.)
                .pt(12.)
                .pb(8.)
                .gap(8.)
                .grow(1.)
                .min_h(0.)
                .child(p.section_label("Assembly"))
                .child(
                    col()
                        .key("outliner-slot")
                        .grow(1.)
                        .min_h(0.)
                        .pb(trim)
                        .child(tree(s, outliner)),
                ),
        )
        .child(p.divider().key("budget-rule"))
        .child(budget)
        .child(p.divider().key("footer-rule"))
        .child(foot)
        .child(
            el().key("sidebar-grip")
                .absolute(w - 5., 0.)
                .size(5., h)
                .on_drag(|s: &mut Atelier, d, _| match d.phase {
                    Phase::Down => s.resize = s.ws.sidebar.width,
                    _ => {
                        s.ws.sidebar.width = if d.cancelled() {
                            s.resize
                        } else {
                            (s.resize + d.dx).clamp(200., 300.)
                        }
                    }
                }),
        )
}
pub fn parameter<const I: usize>(s: &Atelier, p: Paint, key: &str) -> El {
    let label = ["Fillet radius", "Bevel angle", "Extrude depth", "Instances"][I];
    let mut field = ParamRow::new(key, label, &s.controls[I], |s: &mut Atelier| {
        &mut s.controls[I]
    })
    .on_commit(move |s, op, _| {
        let mut old = s.params();
        *match I {
            0 => &mut old.fillet,
            1 => &mut old.bevel,
            2 => &mut old.extrude,
            _ => &mut old.instances,
        } = op.before;
        if I == 3 {
            s.controls[I].set(op.after.round())
        }
        s.record(old, label);
    })
    .build(p);
    // ParamRow exposes its native slider as a direct keyed child. Keep the
    // hit box taller than 24pt through the command card's scale transition.
    if key.starts_with("cmd-") {
        let slider_key = format!("{key}-slider");
        if let Some(slider) = field
            .children
            .iter_mut()
            .find(|c| c.key_ref() == Some(&slider_key))
        {
            *slider = std::mem::replace(slider, el()).min_h(28.);
        }
    }
    if s.locked(BASE) || s.locked(["fillet", "fillet", "extrude", "polar-array"][I]) {
        field.opacity(0.5).inert()
    } else {
        field
    }
}
const CHIPS: [&str; 4] = ["SK-01", "EXT", "FIL", "ARR"];
const WIRE: f32 = 12.;
fn chip_padding(p: Paint) -> f32 {
    // Written buttons already carry a space on either side of the label.
    if p.theme == DirectionTheme::RawText {
        1.
    } else {
        ButtonSize::Small.padding_x()
    }
}
fn chip_widths(p: Paint) -> [f32; 4] {
    CHIPS.map(|label| {
        let copy = if p.theme == DirectionTheme::RawText {
            format!("[ {label} ]")
        } else {
            label.into()
        };
        (fonts::measure_cached(p.strong(), &copy).ceil() + 2. * chip_padding(p)).max(52.)
    })
}
pub fn panel_width(p: Paint) -> f32 {
    chip_widths(p).iter().sum::<f32>() + 3. * WIRE + 28.
}
fn dag(s: &Atelier, p: Paint) -> El {
    let selected = match s.tool {
        Tool::Fillet => 2,
        Tool::Array => 3,
        Tool::Sketch => 0,
        _ => DAG
            .iter()
            .position(|id| s.tree.is_selected(id))
            .unwrap_or(1),
    };
    let mut wires = Shape::new();
    let widths = chip_widths(p);
    let width = panel_width(p) - 28.;
    let mut nodes = row()
        .key("feature-dag")
        .size(width, 58.)
        .center_y()
        .gap(WIRE);
    let mut x = 0.;
    for (i, chip) in widths.iter().take(3).enumerate() {
        x += chip;
        let ink = if i < selected {
            viewport::accent(p)
        } else {
            p.muted()
        };
        wires = wires
            .stroke([[x + 2., 29.], [x + 10., 29.]], 1., ink)
            .stroke([[x + 6., 26.], [x + 10., 29.], [x + 6., 32.]], 1., ink);
        x += WIRE;
    }
    nodes = nodes.child(
        canvas(wires.view_box(width, 58.))
            .a11y_hidden()
            .absolute(0., 0.)
            .size(width, 58.)
            .inert(),
    );
    for (i, id) in DAG.iter().copied().enumerate() {
        nodes = nodes.child(
            Button::new(CHIPS[i])
                .key(format!("dag-{id}"))
                .label(format!("Select {id}"))
                .help("Shift-click to bypass")
                .size(ButtonSize::Small)
                .active(i == selected)
                .on_press_tx(move |s: &mut Atelier, tx| {
                    if tx.mods().shift {
                        s.edit("hide", &[id.into()])
                    } else {
                        s.select(id)
                    }
                })
                .build(p)
                .px(chip_padding(p))
                .w(widths[i])
                .opacity(if s.visible(id) { 1. } else { 0.5 }),
        );
    }
    nodes
}
pub fn panel(s: &Atelier, p: Paint) -> El {
    let history = s.active_history();
    let button = |redo: bool| {
        let (key, label, glyph, help) = if redo {
            ("redo", "Redo", &icons::REDO, history.redo_label())
        } else {
            ("undo", "Undo", &icons::UNDO, history.undo_label())
        };
        Button::icon_only(key, glyph, label)
            .tone(ButtonTone::Ghost)
            .help(help.unwrap_or(label))
            .disabled(help.is_none())
            .on_press(move |s: &mut Atelier| s.undo(redo))
            .build(p)
    };
    let solved = if !s.locked("sketch-profile") && s.params().extrude != 22. {
        12
    } else {
        14
    };
    let signal = if solved == 14 {
        p.spec.status.success.signal
    } else {
        p.spec.status.warning.signal
    };
    let panel = col()
        .key("inspector")
        .w(panel_width(p))
        .padding(14.)
        .child(p.section_label("Feature graph"))
        .child(dag(s, p))
        .child(p.divider().key("feature-rule"))
        .child(
            col()
                .py(14.)
                .gap(12.)
                .child(parameter::<0>(s, p, "param-fillet"))
                .child(parameter::<1>(s, p, "param-bevel"))
                .child(parameter::<2>(s, p, "param-extrude"))
                .child(parameter::<3>(s, p, "param-instances")),
        )
        .child(p.divider().key("solver-rule"))
        .child(
            row()
                .h(44.)
                .gap(6.)
                .center_y()
                .child(
                    el().size(30., 30.)
                        .center()
                        .child(
                            ProgressRing::new("dof-ring", solved as f32 / 14.)
                                .size(30.)
                                .accent(signal)
                                .label("Constraints solved")
                                .build(p),
                        )
                        .children((solved == 14).then(|| {
                            icon(&rune_ui::icons::CHECK, 16.)
                                .absolute(7., 7.)
                                .color(signal)
                                .a11y_hidden()
                        })),
                )
                .child(
                    text(format!(
                        "{solved} / 14 {}",
                        if solved == 14 {
                            "solved"
                        } else {
                            "under-constrained"
                        }
                    ))
                    .font(p.meta())
                    .color(p.text()),
                )
                .child(el().grow(1.))
                .child(button(false))
                .child(button(true)),
        );
    hud::bay(panel, p)
}
