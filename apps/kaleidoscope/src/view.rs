use super::*;
use player::PLAY;
use rune::{Cx, El, Icon, Mods, ScrollSpec, col, el, icon, row, text, text_input, tok::TextStyle};
use rune_ui::{controls_extra::Aspect, popover::ContextItem};
pub fn tool(p: Paint, name: &str, glyph: &'static Icon) -> El {
    el().key(name.to_owned())
        .label(name.to_owned())
        .role("button")
        .focusable(true)
        .size(30., 30.)
        .center()
        .radius(p.round(6.))
        .hover(p.k.c.hover)
        .press(p.k.c.pressed)
        .focus_ring(1., 1., p.accent())
        .child(icon(glyph, 17.).color(p.text()))
}
fn heading(p: Paint, title: &str, size: f32) -> El {
    text(p.format_title(title))
        .font(TextStyle {
            size,
            line_height: size + 8.,
            ..p.title()
        })
        .color(p.text())
        .truncate()
}
fn caption(p: Paint, label: impl Into<String>) -> El {
    text(label.into())
        .font(p.meta())
        .color(p.muted())
        .truncate()
}
fn picker(s: &Library, p: Paint, i: usize, layer: &mut Vec<El>) -> El {
    let opts: Vec<_> = FILTERS[i]
        .iter()
        .map(|&name| PickerOption::new(name, name))
        .collect();
    let id = s.selected().unwrap_or_default();
    let current = if i < 3 {
        s.prefs.filters[i]
    } else {
        s.editions[id].tracks[i - 3]
    };
    Picker::new(
        format!("facet-{i}"),
        &opts,
        Some(FILTERS[i][current]),
        &s.pickers[i],
        move |s: &mut Library| &mut s.pickers[i],
    )
    .label(["Genre", "Year", "Order", "Audio", "Subtitles"][i])
    .on_choose(move |s, name, tx| {
        if let Some(index) = FILTERS[i].iter().position(|&v| v == name) {
            if i < 3 {
                s.prefs.filters[i] = index;
                s.refresh();
                tx.scroll_to_instant("shelf", 0., 0.)
            } else {
                s.editions[id].tracks[i - 3] = index
            }
        }
    })
    .build(p, layer)
}
fn cell(s: &Library, p: Paint, id: usize, w: f32, wide: bool) -> El {
    let f = &FILMS[id];
    let e = &s.editions[id];
    let selected = s.selection.picked.contains(&id) || s.selected() == Some(id);
    let mut art = art::poster(id, &e.title, w, wide);
    if hdr(id) && s.facet != 2 {
        art = art.child(
            el().absolute(8., 8.)
                .px(5.)
                .py(2.)
                .radius(3.)
                .fill(rune::Color::BLACK.alpha(0.66))
                .child(
                    text("4K")
                        .font(TextStyle::new(9., 700.).lh(12.))
                        .color(rune::Color::WHITE),
                ),
        )
    }
    let card = MediaCard {
        id: format!("film-{id}"),
        title: e.title.clone(),
        artwork: art,
        progress: e.position / duration(id),
    };
    let mut slot = card
        .build(
            p,
            if wide {
                Aspect::Landscape
            } else {
                Aspect::Poster
            },
            w,
            selected,
        )
        .child(caption(
            p,
            format!(
                "{}   ·   {}",
                f.year,
                if id >= SERIES {
                    "6 episodes".into()
                } else {
                    format!("{} min", f.minutes)
                }
            ),
        ))
        .on_press(move |s: &mut Library, tx: &mut Tx| {
            s.pick(id, false, false);
            s.detail.open = true;
            tx.focus("grid", false)
        })
        .on_hover_change(move |s: &mut Library, on, tx| s.hover(id, on, tx))
        .on_double_press(move |s: &mut Library| s.play(id))
        .on_secondary_press(move |s: &mut Library, point, _| {
            if !s.selection.picked.contains(&id) {
                s.pick(id, false, false)
            }
            s.selection.cursor = Some(id);
            s.preview.cancel();
            s.menu.open(point)
        });
    for (shift, cmd, ctrl, logo) in [
        (true, false, false, false),
        (false, true, false, false),
        (false, true, false, true),
        (false, false, true, false),
        (false, true, true, false),
        (true, true, false, false),
        (true, true, true, false),
        (true, true, false, true),
    ] {
        slot = slot.on_press_with(
            Mods {
                shift,
                cmd,
                ctrl,
                logo,
                alt: false,
            },
            move |s: &mut Library, tx: &mut Tx| {
                s.pick(id, shift, cmd || ctrl);
                tx.focus("grid", false)
            },
        )
    }
    slot
}
pub fn layout(s: &Library) -> PosterGrid {
    let wide = matches!(s.section, 1 | 2 | 4);
    let large = *s.prefs.large.get(Breakpoint::of(s.width));

    PosterGrid {
        width: s.width - 8.,
        min_card: match (wide, large) {
            (true, true) => 296.,
            (true, false) => 223.,
            (false, true) => 186.,
            _ => 143.,
        },
        aspect: if wide {
            Aspect::Landscape
        } else {
            Aspect::Poster
        },
        len: s.visible().len(),
        cursor: 0,
    }
}
fn grid(s: &Library, p: Paint) -> El {
    if s.visible().is_empty() {
        return col().grow(1.).center().child(
            EmptyState::new(
                "empty",
                &icons::SEARCH,
                if s.section == 4 && s.queue.is_empty() {
                    "The queue is empty"
                } else {
                    "No matching titles"
                },
            )
            .description(if s.section == 4 && s.queue.is_empty() {
                "Press Q on a title to add it to Up Next."
            } else {
                "Try another title, cast member or director."
            })
            .action(
                Button::new("Reset filters")
                    .on_press(|s: &mut Library| s.go(s.section))
                    .build(p),
            )
            .build(p),
        );
    }
    let layout = layout(s);
    let wide = matches!(layout.aspect, Aspect::Landscape);
    let gap = 18.;
    let (cols, w, h) = layout.geometry(p, gap, p.meta().line_height + 6.);
    // Fit two complete lines when the natural stride lands near
    // half a viewport. Keep the artwork at 2:3 and give surplus to gutters.
    let target = s.height / 2.;
    let fit = !wide && (h - target).abs() <= target * 0.2 && w - (h - target) / 1.5 >= 120.;
    let w = if fit {
        w - (h - target).max(0.) / 1.5
    } else {
        w
    };
    let h = if fit { target } else { h };
    let gap = if cols > 1 {
        (layout.width - w * cols as f32) / (cols - 1) as f32
    } else {
        gap
    };
    let list = col()
        .key("rows")
        .w_full()
        .growth(rune::GrowthSpec::default())
        .virtual_rows_version((cols, s.projection.clone(), w.to_bits(), wide))
        .virtual_rows(
            s.visible().len().div_ceil(cols),
            h,
            |_: &Library, i| format!("line-{i}").into(),
            move |s: &Library, i| {
                row()
                    .key(format!("line-{i}"))
                    .role("row")
                    .gap(gap)
                    .h(h)
                    .children(
                        s.visible()
                            .iter()
                            .skip(i * cols)
                            .take(cols)
                            .map(|&id| cell(s, p, id, w, wide)),
                    )
            },
        );
    col()
        .key("grid")
        .role("grid")
        .focusable(true)
        .w_full()
        .grow(1.)
        .min_h(0.)
        .on_layout_tx(move |s: &mut Library, rect, tx| {
            let old = s.columns();
            s.width = rect[2];
            s.height = rect[3];
            let cols = s.columns();
            if old != cols
                && let Some(at) = s.visible().iter().position(|i| Some(*i) == s.selected())
            {
                tx.scroll_center_unless_visible_in_instant("shelf", format!("line-{}", at / cols))
            }
        })
        .child(
            col()
                .key("shelf")
                .w_full()
                .grow(1.)
                .min_h(0.)
                .scroll(ScrollSpec::default())
                .child(list),
        )
}
fn browser(s: &Library, p: Paint, layer: &mut Vec<El>) -> El {
    let mut header = row()
        .w_full()
        .gap(10.)
        .h(44.)
        .center_y()
        .child(
            tool(p, "Sidebar", &icons::LAYOUT_LEFT).on_press(|s: &mut Library| s.sidebar.toggle()),
        )
        .child(heading(p, SECTIONS[s.section], 25.).shrink());
    if s.width > 520. {
        header = header.child(caption(
            p,
            if s.selection.picked.len() > 1 {
                format!("{} selected", s.selection.picked.len())
            } else {
                format!("{} titles", s.visible().len())
            },
        ))
    }
    header = header
        .child(el().grow(1.))
        .child(
            SearchBar::new("find", &s.search, |s: &mut Library| &mut s.search)
                .always_open(true)
                .placeholder("Search library    /")
                .on_change(|s, _| s.refresh())
                .width(if s.width > 600. { 239. } else { 155. })
                .build(p),
        )
        .child(
            tool(p, "Poster size", &icons::SLIDERS).on_press(|s: &mut Library| {
                let b = Breakpoint::of(s.width);
                s.prefs.large.set(b, !s.prefs.large.get(b))
            }),
        );
    let tabs = TabBar::new(
        "filters",
        TABS.iter().map(|&t| TabItem::new(t, t)).collect(),
        TABS[s.facet],
    )
    .on_pick(|s: &mut Library, name| {
        s.facet = TABS.iter().position(|&t| t == name).unwrap_or_default();
        s.refresh()
    })
    .build(p);
    let filters = row()
        .gap(5.)
        .center_y()
        .child(picker(s, p, 0, layer))
        .child(picker(s, p, 1, layer))
        .child(picker(s, p, 2, layer));
    let body = col()
        .w_full()
        .h_full()
        .min_w(0.)
        .px(20.)
        .pt(12.)
        .gap(10.)
        .child(header);
    let body = if s.width < 760. {
        body.child(tabs).child(filters)
    } else {
        body.child(
            row()
                .center_y()
                .w_full()
                .child(tabs)
                .child(el().grow(1.))
                .child(filters),
        )
    };
    body.child(grid(s, p))
}
fn inspector(s: &Library, p: Paint, id: usize, layer: &mut Vec<El>) -> El {
    let e = &s.editions[id];
    let f = &FILMS[id];
    let (director, cast) = CREDITS[id % 12];
    let w = s.detail.width - 36.;
    let mut detail = col()
        .w_full()
        .h_full()
        .min_w(0.)
        .gap(7.)
        .padding(18.)
        .scroll(ScrollSpec::default())
        .scroll_fade(surface::edge_fade(p))
        .child(
            row()
                .w_full()
                .center_y()
                .child(heading(p, &e.title, 21.).grow(1.).min_w(0.))
                .child(
                    tool(p, "Edit metadata", &icons::PENCIL)
                        .on_press(|s: &mut Library, tx: &mut Tx| s.run("edit", tx)),
                )
                .child(
                    tool(p, "Close inspector", &icons::CLOSE)
                        .on_press(|s: &mut Library| s.detail.open = false),
                ),
        )
        .child(
            art::still(id, true)
                .size(w, w * 0.5625)
                .clip_rounded(p.round(8.)),
        )
        .child(caption(
            p,
            format!(
                "{}   ·   {}   ·   {} min   ·   {}",
                f.year,
                GENRES[f.genre],
                f.minutes,
                if hdr(id) { "4K HDR · HEVC" } else { "1080p" }
            ),
        ))
        .child(
            row()
                .center_y()
                .gap(7.)
                .child(
                    Button::new(if e.position > 0. && e.position < duration(id) {
                        "Resume"
                    } else {
                        "Play"
                    })
                    .tone(ButtonTone::Primary)
                    .icon(&PLAY)
                    .on_press(move |s: &mut Library| s.play(id))
                    .build(p),
                )
                .child(
                    Button::new("Queue")
                        .icon(&icons::PLUS)
                        .on_press_tx(|s: &mut Library, tx| s.run("Q", tx))
                        .build(p),
                )
                .child(
                    tool(p, "Favorite", &icons::STAR)
                        .on_press(|s: &mut Library, tx: &mut Tx| s.run("F", tx))
                        .fill(if e.favorite {
                            p.accent().alpha(0.22)
                        } else {
                            p.text().alpha(0.)
                        }),
                ),
        )
        .child(
            text(f.story)
                .wrap()
                .w_full()
                .font(p.row_title())
                .color(p.text()),
        );
    for (name, value) in [("Director", director), ("Cast", cast)] {
        detail = detail.child(
            row()
                .center_y()
                .child(caption(p, name).w(70.))
                .child(text(value).font(p.strong()).color(p.text()).truncate()),
        )
    }
    for i in 3..5 {
        detail = detail.child(
            row()
                .w_full()
                .center_y()
                .child(caption(p, if i == 3 { "Audio" } else { "Subtitles" }))
                .child(el().grow(1.))
                .child(picker(s, p, i, layer)),
        )
    }
    if id >= SERIES {
        detail = detail.child(p.section_label("Season 1").key("episodes"));
        for (i, name) in [
            "First light",
            "The courier",
            "Northbound",
            "Undertow",
            "The breach",
            "Home",
        ]
        .iter()
        .enumerate()
        {
            detail = detail.child(
                Button::new(format!("{:02}    {name}", i + 1))
                    .tone(if e.episode == i {
                        ButtonTone::Neutral
                    } else {
                        ButtonTone::Ghost
                    })
                    .on_press(move |s: &mut Library| {
                        if s.editions[id].episode != i {
                            s.editions[id].episode = i;
                            s.editions[id].position = 0.
                        }
                        s.play(id)
                    })
                    .build(p),
            )
        }
    }
    detail = detail.child(p.section_label("Chapters"));
    let mut chapters = col().w_full();
    for (name, fraction) in CHAPTERS {
        let t = duration(id) * fraction;
        chapters = chapters.child(
            row()
                .key(name)
                .w_full()
                .h(24.)
                .hover(p.k.c.hover)
                .center_y()
                .on_press(move |s: &mut Library| {
                    s.play(id);
                    s.seek(t)
                })
                .child(text(name).grow(1.).font(p.row_title()).color(p.text()))
                .child(caption(p, stamp(t))),
        )
    }
    detail.child(chapters)
}
fn preview(s: &Library, p: Paint, layer: &mut Vec<El>) {
    let Some(&id) = s.preview.open() else { return };
    if s.detail.open
        || s.palette.is_open()
        || s.menu.is_open()
        || s.layers.hit("queue").is_some()
        || s.layers.hit("metadata").is_some()
        || s.pickers.iter().any(PickerState::is_open)
        || !s.visible().contains(&id)
    {
        return;
    }
    let f = &FILMS[id];
    let e = &s.editions[id];
    let content = col()
        .key("preview-body")
        .gap(8.)
        .w_full()
        .child(heading(p, &e.title, 18.))
        .child(caption(
            p,
            format!("{}  ·  {}  ·  {} min", GENRES[f.genre], f.year, f.minutes),
        ))
        .child(
            text(f.story)
                .font(p.row_title())
                .color(p.text())
                .w_full()
                .wrap(),
        )
        .child(caption(
            p,
            format!(
                "{}  ·  {}",
                if hdr(id) { "HEVC HDR" } else { "AVC" },
                AUDIO[e.tracks[0]]
            ),
        ))
        .child(
            row()
                .gap(8.)
                .child(
                    Button::new("Play")
                        .tone(ButtonTone::Primary)
                        .icon(&PLAY)
                        .on_press(move |s: &mut Library| {
                            s.preview.cancel();
                            s.play(id)
                        })
                        .build(p),
                )
                .child(
                    Button::new("Queue")
                        .icon(&icons::PLUS)
                        .on_press_tx(move |s: &mut Library, tx| {
                            s.pick(id, false, false);
                            s.run("Q", tx)
                        })
                        .build(p),
                ),
        );
    rune_kit::HoverCard::new("preview")
        .anchor_key(format!("film-{id}"))
        .placement(popover::Placement::Right)
        .width(272.)
        .surface_fill(p.spec.bg_card)
        .open(true)
        .on_hover_tx(move |s: &mut Library, on, tx| s.hover(id, on, tx))
        .on_escape(|s: &mut Library, _| s.preview.cancel())
        .child(content)
        .build_overlay(p.k, layer);
}
fn overlays(s: &Library, p: Paint, layer: &mut Vec<El>) {
    if s.palette.is_open() {
        let mut items: Vec<_> = s
            .commands
            .available(Context::default())
            .map(|c| PaletteItem::new(c.id, c.label, "Actions").keys(&[c.id]))
            .collect();
        items.extend(SECTIONS.map(|name| PaletteItem::new(name, name, "Library")));
        items.extend(
            DirectionTheme::VANGUARD.iter()
                .map(|theme| PaletteItem::new(theme.id(), theme.label(), "Direction")),
        );
        CommandPalette::new(
            &s.palette,
            items,
            |s: &mut Library| &mut s.palette,
            Library::run,
        )
        .focus_return("grid")
        .mount(p, layer)
    }
    if s.layers.hit("metadata").is_some() {
        let input = surface::control_field(row().h(36.).px(10.).center_y(), p, p.m.radii.sm, true)
            .child(
                text_input(&s.edit, p.row_title())
                    .key("rename")
                    .label("Title")
                    .single_line()
                    .grow(1.)
                    .color(p.text())
                    .on_edit(|s: &mut Library| &mut s.edit),
            );
        let panel = ModalPanel::new("title-editor", "Edit metadata", ModalWidth::Narrow)
            .description("Display title in this library")
            .body(input)
            .button(
                Button::new("Cancel")
                    .on_press(|s: &mut Library| s.close("metadata"))
                    .build(p),
            )
            .button(
                Button::new("Save")
                    .tone(ButtonTone::Primary)
                    .disabled(s.edit.text.trim().is_empty())
                    .on_press(|s: &mut Library| {
                        s.editions[s.editing].title = s.edit.text.trim().into();
                        s.close("metadata");
                        s.refresh()
                    })
                    .build(p),
            )
            .build(p);
        ModalSheet::new("metadata", panel)
            .sidebar(&s.sidebar)
            .on_close(|s: &mut Library| s.close("metadata"))
            .mount(p, layer)
    }
}
pub fn window(s: &Library, cx: &mut Cx<Library>) -> El {
    cx.keyboard_focus_only();
    let p = Paint::from_cx_themed(cx, s.prefs.theme, Some(s.prefs.dark), Density::Standard);
    let mut layer = vec![];
    let width = cx.layout_with("window", |r| r[2]).unwrap_or(1280.);
    // Six shutter leaves around a negative-space aperture.
    static APERTURE: Icon = Icon {
        name: "kaleidoscope-aperture",
        view: 24.,
        body: r#"<path fill="currentColor" d="M12.60 1.20L20.30 5.65L10.00 5.65ZM21.65 7.12L21.65 16.01L16.50 7.09ZM21.05 17.92L13.35 22.36L18.50 13.44ZM11.40 22.80L3.70 18.35L14.00 18.35ZM2.35 16.88L2.35 7.99L7.50 16.91ZM2.95 6.08L10.65 1.64L5.50 10.56Z"/>"#,
    };
    let mark = el()
        .size(34., 34.)
        .radius(p.round(8.))
        .fill(p.accent_fill())
        .center()
        .child(icon(&APERTURE, 26.).color(p.accent_on()));
    let head = row()
        .w_full()
        .gap(9.)
        .h(58.)
        .center_y()
        .px(6.)
        .child(mark)
        .child(
            col()
                .grow(1.)
                .min_w(0.)
                .child(heading(p, "Kaleidoscope", 16.))
                .child(caption(p, "Home cinema")),
        );
    let mut nav = vec![nav_group(p, "library", "Library")];
    for (i, (name, glyph)) in SECTIONS
        .into_iter()
        .zip([
            &icons::MONITOR,
            &icons::LAYERS,
            &icons::CLOCK,
            &icons::FOLDER,
            &icons::INBOX,
        ])
        .enumerate()
    {
        let n = (0..COUNT).filter(|&id| s.in_section(id, i)).count();
        nav.push(
            NavItem::new(name, glyph, name)
                .selected(s.section == i)
                .trailing(caption(p, n.to_string()).color(
                    if s.section == i && ornament::selection_is_solid(p) {
                        ornament::selected_inks(p).1
                    } else {
                        p.muted()
                    },
                ))
                .on_press_tx(move |s: &mut Library, tx| {
                    s.go(i);
                    tx.scroll_to_instant("shelf", 0., 0.);
                    tx.focus("grid", false)
                })
                .build(p),
        )
    }
    nav.push(nav_group(p, "shortlist", "Quick access"));
    for (name, glyph, tab) in [
        ("Favorites", &icons::STAR, 3),
        ("4K HDR", &icons::SPARKLES, 2),
    ] {
        nav.push(
            NavItem::new(name, glyph, name)
                .selected(s.section == 3 && s.facet == tab)
                .on_press(move |s: &mut Library| {
                    s.go(3);
                    s.facet = tab;
                    s.refresh()
                })
                .build(p),
        )
    }
    let foot = col()
        .gap(6.)
        .w_full()
        .child(
            NavItem::new("commands", &icons::KEYBOARD, "Commands")
                .trailing(caption(p, "Ctrl K"))
                .on_press(|s: &mut Library| s.palette.open())
                .build(p),
        )
        .child(
            NavItem::new("direction", &icons::PALETTE, s.prefs.theme.label())
                .trailing(caption(p, "[  ]"))
                .on_press_tx(|s: &mut Library, tx| s.run("]", tx))
                .build(p),
        )
        .child(
            NavItem::new(
                "mode",
                if p.dark() { &icons::MOON } else { &icons::SUN },
                if p.dark() { "Dark" } else { "Light" },
            )
            .trailing(caption(p, "T"))
            .on_press(|s: &mut Library| s.prefs.dark = !s.prefs.dark)
            .build(p),
        );
    let primary = browser(s, p, &mut layer);
    let panes = if let Some(id) = s.selected().filter(|_| s.detail.open) {
        let info = inspector(s, p, id, &mut layer);
        if width - s.sidebar.width - s.detail.width < 440. && s.sidebar.open {
            info
        } else {
            SplitPane::new(
                "library-split",
                primary,
                info,
                &s.detail,
                |s: &mut Library| &mut s.detail,
            )
            .build(p)
        }
    } else {
        primary
    };
    let shell = AppShell::new("Kaleidoscope", panes)
        .fill_body(true)
        .sidebar_toggle(false)
        .header_idiomatic()
        .sidebar_top(10.)
        .head(head)
        .nav(nav)
        .foot(foot)
        .sidebar(&s.sidebar, |s: &mut Library| &mut s.sidebar)
        .build(p);
    let watched = s
        .selected()
        .is_some_and(|id| s.editions[id].position >= duration(id));
    let items = [
        ("play", "Play", &PLAY),
        ("Q", "Add to Queue", &icons::PLUS),
        (
            "watched",
            if watched {
                "Mark Unwatched"
            } else {
                "Mark Watched"
            },
            &icons::CHECK,
        ),
        ("edit", "Edit Metadata", &icons::PENCIL),
    ]
    .map(|(key, name, glyph)| {
        ContextItem::new(name)
            .key(key)
            .icon(glyph)
            .on_select_tx(move |s: &mut Library, tx| s.run(key, tx))
    })
    .into();
    preview(s, p, &mut layer);
    s.menu.mount(
        p,
        "actions",
        items,
        |s: &mut Library| &mut s.menu,
        &mut layer,
    );
    let mut workspace = vec![];
    overlays(s, p, &mut workspace);
    ToastOverlay::new(&s.toasts, |s: &mut Library| &mut s.toasts).mount(p, cx, &mut workspace);
    let dock = player::dock(s, p, width, &mut layer).modal_exempt(true);
    rune_kit::root(
        col()
            .w_full()
            .h_full()
            .child(
                col()
                    .grow(1.)
                    .min_h(0.)
                    .w_full()
                    .child(shell)
                    .children(workspace),
            )
            .child(dock),
        layer,
    )
}
