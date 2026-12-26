use super::*;
fn totals(s: &Deck, owner: Option<&str>) -> [usize; 4] {
    let mut sum = [0; 4];
    for i in s
        .issues()
        .iter()
        .filter(|i| owner.is_none_or(|o| o == i.owner))
    {
        sum[i.lane] += i.points
    }
    sum
}
fn velocity(s: &Deck, p: Paint) -> El {
    let pts = totals(s, None);
    let total = pts.iter().sum::<usize>();
    let left = total - pts[3];
    let mut track = SegmentedTrack::new("velocity").height(9.).label(format!(
        "Cycle progress: {} points done, {} in review, {} in progress, {} backlog",
        pts[3], pts[2], pts[1], pts[0]
    ));
    let mut legend = row().w_full().flex_wrap().gap(8.);
    for n in (0..4).rev() {
        let c = board::colors(p)[n];
        if pts[n] > 0 {
            track = track.segment(LANES[n], pts[n] as f32, c)
        }
        legend = legend.child(
            row()
                .key(format!("legend-{n}"))
                .w(139.)
                .center_y()
                .gap(4.)
                .child(el().size(8., 8.).fill(c))
                .child(meta(p, LANES[n]))
                .child(space())
                .child(
                    text(format!("{} pt", pts[n]))
                        .font(p.tabular(p.meta()))
                        .color(p.text()),
                ),
        )
    }
    // Days one through five are closed snapshots. Only today's observation changes.
    let high = left.max(52).next_multiple_of(10) as f32;
    let chart = LineChart::new("burn", 282., 86.)
        .series(
            Series::new(
                "Open",
                vec![52., 51., 48., 48., 46., left as f32],
                p.accent(),
            )
            .lead(),
        )
        .range(0., high)
        .y_ticks(&[0., high / 2., high])
        .x_labels(&["D1", "D2", "D3", "D4", "D5", "D6"])
        .description(format!(
            "Burn-down: 52 points at kickoff, {left} remaining on day 6"
        ))
        .build(p);
    col()
        .key("velocity-panel")
        .w_full()
        .gap(8.)
        .child(
            row()
                .center_y()
                .w_full()
                .child(text("Cycle velocity").font(p.title()).color(p.text()))
                .child(space())
                .child(meta(p, format!("{} / {total} pt", pts[3]))),
        )
        .child(track.build(p))
        .child(legend)
        .child(
            row()
                .w_full()
                .center_y()
                .child(p.section_label("Burn-down"))
                .child(space())
                .child(meta(p, format!("{left} pt left"))),
        )
        .child(chart)
}
fn labels(s: &Deck, p: Paint) -> El {
    fn targets(node: &mut El, tag: &str) {
        let name = node
            .key_ref()
            .and_then(|k| k.strip_prefix("labels-"))
            .unwrap_or(tag)
            .to_owned();
        // Keep the full token and its removal target even on very long pasted labels.
        if node.text.is_some() && name.chars().count() > 16 {
            *node = std::mem::replace(node, el()).max_w(202.).truncate();
        }
        if node.key_ref() == Some("remove") {
            *node = std::mem::replace(node, el())
                .key(format!("remove-{name}"))
                .size(24., 24.)
                .label(format!("Remove {name}"));
        }
        for child in &mut node.children {
            targets(child, &name);
        }
    }
    let mut field = s
        .tags
        .build(p, "labels", "Issue labels", |s: &mut Deck| &mut s.tags);
    targets(&mut field, "");
    field
}
pub fn panel(s: &Deck, p: Paint) -> El {
    let info = if let Some(i) = s.selected() {
        col()
            .key(format!("issue-{}", i.id))
            .w_full()
            .gap(6.)
            .child(
                row()
                    .w_full()
                    .center_y()
                    .child(text(i.key()).font(p.mono()).color(p.text()))
                    .child(space())
                    .child(meta(p, format!("Owner   {}", i.owner))),
            )
            .child(
                row().key("title-slot").w_full().child(s.title.build(
                    p,
                    "title",
                    "Issue title",
                    |s: &mut Deck| &mut s.title,
                )),
            )
            .child(p.section_label("Status").key("status-caption"))
            .child(
                Segmented::new(
                    "status",
                    &["Backlog", "Active", "Review", "Done"],
                    Some(i.lane),
                )
                .label("Status")
                .width(None)
                .compact(true)
                .on_pick(|s: &mut Deck, n, tx| s.move_to(n, tx))
                .build(p),
            )
            .child(p.section_label("Priority").key("priority-caption"))
            .child(
                Segmented::new("priority", &PRIORITIES, Some(i.priority))
                    .label("Priority")
                    .width(None)
                    .compact(true)
                    .on_pick(|s: &mut Deck, n, tx| s.edit("Set priority", tx, |i| i.priority = n))
                    .build(p),
            )
            .child(
                row()
                    .w_full()
                    .center_y()
                    .child(p.section_label("Story points"))
                    .child(space())
                    .child(
                        row().justify_end().child(s.points.build(
                            p,
                            "points",
                            "Story points",
                            |s: &mut Deck| &mut s.points,
                        )),
                    ),
            )
            .child(p.section_label("Labels").key("label-caption"))
            .child(labels(s, p))
            .child(
                text(i.notes)
                    .font(p.description())
                    .color(p.text())
                    .w_full()
                    .wrap(),
            )
    } else {
        col()
            .key("no-selection")
            .gap(8.)
            .child(
                text(format!("{} is empty", LANES[s.cycle.lane]))
                    .font(p.title())
                    .color(p.text()),
            )
            .child(action("clear", "Clear filters").key("reset-empty").build(p))
    };
    col()
        .w(320.)
        .h_full()
        .fill(p.spec.bg_panel)
        .border_sides([0., 0., 0., p.hair], p.spec.border)
        .scroll(ScrollSpec::default())
        .child(
            col()
                .px(16.)
                .py(10.)
                .gap(10.)
                .w_full()
                .child(info)
                .child(p.divider().key("velocity-rule"))
                .child(velocity(s, p)),
        )
}
fn summary(s: &Deck, p: Paint) -> El {
    let line = |name: &str, values: Option<[usize; 4]>, strong: bool| {
        let mut r = row()
            .key(format!("row-{name}"))
            .h(34.)
            .w_full()
            .center_y()
            .child(
                text(name)
                    .font(if strong { p.strong() } else { p.row_title() })
                    .color(p.text()),
            )
            .child(space());
        for (n, label) in LANES.into_iter().chain(["Total"]).enumerate() {
            let value = values.map_or_else(
                || label.to_owned(),
                |a| {
                    if n == 4 {
                        a.iter().sum::<usize>()
                    } else {
                        a[n]
                    }
                    .to_string()
                },
            );
            r = r.child(
                row()
                    .key(format!("{name}-{n}"))
                    .w(if n == 4 { 80. } else { 116. })
                    .justify_end()
                    .child(
                        text(value)
                            .font(p.tabular(if strong || n == 4 {
                                p.strong()
                            } else {
                                p.row_title()
                            }))
                            .color(p.text())
                            .nowrap(),
                    ),
            )
        }
        r
    };
    let mut t = col()
        .size(660., 206.)
        .child(line("Owner", None, true))
        .child(p.divider().key("columns-rule").h(1.));
    for name in OWNERS {
        t = t.child(line(name, Some(totals(s, Some(name))), false))
    }
    t.child(p.divider().key("total-rule").h(1.))
        .child(line("Total", Some(totals(s, None)), true))
}
fn guard(s: &Deck, p: Paint) -> El {
    let mut hold = HoldButton::new("confirm", "Hold to archive", s.hold, |s: &mut Deck| {
        &mut s.hold
    })
    .hold_duration(0.55)
    .on_confirm(|s, tx| {
        if s.overlay == Overlay::Archive {
            let before = s.cycle.clone();
            s.cycle.issues.retain(|i| i.lane != 3);
            s.record(before, "Archive done", tx);
            s.dismiss(tx)
        }
    })
    .build(p)
    .min_w(156.);
    if hold.vis.fill.a < 1. {
        let tint = color::mix_srgb(p.spec.bg_panel, p.danger(), 0.1);
        hold = hold.fill(tint).border(1.5, p.danger());
        let ink = (0..=10)
            .map(|n| color::mix_srgb(p.danger(), p.text(), n as f32 / 10.))
            .find(|c| color::wcag(*c, tint) >= 7.)
            .unwrap_or(p.text());
        for c in &mut hold.children {
            if c.text.is_some() {
                *c = std::mem::replace(c, el()).key("hold-caption").color(ink)
            }
        }
    }
    let n = s.issues().iter().filter(|i| i.lane == 3).count();
    ModalPanel::alert("guard", "Archive done issues?", ModalWidth::Medium)
        .description(format!(
            "Remove {n} completed issues ({} pt) from Cycle 14. You can undo this.",
            totals(s, None)[3]
        ))
        .button(cancel(p))
        .button(hold)
        .build(p)
}
fn cancel(p: Paint) -> El {
    Button::new("Cancel")
        .key("cancel")
        .on_press_tx(Deck::dismiss)
        .build(p)
}
fn creator(s: &Deck, p: Paint) -> El {
    let input = rune::text_input(&s.draft, p.strong())
        .key("draft")
        .h(28.)
        .label("Issue title")
        .single_line()
        .color(p.text())
        .grow(1.)
        .min_w(0.)
        .on_edit(|s: &mut Deck| &mut s.draft)
        .on_input_key(|s: &mut Deck, e, tx| {
            if e.key == Key::Enter {
                s.add(false, tx);
                true
            } else {
                false
            }
        });
    ModalPanel::new("new", "New issue", ModalWidth::Medium)
        .description(format!(
            "RUN-{}   ·   {}   ·   Medium   ·   1 pt",
            s.next, LANES[s.cycle.lane]
        ))
        .body(
            row()
                .w_full()
                .center_y()
                .h(38.)
                .px(10.)
                .fill(p.spec.bg_well.unwrap_or(p.spec.bg_window))
                .border(1., p.spec.border_strong)
                .child(input),
        )
        .button(cancel(p))
        .button(
            Button::new("Create issue")
                .key("submit")
                .tone(ButtonTone::Primary)
                .disabled(s.draft.text.trim().is_empty())
                .on_press_tx(|s: &mut Deck, tx| s.add(false, tx))
                .build(p),
        )
        .build(p)
}
pub fn overlays(s: &Deck, p: Paint, layers: &mut Vec<El>) {
    match s.overlay {
        Overlay::Summary => QuickLook::new(
            "cycle",
            summary(s, p),
            "Cycle 14 · Vulkan 120Hz",
            |s: &mut Deck| s.overlay = Overlay::None,
        )
        .meta(format!(
            "{} issues · Story points by owner and status",
            s.issues().len()
        ))
        .focus_return(s.selected().map_or_else(|| "summary".into(), Issue::key))
        .mount(p, layers),
        Overlay::Archive | Overlay::New => ModalSheet::new(
            "modal",
            if s.overlay == Overlay::Archive {
                guard(s, p)
            } else {
                creator(s, p)
            },
        )
        .bounds(ScrimBounds::Window)
        .on_close_tx(Deck::dismiss)
        .mount(p, layers),
        Overlay::None if s.menu.is_open() => {
            let items = MENU.map(|(id, name)| {
                ContextEntry::item(
                    ContextItem::new(name)
                        .key(id)
                        .aria_disabled(match id {
                            "next" | "done" => s.cycle.lane == 3,
                            "prev" => s.cycle.lane == 0,
                            "urgent" => s.selected().is_some_and(|i| i.priority == 0),
                            _ => false,
                        })
                        .on_select_tx(move |s: &mut Deck, tx| s.run(id, tx)),
                )
            });
            s.menu.mount(
                p,
                "actions",
                items.into(),
                |s: &mut Deck| &mut s.menu,
                layers,
            )
        }
        _ => {}
    }
}
#[test]
fn guard_contrast() {
    fn find<'a>(e: &'a El, key: &str) -> Option<&'a El> {
        if e.key_ref() == Some(key) {
            Some(e)
        } else {
            e.children.iter().find_map(|c| find(c, key))
        }
    }
    let s = Deck::default();
    for &theme in DirectionTheme::VANGUARD {
        for dark in [true, false] {
            let p = Paint::themed(theme, dark, Density::Standard, 2.);
            let g = guard(&s, p);
            let bg = find(&g, "confirm")
                .unwrap_or_else(|| panic!("hold"))
                .vis
                .fill;
            let fg = find(&g, "hold-caption")
                .and_then(|e| e.text.as_ref())
                .unwrap_or_else(|| panic!("caption"))
                .color;
            let ratio = color::wcag(fg, bg);
            assert!(ratio >= 5., "{theme:?} {dark}: {ratio}")
        }
    }
}
