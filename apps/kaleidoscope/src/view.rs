use super::*;
use player::PLAY;
use rune::{Cx, El, Icon, ScrollSpec, col, el, icon, row, text, tok::TextStyle};
use rune_ui::{
    controls_extra::Aspect,
    popover::{ContextEntry, ContextItem},
};
use std::sync::LazyLock;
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
    static OPTIONS: LazyLock<[Vec<PickerOption>; 5]> = LazyLock::new(|| {
        FILTERS.map(|names| {
            names
                .iter()
                .map(|&name| PickerOption::new(name, name))
                .collect()
        })
    });
    let id = s.selected().unwrap_or_default();
    let current = if i < 3 {
        s.prefs.filters[i]
    } else {
        s.editions[id].tracks[i - 3]
    };
    let build = |out: &mut Vec<El>| {
        Picker::new(
            format!("facet-{i}"),
            &OPTIONS[i],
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
        .build(p, out)
    };
    // Open popovers own focus and their overlay list. Cache only closed triggers.
    let trigger = if s.pickers[i].is_open() {
        build(layer)
    } else {
        rune::memo(
            format!("facet-{i}-trigger"),
            (
                p.theme,
                p.dark(),
                p.density,
                p.hair.to_bits(),
                p.reduced_motion,
                current,
                if i < 3 { 0 } else { id },
            ),
            || build(layer),
        )
    };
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
        p.density,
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
    let subtitle = caption(p, &metadata(id).subtitle);
    let progress = e.position / duration(id);
    let mut artwork = art::poster(id, &e.title, w, wide);
    if progress > 0. && progress < 1. {
        let track = w - 16.;
        let fill = p.accent_fill();
        let (rim, backing) = if !p.dark() && rune_ui::color::wcag(fill, rune::Color::BLACK) < 3. {
            (p.hair, p.spec.bg_panel)
        } else {
            (0., rune::Color::BLACK.alpha(0.55))
        };
        artwork = artwork.child(
            el().pin(Some(8. - rim), None, None, Some(8. - rim))
                .size(track + 2. * rim, 3. + 2. * rim)
                .radius(p.round(1.5 + rim))
                .fill(backing)
                .child(
                    el().absolute(rim, rim)
                        .size(track * progress, 3.)
                        .radius(p.round(1.5))
                        .fill(fill),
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
    Selection::bind_press(slot, id, |s: &mut Library, id, shift, add, tx| {
        s.pick(id, shift, add);
        if !shift && !add {
            s.detail.open = true;
        }
        tx.focus("grid", false)
    })
    .on_hover_change(move |s: &mut Library, on, tx| s.hover(id, on, tx))
    .on_double_press(move |s: &mut Library| s.play(id))
    .on_secondary_press(move |s: &mut Library, point, _| {
        if !s.selection.picked.contains(&id) {
            s.pick(id, false, false)
        }
        s.selection.cursor = Some(id);
        s.sync_editor();
        s.preview.cancel();
        s.menu.open(point)
    })
}
pub fn layout(s: &Library, width: f32) -> PosterGrid {
    let wide = matches!(s.section, 1 | 2 | 4);
    let large = *s.prefs.large.get(Breakpoint::of(width));

    PosterGrid {
        width: width - 8.,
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
fn grid(s: &Library, p: Paint, width: f32) -> El {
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
    let layout = layout(s, width);
    let wide = matches!(layout.aspect, Aspect::Landscape);
    let gap = 18.;
    let (cols, w, h) = layout.geometry(p, gap, p.meta().line_height + 6.);
    // Wrapping the filters adds one compact row and its gap. Use that
    // destination height immediately, then reconcile against native layout.
    let extra = |w: f32| {
        if w < 760. {
            10. + p.m.row_h_compact.min(28. + 2. * tabs::STRIP_PAD)
        } else {
            0.
        }
    };
    let height = s.height + extra(s.width) - extra(width);
    // Fit two complete rows without changing the artwork aspect ratio.
    let target = (height - 8.) / 2.;
    let aspect = if wide { 9. / 16. } else { 1.5 };
    let fit = (h - target).abs() <= target * 0.2 && w - (h - target).max(0.) / aspect >= 120.;
    let w = if fit {
        w - (h - target).max(0.) / aspect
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
        .virtual_overscan(0., 0.)
        .virtual_rows_version((
            cols,
            s.projection_rev,
            w.to_bits(),
            h.to_bits(),
            gap.to_bits(),
            wide,
            p.reduced_motion,
            p.theme,
            p.dark(),
            p.density,
        ))
        .virtual_rows(
            s.visible().len().div_ceil(cols),
            h,
            |_: &Library, i| format!("line-{i}").into(),
            move |s: &Library, i| {
                let ids = s.visible().chunks(cols).nth(i).unwrap_or_default();
                row()
                    .key(format!("line-{i}"))
                    .role("row")
                    .gap(gap)
                    .h(h)
                    .children(ids.iter().map(|&id| cell(s, p, id, w, wide)))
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
            if (rect[2] - width).abs() < 0.01 && (rect[3] - height).abs() < 0.01 {
                // Only keyboard navigation needs the committed dimensions.
                tx.live_only();
            }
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
fn search(s: &Library, p: Paint, width: f32) -> El {
    SearchBar::new("find", &s.search, |s: &mut Library| &mut s.search)
        .always_open(true)
        .placeholder("Search library")
        .shortcut_hint("/")
        .on_change(|s, _| s.refresh())
        .width(if width > 600. { 239. } else { 155. })
        .build(p)
}
fn browser(s: &Library, p: Paint, width: f32, layer: &mut Vec<El>) -> El {
    let mut header = row()
        .w_full()
        .gap(10.)
        .h(44.)
        .center_y()
        .pl(if s.ws.sidebar.open {
            4.
        } else {
            settings::COLLAPSED_SLOT + 12.
        })
        .child(heading(p, SECTIONS[s.section], 25.).shrink());
    if width > 520. {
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
            Button::icon_only("Inspector", &icons::LAYOUT_RIGHT, "Inspector")
                .active(s.detail.open)
                .disabled(s.selected().is_none())
                .shortcut("I")
                .on_press(|s: &mut Library| s.detail.toggle())
                .build(p),
        )
        .child(search(s, p, width))
        .child(
            Button::icon_only("Poster size", &icons::SLIDERS, "Poster size")
                .on_press(|s: &mut Library| {
                    let b = Breakpoint::of(s.width);
                    s.prefs.large.set(b, !s.prefs.large.get(b))
                })
                .build(p),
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
    let body = if width < 760. {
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
    body.child(grid(s, p, width))
}
struct Metadata {
    subtitle: String,
    format: String,
    chapters: [String; CHAPTERS.len()],
}
fn metadata(id: usize) -> &'static Metadata {
    static DATA: [std::sync::OnceLock<Metadata>; COUNT] =
        [const { std::sync::OnceLock::new() }; COUNT];
    DATA[id].get_or_init(|| {
        let f = &FILMS[id];
        Metadata {
            subtitle: if id >= SERIES {
                format!("{} · 6 episodes", f.year)
            } else {
                format!("{} · {} min", f.year, f.minutes)
            },
            format: format!(
                "{} · {} · {} min · {}",
                f.year,
                GENRES[f.genre],
                f.minutes,
                if hdr(id) { "4K HDR · HEVC" } else { "1080p" }
            ),
            chapters: CHAPTERS.map(|(_, fraction)| stamp(duration(id) * fraction)),
        }
    })
}
fn inspector(s: &Library, p: Paint, id: usize, cx: &Cx<Library>, layer: &mut Vec<El>) -> El {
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
    let mut title = s.edit.on_commit(
        p,
        "rename",
        "Title",
        |s: &mut Library| &mut s.edit,
        move |s, value| {
            if !value.trim().is_empty() {
                s.editions[id].title = value.trim().into();
            }
            s.edit.value.clone_from(&s.editions[id].title);
            s.refresh();
        },
    );
    if s.edit.is_editing() {
        title = title.key("rename");
    }
    // InlineEdit exposes begin only through its trigger. Route E, menu and palette
    // through the same activation once the inspector has mounted.
    if s.request_edit
        && let Some(begin) = title.handlers.on_press.clone()
    {
        title = title
            .key("begin-rename")
            .on_mount_handler(rune::TxHandler::from_erased(move |mut state, tx| {
                state.reborrow().downcast::<Library>().request_edit = false;
                rune::TxHandler(begin.clone()).call(state, tx)
            }));
    }
    let mut detail = col()
        .key("inspector-scroll")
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
                .gap(4.)
                .child(title.grow(1.).min_w(0.).shrink())
                .child(
                    Button::icon_only("Edit metadata", &icons::PENCIL, "Edit metadata")
                        .on_press_tx(|s: &mut Library, tx| s.run("edit", tx))
                        .build(p),
                )
                .child(
                    Button::icon_only("Close inspector", &icons::CLOSE, "Close inspector")
                        .on_press(|s: &mut Library| s.detail.open = false)
                        .build(p),
                ),
        )
        .child(
            el().key("artwork")
                .child(art::still(id, true).w_full().h_full())
                .role("button")
                .label(format!("Preview {}", e.title))
                .shortcut_hint("Space")
                .focusable(true)
                .focus_ring(2., 1., p.accent())
                .on_press(|s: &mut Library, tx: &mut Tx| {
                    s.look = true;
                    tx.focus_when_shown("still-panel", true)
                })
                .size(w, w * 0.5625)
                .clip_rounded(p.round(8.)),
        )
        .child(caption(p, &metadata(id).format))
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
                        .shortcut_caps(&["Q"])
                        .icon(&icons::PLUS)
                        .on_press_tx(|s: &mut Library, tx| s.run("Q", tx))
                        .build(p),
                )
                .child(
                    Button::icon_only(
                        "Favorite",
                        if e.favorite {
                            &FILLED_STAR
                        } else {
                            &icons::STAR
                        },
                        if e.favorite {
                            "Remove from favorites"
                        } else {
                            "Add to favorites"
                        },
                    )
                    .active(e.favorite)
                    .on_press_tx(|s: &mut Library, tx| s.run("F", tx))
                    .build(p)
                    .size(side, side),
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
    const CHAPTER_HEIGHT: f32 = 24.;
    let mut chapters = col().w_full().key("chapters");
    // The season list pushes chapters through the fold. Put any partial
    // row's space above the first chapter, independent of scroll position.
    if id >= SERIES {
        let bounds = cx.layout("inspector-scroll").zip(cx.layout("chapters"));
        if let Some((pane, list)) = bounds {
            let available = pane[1] + pane[3] - list[1];
            if available > 0. && available < CHAPTER_HEIGHT * CHAPTERS.len() as f32 {
                chapters = chapters.pt(available % CHAPTER_HEIGHT);
            }
        }
    }
    let current = CHAPTERS
        .iter()
        .rposition(|(_, v)| duration(id) * v <= e.position);
    for (i, (name, fraction)) in CHAPTERS.into_iter().enumerate() {
        let active = id == s.player.id && current == Some(i) && e.position < duration(id);
        let t = duration(id) * fraction;
        let time = &metadata(id).chapters[i];
        chapters = chapters.child(
            row()
                .key(name)
                .role("button")
                .label(format!("{name} {time}"))
                .focusable(true)
                .px(8.)
                .radius(p.round(4.))
                .fill(if active {
                    color::mix_srgb(p.spec.bg_card, p.accent(), 0.08)
                } else {
                    p.accent().alpha(0.)
                })
                .children(active.then(|| {
                    el().key("current-chapter")
                        .absolute(0., 5.)
                        .size(3., 14.)
                        .fill(p.accent())
                }))
                .w_full()
                .h(CHAPTER_HEIGHT)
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
                .child(caption(p, time).color(if active { p.text() } else { p.muted() })),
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
    if s.detail.open || s.busy() || !s.visible().contains(&id) {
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
fn commands(s: &Library) -> Vec<PaletteItem> {
    if !s.ws.palette.is_open() {
        return vec![];
    }
    let mut items: Vec<_> =
        s.ws.commands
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
    items
}
const SECTION_ICONS: [&Icon; 5] = [
    &icons::MONITOR,
    &icons::LAYERS,
    &icons::CLOCK,
    &icons::FOLDER,
    &icons::INBOX,
];
pub fn window(s: &Library, cx: &mut Cx<Library>) -> El {
    let p = s.ws.paint(cx);
    let mut layer = vec![];
    let width = cx.layout_with("window", |r| r[2]).unwrap_or(1280.);
    let mut nav = SidebarSection::new("library", "Kaleidoscope");
    for (i, (name, glyph)) in SECTIONS.into_iter().zip(SECTION_ICONS).enumerate() {
        let n = (0..COUNT).filter(|&id| s.in_section(id, i)).count();
        nav = nav.item(
            NavItem::new(name, glyph, name)
                .selected(s.section == i)
                .count(n)
                .on_press_tx(move |s: &mut Library, tx| {
                    s.go(i);
                    tx.scroll_to_instant("shelf", 0., 0.);
                    tx.focus("grid", false)
                }),
        );
    }
    let mut quick = SidebarSection::new("shortlist", "Quick access");
    for (name, glyph, tab) in [
        ("Favorites", &icons::STAR, 3),
        ("4K HDR", &icons::SPARKLES, 2),
    ] {
        quick = quick.item(
            NavItem::new(name, glyph, name)
                .selected(s.section == 3 && s.facet == tab)
                .on_press(move |s: &mut Library| {
                    s.go(3);
                    s.facet = tab;
                    s.refresh()
                }),
        );
    }
    let actions = SidebarSection::new("workspace", "Workspace")
        .item(
            NavItem::new("commands", &icons::KEYBOARD, "Commands")
                .utility(true)
                .shortcut(&["Ctrl", "K"])
                .on_press(|s: &mut Library| s.ws.palette.open()),
        )
        .item(
            NavItem::new("direction", &icons::PALETTE, p.theme.label())
                .utility(true)
                .shortcut(&["]"])
                .on_press(|s: &mut Library| s.ws.step_theme(1)),
        )
        .item(
            NavItem::new(
                "mode",
                if p.dark() { &icons::SUN } else { &icons::MOON },
                if p.dark() { "Light mode" } else { "Dark mode" },
            )
            .utility(true)
            .shortcut(&["T"])
            .on_press_tx(|s: &mut Library, tx| s.ws.toggle_dark(tx)),
        );
    let selected = s.selected().filter(|_| s.detail.open);
    let panes = if let Some(id) =
        selected.filter(|_| width - s.ws.sidebar.width - s.detail.width < 440. && s.ws.sidebar.open)
    {
        inspector(s, p, id, cx, &mut layer)
    } else {
        // Keep the shelf mounted at one path. Use the split's outer measurement
        // before building virtual rows, rather than mounting a stale six-column
        // shelf and replacing it when the grid reports the new width.
        let mut split = s.detail;
        split.open = selected.is_some();
        let grid_width = cx
            .layout_with("library-split", |r| r[2])
            .map_or(s.width, |w| {
                let inset = if p.spec.bg_well.is_some() {
                    2. * surface::WELL_INSET
                } else {
                    0.
                };
                let detail = if split.open && !p.layout.compact_nav {
                    split.width
                        + split_pane::Seam::of(p).width()
                        + if p.spec.detail_sheet && !p.spec.tiled_panes {
                            split_pane::GUTTER
                        } else {
                            0.
                        }
                } else {
                    0.
                };
                (w - inset - detail).max(split_pane::PRIMARY_MIN) - 40.
            });
        let primary = browser(s, p, grid_width, &mut layer);
        let info = selected.map_or_else(el, |id| inspector(s, p, id, cx, &mut layer));
        SplitPane::new("library-split", primary, info, &split, |s: &mut Library| {
            &mut s.detail
        })
        .build(p)
    };
    let panes = if p.reduced_motion {
        panes.instant_changes()
    } else {
        panes
    };
    let dock = player::dock(s, p, width, &mut layer).modal_exempt(true);
    preview(s, p, &mut layer);
    if s.menu.is_open() {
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
        let start = layer.len();
        s.menu.mount(
            p,
            "actions",
            items,
            |s: &mut Library| &mut s.menu,
            &mut layer,
        );
        float_surfaces(p, &mut layer[start..]);
    }
    if s.look
        && let Some(id) = s.selected()
    {
        QuickLook::new(
            "still",
            art::enlargement(id).w_full().h_full().aspect_fit(16. / 9.),
            &s.editions[id].title,
            |s: &mut Library| s.look = false,
        )
        .meta(format!("{} · {}", FILMS[id].year, CREDITS[id % 12].0))
        .focus_return("artwork")
        .gallery(
            s.visible()
                .iter()
                .position(|i| *i == id)
                .unwrap_or_default(),
            s.visible().len(),
            |s, at| {
                if let Some(&id) = s.visible().get(at) {
                    s.pick(id, false, false)
                }
            },
        )
        .mount(p, &mut layer);
    }
    AppFrame::new("Kaleidoscope", s, lens!(Library=>ws), panes)
        .bottom_dock(dock)
        .fill_body(true)
        .header_idiomatic()
        .nav_sections([nav, quick, actions])
        .focus_return("grid")
        .commands(commands(s), Library::run)
        .overlays(move |_, layers| layers.extend(layer))
        .build(cx)
}
