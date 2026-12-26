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
        "Cycle progress: {} points done, {} in review, {} doing, {} backlog",
        pts[3], pts[2], pts[1], pts[0]
    ));
    let mut legend = row().w_full().flex_wrap().gap(6.);
    for n in (0..4).rev() {
        let c = board::colors(p)[n];
        if pts[n] > 0 {
            track = track.segment(LANES[n], pts[n] as f32, c)
        }
        legend = legend.child(
            row()
                .key(format!("legend-{n}"))
                .w(124.)
                .mr(if n % 2 == 1 { 22. } else { 0. })
                .center_y()
                .gap(6.)
                .child(el().size(8., 8.).fill(c))
                .child(meta(p, LANES[n]))
                .child(
                    text(format!("{} pt", pts[n]))
                        .font(p.tabular(p.meta()))
                        .color(p.text()),
                ),
        )
    }
    // Days one through five are closed snapshots. Only today's observation changes.
    let high = left.max(52).next_multiple_of(10) as f32;
    let chart = burn_down(p, left, high);
    col()
        .key("velocity-panel")
        .w_full()
        .gap(6.)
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
                .child(caption(p, "Burn-down"))
                .child(space())
                .child(meta(p, format!("{left} pt left"))),
        )
        .child(chart)
}
// LineChart reserves an end-label rail and formats numeric ticks without units.
// Keep the full time axis here and align the reference and measurements to it.
fn burn_down(p: Paint, left: usize, high: f32) -> El {
    const X: f32 = 46.;
    const W: f32 = 228.;
    const H: f32 = 64.;
    let font = p.tabular(p.meta());
    let y = |v: f32| 9. + H * (1. - v / high);
    let mut chart = el()
        .key("burn")
        .role("img")
        .label(format!(
            "Burn-down: 52 points at kickoff, {left} remaining on day 6, ideal 0"
        ))
        .size(286., 98.);
    let mut plot = rune::Shape::new();
    for (i, tick) in [0., high / 2., high].into_iter().enumerate() {
        let label = if tick == 0. {
            "0".into()
        } else {
            format!("{tick} pt")
        };
        chart = chart.child(
            row()
                .key(format!("tick-{i}"))
                .absolute(0., y(tick) - font.line_height / 2.)
                .w(X - 7.)
                .justify_end()
                .child(meta(p, label).font(font)),
        );
        plot = plot.stroke(vec![[X, y(tick)], [X + W, y(tick)]], p.hair, p.spec.border);
    }
    let ideal = |t: f32| [X + W * t, y(52. * (1. - t))];
    for i in 0..28 {
        let t = i as f32 / 28.;
        plot = plot.stroke(vec![ideal(t), ideal(t + 0.02)], 1., p.muted().alpha(0.65));
    }
    let mut points = Vec::new();
    for (i, value) in [52., 51., 48., 48., 46., left as f32]
        .into_iter()
        .enumerate()
    {
        let x = X + W * i as f32 / 5.;
        points.push([x, y(value)]);
        chart = chart.child(
            row()
                .key(format!("x-{i}"))
                .absolute(x - 12., 78.)
                .w(24.)
                .center()
                .child(meta(p, format!("D{}", i + 1)).font(font)),
        );
    }
    plot = plot.stroke(points, 2., p.accent()).rounded_rect(
        [X + W - 3., y(left as f32) - 3., 6., 6.],
        p.round(3.),
        p.accent(),
    );
    chart.child(
        rune::canvas(plot.view_box(286., 98.))
            .key("lines")
            .absolute(0., 0.)
            .size(286., 98.)
            .a11y_hidden(),
    )
}
fn caption(p: Paint, label: &str) -> El {
    meta(p, label.to_uppercase())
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
    if let Some(input) = field
        .children
        .iter_mut()
        .find(|c| c.key_ref() == Some("labels"))
    {
        *input = std::mem::replace(input, el()).placeholder("+ Add label", p.muted());
    }
    field
}
fn estimate_field(s: &Deck, p: Paint) -> El {
    let mut field = s
        .points
        .build(p, "points", "Story points", |s: &mut Deck| &mut s.points);
    if field.role_name() == "spinbutton"
        && let Some(mark) = field.children.first_mut()
    {
        let arrow = rune::Shape::new()
            .stroke(vec![[4., 1.], [1., 4.], [4., 7.]], 1.2, p.muted())
            .stroke(vec![[1., 4.], [13., 4.]], 1.2, p.muted())
            .stroke(vec![[10., 1.], [13., 4.], [10., 7.]], 1.2, p.muted());
        *mark = rune::canvas(arrow.view_box(14., 8.))
            .size(14., 8.)
            .a11y_hidden();
    }
    field
}
pub fn panel(s: &Deck, p: Paint) -> El {
    let info = if let Some(i) = s.selected() {
        col()
            .key(format!("issue-{}", i.id))
            .w_full()
            .gap(5.)
            .child(
                row()
                    .w_full()
                    .center_y()
                    .child(text(i.key()).font(p.mono()).color(p.text()))
                    .child(space())
                    .child(meta(p, "Owner").pr(6.))
                    .child(board::avatar(p, i.owner)),
            )
            .child(
                row().key("title-slot").w_full().child(
                    s.title
                        .build(p, "title", "Issue title", |s: &mut Deck| &mut s.title)
                        .px(if s.title.is_editing() { 6. } else { 0. }),
                ),
            )
            .child(caption(p, "Status").key("status-caption"))
            .child(
                Segmented::new("status", &LANES, Some(i.lane))
                    .label("Status")
                    .width(None)
                    .compact(true)
                    .on_pick(|s: &mut Deck, n, tx| s.move_to(n, tx))
                    .build(p),
            )
            .child(caption(p, "Priority").key("priority-caption").pt(5.))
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
                    .child(caption(p, "Story points"))
                    .child(space())
                    .child(row().justify_end().child(estimate_field(s, p))),
            )
            .child(caption(p, "Labels").key("label-caption"))
            .child(labels(s, p))
            .child(caption(p, "Notes").pt(4.))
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
                .py(8.)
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
            .child(if strong {
                text(name).font(p.strong()).color(p.text())
            } else {
                let full_name = match name {
                    "MK" => "Maya Kim",
                    "TR" => "Tomás Rivera",
                    "AS" => "Ananya Sen",
                    "WL" => "Wen Li",
                    _ => name,
                };
                row()
                    .min_w(0.)
                    .shrink()
                    .center_y()
                    .gap(8.)
                    .child(board::avatar(p, name))
                    .child(
                        text(full_name)
                            .font(p.row_title())
                            .color(p.text())
                            .min_w(0.)
                            .shrink()
                            .truncate(),
                    )
            })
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
                    .w(if n == 4 { 70. } else { 92. })
                    .center_y()
                    .gap(6.)
                    .children(
                        (values.is_none() && n < 4)
                            .then(|| el().size(8., 8.).fill(board::colors(p)[n])),
                    )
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
        .w_full()
        .px(p.m.row_px)
        .child(line("Owner", None, true))
        .child(
            el().key("columns-rule")
                .w_full()
                .h(1.)
                .fill(p.spec.border_strong),
        );
    for name in OWNERS {
        t = t.child(
            line(name, Some(totals(s, Some(name))), false)
                .border_sides([0., 0., p.hair, 0.], p.spec.border_strong),
        )
    }
    t.child(
        el().key("total-rule")
            .w_full()
            .h(1.)
            .fill(p.spec.border_strong),
    )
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
    // Keep the native capture, rewind and lock lifecycle. Constrain its moving
    // front to a separate rail so it never crosses the confirmation text.
    let paper = if p.dark() {
        rune::Color::BLACK
    } else {
        rune::Color::WHITE
    };
    let tint = color::mix_srgb(paper, p.danger(), 0.09);
    let ink = board::readable(p.danger(), tint, 8.);
    // The studio contact shadow is a full-size child above the button face.
    hold.children.retain(|c| c.key_ref() != Some("contact"));
    hold = hold
        .hover(rune::Color::TRANSPARENT)
        .press(rune::Color::TRANSPARENT)
        .fill(tint)
        .hover_fill(tint)
        .press_fill(tint)
        .press_offset(0., 0.)
        .border(2., ink)
        .h(36.);
    let rail = |e: El| {
        e.pin(Some(6.), None, Some(6.), Some(6.))
            .h(3.)
            .clip_rounded(0.)
    };
    let mut moving = false;
    for c in &mut hold.children {
        if c.text.is_some() {
            *c = std::mem::replace(c, el()).key("hold-caption").color(ink);
        } else if c.key_ref() == Some("wash") {
            moving = true;
            *c = rail(std::mem::replace(c, el())).fill(ink.alpha(0.16));
            if let Some(fill) = c.children.first_mut() {
                *fill = std::mem::replace(fill, el()).fill(ink);
            }
        }
    }
    if !moving {
        hold = hold.child(rail(el()).inert().fill(ink.alpha(0.16)));
    }
    let done = s
        .issues()
        .iter()
        .filter(|i| i.lane == 3)
        .map(Issue::key)
        .collect::<Vec<_>>();
    ModalPanel::alert("guard", "Archive done issues?", ModalWidth::Narrow)
        .description(format!(
            "Remove {} completed issues ({} pt) from Cycle 14.",
            done.len(),
            totals(s, None)[3]
        ))
        .body(
            row()
                .w_full()
                .flex_wrap()
                .gap(6.)
                .children(done.into_iter().map(|key| {
                    row()
                        .px(7.)
                        .py(3.)
                        .radius(p.round(12.))
                        .fill(color::mix_srgb(p.spec.bg_panel, p.text(), 0.05))
                        .border(p.hair, p.spec.border_strong)
                        .child(text(key).font(p.mono()).color(p.text()).nowrap())
                })),
        )
        .footer_lead(row().justify_end().child(meta(p, "Hold 0.6s")))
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
        Overlay::Summary => {
            let mut panel =
                ModalPanel::new("cycle-panel", "Cycle 14 · Vulkan 120Hz", ModalWidth::Wide)
                    .description(format!(
                        "{} issues · Story points by owner and status",
                        s.issues().len()
                    ))
                    .body(summary(s, p))
                    .button(
                        Button::new("Close")
                            .key("cycle-close")
                            .shortcut_caps(&["Esc"])
                            .on_press_tx(Deck::dismiss)
                            .build(p)
                            .border(1., p.spec.border_strong),
                    )
                    .build(p);
            for part in &mut panel.children {
                match part.key_ref() {
                    Some("modal-content") => *part = std::mem::replace(part, el()).pb(6.),
                    Some("footer") => {
                        for item in &mut part.children {
                            match item.key_ref() {
                                Some("footer-rule") => {
                                    *item =
                                        std::mem::replace(item, el()).h(p.hair).fill(p.spec.border)
                                }
                                Some("footer-actions") => {
                                    *item = std::mem::replace(item, el()).py(9.)
                                }
                                _ => {}
                            }
                        }
                    }
                    _ => {}
                }
            }
            ModalSheet::new("cycle", panel)
                .bounds(ScrimBounds::Window)
                .focus_return(s.selected().map_or_else(|| "summary".into(), Issue::key))
                .on_close_tx(Deck::dismiss)
                .mount(p, layers);
            // Hardware datum marks are square, but this overlay has a rounded rim.
            if p.theme == DirectionTheme::HardwareSpecimen
                && let Some(panel) = layers.last_mut().and_then(|l| {
                    l.children
                        .iter_mut()
                        .find(|c| c.key_ref() == Some("cycle-panel"))
                })
            {
                panel
                    .children
                    .retain(|c| !c.key_ref().is_some_and(|k| k.starts_with("datum-")));
            }
        }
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
    for theme in DirectionTheme::ALL {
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
            assert!(ratio >= 7., "{theme:?} {dark}: {ratio}")
        }
    }
}
