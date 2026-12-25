use super::*;
use player::PLAY;
use rune::{Cx, El, Icon, Mods, ScrollSpec, col, el, icon, row, text, text_input, tok::TextStyle};
use rune_ui::{
    controls_extra::Aspect,
    popover::{ContextEntry, ContextItem},
};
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
    let size = p.spec.type_voice.display_size(size);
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
        .font(p.tabular(p.meta()))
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
    let trigger = Picker::new(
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
    .build(p, layer);
    if segmented::SegLook::of(p) == segmented::SegLook::Ruled && !s.pickers[i].is_open() {
        trigger.border_sides(
            [0., 0., p.spec.border_width.max(1.), 0.],
            p.spec.border_strong,
        )
    } else {
        trigger
    }
}
fn cell(s: &Library, p: Paint, id: usize, w: f32, wide: bool) -> El {
    let e = &s.editions[id];
    let selected = s.selection.picked.contains(&id) || s.selected() == Some(id);
    let version = (
        p.theme,
        p.dark(),
        p.reduced_motion,
        w.to_bits(),
        wide,
        selected,
        s.facet,
        &e.title,
        e.position.to_bits(),
    );
    rune::memo(format!("film-{id}"), version, || {
        card(s, p, id, w, wide, selected)
    })
}
fn card(s: &Library, p: Paint, id: usize, w: f32, wide: bool, selected: bool) -> El {
    let f = &FILMS[id];
    let e = &s.editions[id];
    let badge = (hdr(id) && s.facet != 2).then(|| {
        el().px(5.)
            .py(2.)
            .radius(p.round(3.))
            .fill(rune::Color::BLACK.alpha(0.90))
            .child(
                text("4K")
                    .key("badge")
                    .font(p.tag())
                    .color(rune::Color::WHITE),
            )
    });
    let subtitle = caption(
        p,
        format!(
            "{} · {}",
            f.year,
            if id >= SERIES {
                "6 episodes".into()
            } else {
                format!("{} min", f.minutes)
            }
        ),
    );
    let progress = e.position / duration(id);
    let mut artwork = art::poster(id, &e.title, w, wide);
    if progress > 0. && progress < 1. {
        let track = w - 16.;
        artwork = artwork.child(
            el().pin(Some(8.), None, None, Some(8.))
                .size(track, 3.)
                .radius(p.round(1.5))
                .fill(rune::Color::BLACK.alpha(0.55))
                .child(
                    el().size(track * progress, 3.)
                        .radius(p.round(1.5))
                        .fill(p.accent_fill()),
                ),
        );
    } else if progress >= 1. {
        artwork = artwork.child(
            el().pin(None, Some(6.), Some(6.), None)
                .size(18., 18.)
                .center()
                .radius(p.round(9.))
                .fill(rune::Color::BLACK.alpha(0.9))
                .child(icon(&icons::CHECK, 13.).color(rune::Color::WHITE)),
        );
    }
    let card = MediaCard {
        id: format!("film-{id}"),
        title: e.title.clone(),
        artwork,
        progress: 0.,
    };
    let aspect = if wide {
        Aspect::Landscape
    } else {
        Aspect::Poster
    };
    // Keep the selection outside the print and its progress rail.
    let mut slot = card
        .build_with(p, aspect, w, false, Some(subtitle), badge)
        .label(format!("{}, {:.0}%", e.title, progress * 100.))
        .a11y_selected(selected);
    if selected {
        slot = slot.child(
            el().absolute(-3., -3.)
                .size(w + 6., w * if wide { 0.5625 } else { 1.5 } + 6.)
                .radius(p.round(p.m.radii.md + 3.))
                .border(2., p.accent())
                .inert(),
        );
    }
    slot = slot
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
    let target = (s.height - 8.) / 2.;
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
        .virtual_rows_version((cols, s.projection_rev, w.to_bits(), wide))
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
        .pb(8.)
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
                .pl(4.)
                .pt(4.)
                .pb(20.)
                .scroll_fade(surface::edge_fade(p))
                .w_full()
                .grow(1.)
                .min_h(0.)
                .scroll(ScrollSpec::default())
                .child(list),
        )
}
// SearchBar owns focus, query changes and shortcut hints. Expand its two
// interactive children without changing the 30pt field or the clear glyph.
fn search(s: &Library, p: Paint) -> El {
    let mut field = SearchBar::new("find", &s.search, |s: &mut Library| &mut s.search)
        .always_open(true)
        .placeholder("Search library")
        .shortcut_hint("/")
        .on_change(|s, _| s.refresh())
        .width(if s.width > 600. { 239. } else { 155. })
        .build(p);
    for child in &mut field.children {
        match child.key_ref() {
            Some("find-input") => *child = std::mem::replace(child, el()).min_h(24.),
            Some("search-clear") => {
                *child = std::mem::replace(child, el())
                    .size(24., 24.)
                    .label("Clear search")
                    .focusable(true)
            }
            _ => {}
        }
    }
    field
}
fn browser(s: &Library, p: Paint, layer: &mut Vec<El>) -> El {
    let mut header = row()
        .w_full()
        .gap(10.)
        .h(44.)
        .center_y()
        .pl(4.)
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
            tool(p, "Sidebar", &icons::LAYOUT_LEFT).on_press(|s: &mut Library| s.sidebar.toggle()),
        )
        .child(search(s, p))
        .child(
            tool(p, "Poster size", &icons::SLIDERS).on_press(|s: &mut Library| {
                let b = Breakpoint::of(s.width);
                s.prefs.large.set(b, !s.prefs.large.get(b))
            }),
        );
    let mut tabs = TabBar::new(
        "filters",
        TABS.iter().map(|&t| TabItem::new(t, t)).collect(),
        TABS[s.facet],
    )
    .on_pick(|s: &mut Library, name| {
        s.facet = TABS.iter().position(|&t| t == name).unwrap_or_default();
        s.refresh()
    })
    .build(p)
    .ml(4. - tabs::STRIP_PAD - tabs::lead_inset(p));
    if p.spec.type_voice.label_uppercase {
        // Keep TabBar's measured hit boxes and animated underlay in lockstep.
        for tab in &mut tabs.children {
            if let Some(label) = tab
                .children
                .iter_mut()
                .find(|c| c.key_ref() == Some("label"))
                && let Some(spec) = &label.text
            {
                let font = TextStyle {
                    family: p.tag().family,
                    tracking: p.tag().tracking,
                    ..spec.style
                };
                *label = std::mem::replace(label, el()).font(font);
            }
        }
    }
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
        body.child(tabs).child(filters.ml(-6.))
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
    static FILLED_STAR: Icon = Icon {
        name: "favorite-star",
        view: 24.,
        body: r#"<path fill="currentColor" d="M12 2L15 8.4 22 9.4 17 14.4 18.2 21.5 12 18.1 5.8 21.5 7 14.4 2 9.4 9 8.4Z"/>"#,
    };
    let side = ButtonSize::Regular.height(p);
    let mut detail = col()
        .w_full()
        .h_full()
        .min_w(0.)
        .gap(5.)
        .padding(18.)
        .pb(24.)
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
                "{} · {} · {} min · {}",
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
                    .key("resume")
                    .icon(&PLAY)
                    .on_press(move |s: &mut Library| s.play(id))
                    .build(p),
                )
                .child(
                    Button::new("Queue")
                        .key("enqueue")
                        .icon(&icons::PLUS)
                        .on_press_tx(|s: &mut Library, tx| s.run("Q", tx))
                        .build(p),
                )
                .child(
                    button::dress(
                        el().size(side, side).center(),
                        p,
                        ButtonTone::Neutral,
                        ButtonSize::Regular.radius(p),
                        true,
                    )
                    .key("Favorite")
                    .focusable(true)
                    .role("button")
                    .label(if e.favorite {
                        "Remove from favorites"
                    } else {
                        "Add to favorites"
                    })
                    .on_press(|s: &mut Library, tx: &mut Tx| s.run("F", tx))
                    .child(
                        icon(
                            if e.favorite {
                                &FILLED_STAR
                            } else {
                                &icons::STAR
                            },
                            18.,
                        )
                        .color(if e.favorite {
                            p.accent()
                        } else {
                            p.text()
                        }),
                    ),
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
            row().center_y().child(caption(p, name).w(76.)).child(
                text(value)
                    .min_w(0.)
                    .grow(1.)
                    .font(p.strong())
                    .color(p.text())
                    .truncate(),
            ),
        )
    }
    for i in 3..5 {
        detail = detail.child(
            row()
                .w_full()
                .center_y()
                .child(caption(p, if i == 3 { "Audio" } else { "Subtitles" }).w(66.))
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
    let current = CHAPTERS
        .iter()
        .rposition(|(_, v)| duration(id) * v <= e.position);
    for (i, (name, fraction)) in CHAPTERS.into_iter().enumerate() {
        let active = id == s.player.id && current == Some(i) && e.position < duration(id);
        let t = duration(id) * fraction;
        chapters = chapters.child(
            row()
                .key(name)
                .role("button")
                .label(format!("{name} {}", stamp(t)))
                .focusable(true)
                .px(8.)
                .radius(p.round(4.))
                .fill(p.accent().alpha(if active { 0.10 } else { 0. }))
                .children(active.then(|| {
                    el().key("current-chapter")
                        .absolute(0., 5.)
                        .size(3., 14.)
                        .fill(p.accent())
                }))
                .w_full()
                .h(24.)
                .hover(p.k.c.hover)
                .center_y()
                .on_press(move |s: &mut Library| {
                    s.play(id);
                    s.seek(t)
                })
                .child(
                    text(name)
                        .grow(1.)
                        .font(if active { p.strong() } else { p.row_title() })
                        .color(p.text()),
                )
                .child(caption(p, stamp(t)).color(if active { p.accent() } else { p.muted() })),
        )
    }
    detail.child(chapters)
}
// The kit mounts dismiss shields before the anchored surface. Dress only
// the surface, leaving the shield transparent and hit testing intact.
pub fn float_surfaces(p: Paint, mounted: &mut [El]) {
    if let Some(body) = mounted.last_mut() {
        *body = surface::apply(
            std::mem::replace(body, el()),
            p,
            SurfaceLevel::Floating,
            p.round(p.m.radii.md),
        );
    }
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
            format!("{} · {} · {} min", GENRES[f.genre], f.year, f.minutes),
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
                "{} · {}",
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
    let start = layer.len();
    rune_kit::HoverCard::new("preview")
        .anchor_key(format!("film-{id}"))
        .placement(popover::Placement::Right)
        .width(272.)
        .open(true)
        .on_hover_tx(move |s: &mut Library, on, tx| s.hover(id, on, tx))
        .on_escape(|s: &mut Library, _| s.preview.cancel())
        .child(content)
        .build_overlay(p.k, layer);
    float_surfaces(p, &mut layer[start..]);
}
fn overlays(s: &Library, p: Paint, layer: &mut Vec<El>) {
    if s.palette.is_open() {
        let mut items: Vec<_> = s
            .commands
            .available(Context::default())
            .map(|c| {
                PaletteItem::new(
                    c.id,
                    c.label,
                    if matches!(c.id, "W" | "E") {
                        "Library"
                    } else {
                        "Actions"
                    },
                )
                .keys(&[c.id])
                .icon(match c.id {
                    "[" => &player::PREV,
                    "]" => &player::NEXT,
                    "T" => {
                        if p.dark() {
                            &icons::SUN
                        } else {
                            &icons::MOON
                        }
                    }
                    "/" => &icons::SEARCH,
                    "F" => &icons::STAR,
                    "Q" => &icons::PLUS,
                    "E" => &icons::PENCIL,
                    "W" => &icons::CHECK,
                    _ => &icons::LAYOUT_RIGHT,
                })
            })
            .collect();
        items.extend(
            SECTIONS
                .into_iter()
                .zip(SECTION_ICONS)
                .map(|(name, glyph)| PaletteItem::new(name, name, "Library").icon(glyph)),
        );
        items.extend(DirectionTheme::VANGUARD.iter().map(|theme| {
            PaletteItem::new(theme.id(), theme.label(), "Direction").icon(if *theme == p.theme {
                &icons::CHECK
            } else {
                &icons::PALETTE
            })
        }));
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
const SECTION_ICONS: [&Icon; 5] = [
    &icons::MONITOR,
    &icons::LAYERS,
    &icons::CLOCK,
    &icons::FOLDER,
    &icons::INBOX,
];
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
    let mark = match p.spec.surface_style {
        SurfaceStyle::BevelClassic => surface::bevel(mark, p, true),
        SurfaceStyle::AquaGloss => {
            surface::apply_fill(mark, p, SurfaceLevel::Panel, p.round(8.), p.accent_fill())
        }
        _ => mark,
    };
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
    for (i, (name, glyph)) in SECTIONS.into_iter().zip(SECTION_ICONS).enumerate() {
        let n = (0..COUNT).filter(|&id| s.in_section(id, i)).count();
        nav.push(
            NavItem::new(name, glyph, name)
                .shell(p.spec.recommended_shell)
                .selected(s.section == i)
                .trailing(caption(p, n.to_string()).color(
                    if s.section == i && ornament::selection_is_solid(p) {
                        ornament::selected_inks(p).0
                    } else if s.section == i {
                        p.text()
                    } else {
                        p.muted()
                    },
                ))
                .on_press_tx(move |s: &mut Library, tx| {
                    s.go(i);
                    tx.scroll_to_instant("shelf", 0., 0.);
                    tx.focus("grid", false)
                })
                .build(p)
                .label(format!("{name} {n}")),
        )
    }
    nav.push(nav_group(p, "shortlist", "Quick access"));
    for (name, glyph, tab) in [
        ("Favorites", &icons::STAR, 3),
        ("4K HDR", &icons::SPARKLES, 2),
    ] {
        nav.push(
            NavItem::new(name, glyph, name)
                .shell(p.spec.recommended_shell)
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
        .gap(2.)
        .w_full()
        .child(
            NavItem::new("commands", &icons::KEYBOARD, "Commands")
                .shell(p.spec.recommended_shell)
                .utility(true)
                .trailing(surface::mini_caps(p, "commands-keys", &["Ctrl", "K"], 18.))
                .on_press(|s: &mut Library| s.palette.open())
                .build(p)
                .label("Commands Ctrl K"),
        )
        .child(
            row()
                .w_full()
                .center_y()
                .px(p.m.sidebar_px)
                .gap(6.)
                .child(
                    row()
                        .key("direction")
                        .role("button")
                        .label(format!("Appearance {}, next direction ]", p.theme.label()))
                        .shortcut_hint("]")
                        .focusable(true)
                        .grow(1.)
                        .min_w(0.)
                        .h(30.)
                        .center_y()
                        .gap(8.)
                        .hover(p.k.c.hover)
                        .children(
                            (p.theme.label().len() < 17)
                                .then(|| icon(&icons::PALETTE, 15.).color(p.muted())),
                        )
                        .child(caption(p, p.theme.label()).grow(1.).min_w(0.))
                        .on_press(|s: &mut Library, tx: &mut Tx| s.run("]", tx)),
                )
                .child(
                    row()
                        .key("mode")
                        .role("button")
                        .label(if p.dark() {
                            "Appearance Light T"
                        } else {
                            "Appearance Dark T"
                        })
                        .focusable(true)
                        .h(30.)
                        .center_y()
                        .gap(4.)
                        .hover(p.k.c.hover)
                        .child(
                            icon(if p.dark() { &icons::SUN } else { &icons::MOON }, 15.)
                                .color(p.muted()),
                        )
                        .child(surface::mini_caps(p, "mode-key", &["T"], 18.))
                        .on_press(|s: &mut Library| s.prefs.dark = !s.prefs.dark),
                ),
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
    let dock = player::dock(s, p, width, &mut layer).modal_exempt(true);
    let shell = AppShell::new("Kaleidoscope", panes)
        .style(p.spec.recommended_shell)
        .bottom_dock(dock)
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
    let [play, queue, seen, edit] = [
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
        ContextEntry::item(
            ContextItem::new(name)
                .shortcut(match key {
                    "play" => "Enter",
                    "watched" => "W",
                    "edit" => "E",
                    _ => "Q",
                })
                .key(key)
                .icon(glyph)
                .on_select_tx(move |s: &mut Library, tx| s.run(key, tx)),
        )
    });
    let items = vec![play, queue, ContextEntry::Separator, seen, edit];
    preview(s, p, &mut layer);
    let start = layer.len();
    s.menu.mount(
        p,
        "actions",
        items,
        |s: &mut Library| &mut s.menu,
        &mut layer,
    );
    float_surfaces(p, &mut layer[start..]);
    let mut workspace = vec![];
    overlays(s, p, &mut workspace);
    ToastOverlay::new(&s.toasts, |s: &mut Library| &mut s.toasts).mount(p, cx, &mut workspace);
    rune_kit::root(shell.children(workspace), layer)
}
