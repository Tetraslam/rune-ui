use super::*;
use rune::{Phase, Shape, canvas, icon};
use rune_ui::{
    ProgressRing, SegmentedTrack, TreeView,
    controls_extra::ParamRow,
    lens,
    popover::{ContextEntry, ContextItem},
    tree::TreeItem,
};

fn tree(s: &Atelier, p: Paint) -> El {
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
                let color = if r.selected {
                    rune_ui::ornament::selected_inks(p).0
                } else if lock && n.locked {
                    viewport::accent(p)
                } else if !lock && n.visible {
                    p.text()
                } else {
                    p.muted()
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
                    s.select(id);
                    s.menu.open_for(id, pt)
                }
            })
        })
        .build(p, s)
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
            ContextEntry::item(
                ContextItem::new(title)
                    .key(id)
                    .shortcut(k)
                    .on_select_tx(move |s: &mut Atelier, _| s.action(id)),
            )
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
pub fn sidebar(s: &Atelier, p: Paint, h: f32, layers: &mut Vec<El>) -> El {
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
    let budget = col()
        .gap(9.)
        .px(14.)
        .py(12.)
        .child(p.section_label("Geometry budget"))
        .child(
            SegmentedTrack::new("geom-budget")
                .height(6.)
                .segment("Faces", faces as f32, p.text())
                .segment("Fillet arcs", arcs as f32, viewport::accent(p))
                .segment("Constraints", constraints as f32, p.spec.status.info.signal)
                .segment(
                    "Array instances",
                    (count * 4) as f32,
                    p.spec.status.success.signal,
                )
                .build(p),
        )
        .child(
            text(format!(
                "{faces}F  ·  {arcs}R  ·  {constraints}C  ·  {count}×"
            ))
            .font(p.tabular(p.meta()))
            .color(p.muted()),
        );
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
                .gap(8.)
                .grow(1.)
                .min_h(0.)
                .child(p.section_label("Assembly"))
                .child(col().grow(1.).min_h(0.).child(tree(s, p))),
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
    let field = ParamRow::new(key, label, &s.controls[I], |s: &mut Atelier| {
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
    if s.locked(BASE) || s.locked(["fillet", "fillet", "extrude", "polar-array"][I]) {
        field.opacity(0.5).inert()
    } else {
        field
    }
}
fn dag(s: &Atelier, p: Paint) -> El {
    let selected = DAG
        .iter()
        .position(|id| s.tree.is_selected(id))
        .unwrap_or(1);
    let mut wires = Shape::new();
    let mut nodes = row().key("feature-dag").size(244., 58.).center_y().gap(12.);
    for i in 0..3 {
        let x = 51. + 64. * i as f32;
        let ink = if i < selected {
            viewport::accent(p)
        } else {
            p.spec.border_strong
        };
        wires = wires.stroke([[x, 29.], [x + 12., 29.]], 1., ink).stroke(
            [[x + 6., 26.], [x + 10., 29.], [x + 6., 32.]],
            1.,
            ink,
        );
    }
    nodes = nodes.child(
        canvas(wires.view_box(244., 58.))
            .a11y_hidden()
            .absolute(0., 0.)
            .size(244., 58.)
            .inert(),
    );
    for (i, id) in DAG.iter().copied().enumerate() {
        nodes = nodes.child(
            Button::new(["SK-01", "EXT", "FIL", "ARR"][i])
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
                .w(52.)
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
    let panel = col()
        .key("inspector")
        .w(272.)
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
                    ProgressRing::new("dof-ring", solved as f32 / 14.)
                        .size(30.)
                        .accent(viewport::accent(p))
                        .label("Constraints solved")
                        .build(p),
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
