use super::*;
use rune::{Drag, Phase};
pub fn header(s: &Deck, p: Paint) -> El {
    let mut create = action("create", "New issue")
        .tone(ButtonTone::Primary)
        .shortcut_caps(&["C"])
        .build(p)
        .px(if p.theme == DirectionTheme::RetroClassicMac {
            15.
        } else {
            12.
        });
    if let Some(cap) = create
        .children
        .iter_mut()
        .find(|c| c.key_ref() == Some("shortcut"))
        .and_then(|c| c.children.iter_mut().find(|c| c.key_ref() == Some("cap-0")))
    {
        let ink = ButtonTone::Primary.material(p).ink;
        *cap = std::mem::replace(cap, el()).border(1., ink.alpha(0.78));
    }
    row()
        .w_full()
        .center_y()
        .h(58.)
        .px(18.)
        .gap(10.)
        .child(el().size(5., 24.).fill(p.accent()))
        .children(
            (p.theme != DirectionTheme::RetroClassicMac)
                .then(|| text("Deck").font(p.headline()).color(p.text()).nowrap()),
        )
        .child(el().w(14.))
        .child(
            text("Cycle 14 · Vulkan 120Hz")
                .font(p.title())
                .color(p.text())
                .nowrap(),
        )
        .child(space())
        .child(
            action("commands", "Commands")
                .shortcut_caps(&["Ctrl", "K"])
                .build(p),
        )
        .child(
            action("inspector", "Inspector")
                .tone(if s.panel {
                    ButtonTone::Neutral
                } else {
                    ButtonTone::GhostMuted
                })
                .build(p)
                .checked(s.panel),
        )
        .child(
            action("summary", "Cycle summary")
                .shortcut_caps(&["Space"])
                .build(p),
        )
        .child(create)
}
pub fn filters(s: &Deck, p: Paint) -> El {
    let filters = ["All", "Urgent", "High", "Open"];
    let mut bar = row()
        .w_full()
        .center_y()
        .px(18.)
        .gap(10.)
        .h(50.)
        .child(
            SearchBar::new("search", &s.search, |s: &mut Deck| &mut s.search)
                .always_open(true)
                .width(212.)
                .shortcut_hint("/")
                .placeholder("Find issues")
                .on_change(|s, _| s.reconcile())
                .build(p),
        )
        .child(
            Segmented::new(
                "triage",
                &filters,
                filters.iter().position(|x| *x == s.filter),
            )
            .label("Triage")
            .fit()
            .on_pick(move |s: &mut Deck, n, _| {
                s.filter = filters[n];
                s.reconcile()
            })
            .build(p),
        )
        .child(el().size(1., 20.).fill(p.spec.border));
    for tag in ["vulkan", "perf", "a11y", "shader", "layout"] {
        let active = s.label == tag;
        bar = bar.child(
            Button::new(tag)
                .key(format!("tag-{tag}"))
                .size(ButtonSize::Small)
                .tone(if active {
                    ButtonTone::Ghost
                } else {
                    ButtonTone::GhostMuted
                })
                .on_press(move |s: &mut Deck| {
                    s.label = if s.label == tag {
                        String::new()
                    } else {
                        tag.into()
                    };
                    s.reconcile()
                })
                .build(p)
                .checked(active)
                .radius(p.round(12.))
                .fill(if active {
                    color::mix_srgb(p.spec.bg_window, p.accent(), 0.08)
                } else {
                    p.spec.bg_window
                })
                .border(1., if active { p.accent() } else { p.spec.border }),
        )
    }
    bar.child(space())
        .children(
            (s.filter != "All" || !s.label.is_empty() || !s.search.query().is_empty())
                .then(|| action("clear", "Clear").build(p)),
        )
        .child(
            meta(
                p,
                format!("{} / {} issues", s.visible().count(), s.issues().len()),
            )
            .key("count"),
        )
}
pub fn footer(s: &Deck, p: Paint) -> El {
    let done = s.issues().iter().filter(|i| i.lane == 3).count();
    let history = |id, label, enabled: bool| {
        if enabled {
            action(id, label).tone(ButtonTone::Neutral).build(p)
        } else {
            let ink = readable(
                color::mix_srgb(p.spec.bg_window, p.muted(), 0.72),
                p.spec.bg_window,
                3.4,
            );
            row()
                .key(id)
                .role("button")
                .label(label)
                .disabled(true)
                .h(ButtonSize::Small.height(p))
                .px(8.)
                .center()
                .radius(p.round(4.))
                .border(p.hair, p.spec.border)
                .child(text(label).font(p.row_title()).color(ink).a11y_hidden())
        }
    };
    let hint = if s.drag.is_some() {
        meta(p, "Drop in a column    ·    Esc to cancel")
    } else {
        let cap = |label: &str| keycap(p, format!("hint-{label}"), label, KeySize::Small, false);
        let group = || row().center_y().gap(5.);
        row()
            .center_y()
            .gap(16.)
            .child(
                group()
                    .children(["H", "J", "K", "L"].map(cap))
                    .child(meta(p, "Navigate")),
            )
            .child(
                group()
                    .child(cap("Shift"))
                    .child(meta(p, "+"))
                    .child(cap("Arrows"))
                    .child(meta(p, "Move")),
            )
            .child(group().child(cap("/")).child(meta(p, "Search")))
    };
    row()
        .h(40.)
        .w_full()
        .px(16.)
        .gap(12.)
        .center_y()
        .child(history("undo", "Undo", s.history.can_undo()))
        .child(history("redo", "Redo", s.history.can_redo()))
        .child(el().size(1., 16.).fill(p.spec.border))
        .child(hint.key("hint"))
        .child(space())
        .child(
            action("archive", &format!("Archive done ({done})…"))
                .tone(ButtonTone::Neutral)
                .disabled(done == 0)
                .build(p)
                .border(1., p.spec.border_strong),
        )
}

// Resolve ink against the actual surface, including the drop-target wash.
pub(super) fn readable(ink: rune::Color, bg: rune::Color, min: f32) -> rune::Color {
    let end = if color::wcag(rune::Color::BLACK, bg) > color::wcag(rune::Color::WHITE, bg) {
        rune::Color::BLACK
    } else {
        rune::Color::WHITE
    };
    (0..20)
        .map(|i| color::mix_srgb(ink, end, i as f32 / 20.))
        .find(|&c| color::wcag(c, bg) >= min)
        .unwrap_or(end)
}
pub(super) fn avatar(p: Paint, owner: &str) -> El {
    let fill = color::mix_srgb(p.spec.bg_panel, p.text(), 0.11);
    row()
        .size(28., 24.)
        .center()
        .radius(p.round(5.))
        .fill(fill)
        .border(1., p.spec.border_strong)
        .child(
            text(owner)
                .font(p.tag())
                .color(readable(p.text(), fill, 5.3))
                .nowrap(),
        )
}
pub fn colors(p: Paint) -> [rune::Color; 4] {
    // Some directions use the same ink for accent and warning.
    let review = if color::delta_e(p.warning(), p.accent()) < 0.08 {
        color::mix_srgb(p.accent(), p.text(), 0.52)
    } else {
        p.warning()
    };
    [p.muted(), p.accent(), review, p.success()]
}
pub fn lanes(s: &Deck, p: Paint) -> El {
    let mut board = row()
        .key("lanes")
        .grow(1.)
        .min_w(0.)
        .h_full()
        .padding(12.)
        .gap(10.);
    for (n, name) in LANES.iter().enumerate() {
        let issues = s.visible().filter(|i| i.lane == n).collect::<Vec<_>>();
        let pts = issues.iter().map(|i| i.points).sum::<usize>();
        let target =
            s.target() == Some(n) || (s.drag.is_none() && s.cycle.lane == n && issues.is_empty());
        let well = p.spec.bg_well.unwrap_or(p.spec.bg_window);
        let bg = if target {
            color::mix_srgb(well, p.accent(), 0.055)
        } else {
            well
        };
        let muted = readable(p.muted(), bg, 5.3);
        let header = row()
            .w_full()
            .center_y()
            .gap(7.)
            .h(40.)
            .child(el().size(9., 9.).radius(p.round(5.)).fill(colors(p)[n]))
            .child(
                text(*name)
                    .font(p.strong())
                    .color(readable(p.text(), bg, 5.3))
                    .nowrap(),
            )
            .child(meta(p, issues.len().to_string()).color(muted))
            .child(space())
            .child(meta(p, format!("{pts} pt")).color(muted));
        let stack = col()
            .w_full()
            .gap(9.)
            .children(issues.iter().map(|i| card(s, i, p)))
            .children(issues.is_empty().then(|| {
                col()
                    .key(format!("empty-{n}"))
                    .h(92.)
                    .w_full()
                    .center()
                    .child(meta(p, "No issues").color(muted))
            }));
        let lane = col()
            .key(format!("lane-{n}"))
            .role("group")
            .focusable(issues.is_empty() && s.cycle.lane == n)
            .label(format!("{name}, {} issues, {pts} points", issues.len()))
            .w(0.)
            .min_w(0.)
            .grow(1.)
            .h_full()
            .px(8.)
            .pb(8.)
            .radius(p.round(8.))
            .fill(bg)
            .border(
                if target { 2. } else { p.hair },
                if target { p.accent() } else { p.spec.border },
            )
            .child(header)
            .child(
                col()
                    .key(format!("stack-{n}"))
                    .w_full()
                    .grow(1.)
                    .min_h(0.)
                    .scroll(ScrollSpec::default())
                    .child(stack),
            );
        board = board.child(lane)
    }
    board
}
// Resolve the actual viewport rectangles, including gaps, after resize or panel collapse.
fn drag(s: &mut Deck, id: usize, d: &Drag, tx: &mut Tx) {
    if d.cancelled() {
        s.drag = None;
        return;
    }
    if d.phase == Phase::Down {
        s.flush_edits(tx);
        s.select(Some(id));
        s.drag = Some((id, None));
        tx.focus(format!("RUN-{id}"), false);
        return;
    }
    if !matches!(s.drag,Some((source,_)) if source==id) {
        return;
    }
    let [x, y] = d.window;
    let release = d.phase == Phase::Up;
    s.drag = (!release).then_some((id, None));
    for n in 0..4 {
        tx.read_layout(format!("lane-{n}"), move |s: &mut Deck, r, tx| {
            if s.cycle.active != Some(id)
                || n == s.cycle.lane
                || !r.is_some_and(|[l, t, w, h]| (l..l + w).contains(&x) && (t..t + h).contains(&y))
            {
                return;
            }
            if release {
                s.move_to(n, tx)
            } else if let Some((_, target)) = &mut s.drag {
                *target = Some(n)
            }
        })
    }
}
fn card(s: &Deck, i: &Issue, p: Paint) -> El {
    let id = i.id;
    let selected = Some(id) == s.cycle.active;
    let priority = PRIORITIES[i.priority];
    let ink = [p.danger(), p.warning(), p.muted(), p.muted()][i.priority];
    let bg = if selected {
        color::mix_srgb(p.spec.bg_panel, p.accent(), 0.045)
    } else {
        p.spec.bg_panel
    };
    let muted = readable(p.muted(), bg, 5.3);
    let body = readable(p.text(), bg, 5.3);
    let rank = row().gap(2.).center_y().children(
        (0..4 - i.priority).map(|k| el().key(format!("rank-{id}-{k}")).size(3., 10.).fill(ink)),
    );
    let top = row()
        .center_y()
        .w_full()
        .gap(5.)
        .child(
            text(i.key())
                .font(p.mono())
                .color(if selected { body } else { muted })
                .nowrap(),
        )
        .child(space())
        .child(rank)
        .child(meta(p, priority).color(if i.priority == 0 {
            readable(p.danger(), bg, 5.3)
        } else {
            muted
        }));
    let foot = row()
        .w_full()
        .center_y()
        .gap(7.)
        .child(
            text(i.labels.join(" · "))
                .font(p.meta())
                .color(muted)
                .truncate()
                .grow(1.)
                .min_w(0.),
        )
        .child(
            text(format!("{} pt", i.points))
                .font(p.tabular(p.meta()))
                .color(body)
                .nowrap(),
        )
        .child(avatar(p, i.owner));
    let face = col()
        .key(i.key())
        .role("button")
        .label(format!(
            "{} {priority} {} {} {} pt {}",
            i.key(),
            i.title,
            i.labels.join(" · "),
            i.points,
            i.owner
        ))
        .focusable(true)
        .w_full()
        .min_h(92.)
        .padding(10.)
        .gap(6.)
        .fill(bg)
        .hover_fill(color::mix_srgb(bg, p.accent(), 0.025))
        .radius(p.round(6.))
        .border(
            if selected { 2. } else { p.hair },
            if selected {
                p.accent()
            } else {
                p.spec.border_strong
            },
        )
        .child(top)
        .child(text(&i.title).font(p.strong()).color(body).w_full().wrap())
        .child(foot)
        .on_drag(move |s: &mut Deck, d, tx| drag(s, id, d, tx))
        .on_secondary_press(move |s: &mut Deck, point, tx| {
            s.flush_edits(tx);
            s.select(Some(id));
            s.menu.open(point)
        })
        .on_key_preview(move |s: &mut Deck, e, tx| {
            if s.overlay != Overlay::None || s.menu.is_open() || s.ws.palette.is_open() {
                return false;
            }
            if e.key == Key::Enter {
                s.select(Some(id));
                s.panel = true;
                tx.focus_when_shown("title", true);
                true
            } else {
                key(s, e, tx)
            }
        });
    interact::focus_ring(face, p, 1.)
}

#[test]
fn drop_target_text_contrast() {
    fn check(node: &El, ground: rune::Color, theme: DirectionTheme, dark: bool) {
        let bg = if node.vis.fill.a == 1. {
            node.vis.fill
        } else {
            ground
        };
        if let Some(label) = &node.text {
            let ratio = color::wcag(label.color, bg);
            assert!(ratio >= 5., "{theme:?} dark={dark}: {ratio}");
        }
        for child in &node.children {
            check(child, bg, theme, dark);
        }
    }
    let s = Deck {
        drag: Some((418, Some(2))),
        ..Deck::default()
    };
    for theme in DirectionTheme::ALL {
        for dark in [false, true] {
            let p = Paint::themed(theme, dark, Density::Standard, 2.);
            check(&lanes(&s, p), p.spec.bg_window, theme, dark);
        }
    }
}
