//! Correspondence: a list of threads beside the one being read, with the reply at its foot.

use std::rc::Rc;
use rune::{Cx, El, ScrollSpec, Tx, col, el, icon, row, text};
use rune_ui::{
    AttachmentChip, Button, ButtonSize, ButtonTone, Composer, Headline, KeyHintBar, ListRow, ListSectionHeader, Paint, Prose, SearchBar,
    SelectionBar, SplitPane, TabBar, TabItem, Toast, icons, list, motion, ornament, surface, tabs,
};

use crate::data::{Mailbox, Message, Thread};
use crate::state::{App, Split};

pub fn view(s: &App, p: Paint, cx: &Cx<App>) -> El {
    SplitPane::new("mail-split", list_pane(s, p, cx), reader(s, p, cx), &s.reader, |s: &mut App| &mut s.reader).build(p)
}

/// Height of the toolbar that leads each pane, so the two panes' rules meet.
pub const TOOLBAR_H: f32 = 48.0;

fn toolbar(s: &App, p: Paint) -> El {
    let mailbox = s.mailbox().unwrap_or(Mailbox::Inbox);
    let lead = if s.list.has_picked() {
        SelectionBar::new("selection", s.list.picked_count())
            .action(
                Button::new("Archive")
                    .key("bulk-archive")
                    .size(ButtonSize::Small)
                    .tone(ButtonTone::Neutral)
                    .on_press(|s: &mut App, tx: &mut Tx| s.archive_picked(tx))
                    .build(p),
            )
            .action(
                Button::new("Mark read")
                    .key("bulk-read")
                    .size(ButtonSize::Small)
                    .tone(ButtonTone::Ghost)
                    .on_press(|s: &mut App| s.read_picked())
                    .build(p),
            )
            .on_clear(|s: &mut App| s.list.clear_picked())
            .build(p)
            .pl(tabs::STRIP_PAD)
    } else if mailbox == Mailbox::Inbox {
        let count = |split: Split| s.threads.iter().filter(|t| t.mailbox == Mailbox::Inbox && t.unread && split.holds(t)).count();
        let items = Split::ALL
            .into_iter()
            .map(|split| {
                let item = TabItem::new(split.key(), split.label());
                if split == Split::Everything { item } else { item.count(count(split)) }
            })
            .collect();
        let mut strip = TabBar::new("splits", items, s.split.key())
            .on_pick(|s: &mut App, id: &str| {
                s.split = Split::from_key(id);
                s.list = rune_ui::ListState::new();
            })
            .build(p);
        // In a written strip the brackets are selection marks, not part of the
        // tab name. Keep the label stable when the marks change hands.
        if p.spec.idiom.tab == rune_ui::theme::TabStyle::Bracket {
            for split in Split::ALL {
                let key = format!("tab-{}", split.key());
                let Some(tab) = strip.children.iter_mut().find(|t| t.key_ref() == Some(&key)) else { continue };
                let Some(label) = tab.children.iter_mut().find(|t| t.key_ref() == Some("label")) else { continue };
                let on = s.split == split;
                let font = if on { p.strong() } else { p.row_title() };
                let bracket = |mark| text(mark).font(font).color(if on { p.text() } else { rune::Color::TRANSPARENT }).a11y_hidden();
                *label = row().center_y().child(bracket("["))
                    .child(text(p.format_label(split.label())).key("label").font(font)
                        .color(if on { p.text() } else { p.muted() }).group_color(p.text()).nowrap())
                    .child(bracket("]"));
            }
        }
        strip
    } else {
        // Outside the inbox there is nothing to split: the mailbox names itself.
        row()
            .key("mailbox-name")
            .pl(tabs::STRIP_PAD)
            .gap(8.0)
            .center_y()
            .child(text(mailbox.title()).font(p.strong()).color(p.text()))
            .child(text(s.count_in(mailbox).to_string()).font(p.tabular(p.meta())).color(p.faint()))
    };
    let mut search = SearchBar::new("search", &s.search, |s: &mut App| &mut s.search)
        .placeholder("Search mail")
        .width(168.0)
        .on_change(|s: &mut App, _| {
            let visible = s.visible();
            s.list.picked.retain(|id| visible.iter().any(|&i| s.threads[i].id == id));
            s.list.anchor = None;
            s.list.selected = 0;
        })
        .build(p);
    // Leave the magnifier and the key hint at their optical sizes.
    for target in &mut search.children {
        match target.key_ref() {
            Some("search-input") => {
                *target = std::mem::replace(target, el()).min_h(24.).align_y(rune::Align::Center).caret_blink(false);
            }
            Some("search-clear") => {
                *target = std::mem::replace(target, el()).size(24., 24.).label("Clear search").focusable(true);
            }
            _ => {}
        }
    }
    row()
        .key("mail-toolbar")
        .w_full()
        .h(TOOLBAR_H)
        // The first tab's label starts on the rows' copy rail.
        .pl(list::text_rail(p) - tabs::STRIP_PAD - tabs::lead_inset(p))
        .pr(p.m.row_px - 4.0)
        .gap(12.0)
        .center_y()
        .child(lead.grow(1.0).shrink().min_w(0.0))
        .child(search)
}

fn list_pane(s: &App, p: Paint, cx: &Cx<App>) -> El {
    let visible = s.visible();
    let ids: Rc<[String]> = visible.iter().map(|&i| s.threads[i].id.to_owned()).collect();
    let peek = s.reader.open;

    // A tab owns its collection. Within it, surviving rows close the gap after an archive.
    let mut rows = ornament::SelectionTrack::new(col().key("mail-rows").w_full().pt(4.0).pb(list::row_height(p)).instant_changes())
        .projection(s.split.key(), p);
    if visible.is_empty() {
        rows = rows.push(nothing(s, p));
    }
    // Count headers as tracks, but never spend the final visible track on a header.
    let well = p.spec.bg_well.is_some();
    let stride = list::row_height(p);
    let chrome = TOOLBAR_H + ornament::divider_height(p) + 4.0
        + if well { 2.0 * surface::WELL_INSET + 4.0 } else { 20.0 };
    let available = cx.layout_with("mail-list", move |r| (r[3] - chrome).max(0.0)).unwrap_or_default();
    let trim = available % stride;
    let capacity = (available / stride).floor() as usize;
    // Keep the scrollport fixed across tab changes. If a group would start
    // on the last track, borrow one track from the preceding header spacing
    // so its first message fits. Round cumulative shares to whole points.
    let mut tracks = 0;
    let mut borrow = 0;
    if s.settings.group_by_day {
        for (i, group) in visible.chunk_by(|&a, &b| s.threads[a].day == s.threads[b].day).enumerate() {
            if tracks + 1 == capacity {
                borrow = i + 1;
                break;
            }
            tracks += 1 + group.len();
        }
    }
    let mut headers = 0;
    let mut day = "";
    for (pos, &ti) in visible.iter().enumerate() {
        let t = &s.threads[ti];
        if s.settings.group_by_day && t.day != day {
            headers += 1;
            let mut header = ListSectionHeader::new(format!("day-{}", t.day), t.day).first(day.is_empty()).build(p).h(stride);
            if headers <= borrow {
                let share = |n: usize| (stride * n as f32 / borrow as f32).round();
                let height = stride - share(headers) + share(headers - 1);
                if stride - (stride / borrow as f32).ceil() >= p.label().line_height + 4.0 {
                    header = header.h(height).pb(4.0);
                } else if headers == borrow {
                    header = header.mt(stride);
                }
            }
            rows = rows.push(header);
            day = t.day;
        }
        let click_ids = Rc::clone(&ids);
        let mut item = ListRow::new(format!("row-{}", t.id), t.sender)
            .secondary(t.subject)
            .trailing(t.time)
            .attachment(t.has_files())
            .count(t.messages.len())
            .unread(t.unread)
            .selected(pos == s.list.selected)
            .picked(s.list.is_picked(t.id))
            .glide("mail-cursor")
            .on_press(move |s: &mut App, tx: &mut Tx| {
                let mods = tx.mods();
                s.list.handle_click(pos, &click_ids, mods.shift, mods.cmd || mods.ctrl);
                s.reply_open = false;
            })
            .on_double_press(|s: &mut App, _: &mut Tx| s.reader.open = true);
        // Beside the reader the subject needs the room; alone, the row can say how it begins.
        if peek && p.theme == rune_ui::DirectionTheme::SwissTypographic {
            item = item.lead_width(116.0).trailing_width(44.0);
        }
        if s.settings.snippets && !peek {
            item = item.snippet(t.snippet);
        }
        if t.mailbox == Mailbox::Drafts {
            item = item.tag("draft", rune_ui::Tone::Accent);
        }
        rows = item.append(rows, p);
    }

    let scroll = rows.build().key("mail-scroll").grow(1.0).min_h(0.0)
        .scroll(ScrollSpec::default()).scroll_fade(surface::edge_fade(p));
    let viewport = if well { col().w_full().h_full().min_h(0.0).pb(trim).child(scroll) } else { scroll };
    col()
        .key("mail-list")
        .w_full()
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .pb(if well { 0.0 } else { 20.0 + trim })
        .child(toolbar(s, p))
        .child(p.divider())
        .child(surface::well(viewport, p).grow(1.0).min_h(0.0))
}

/// The list's empty state: what is not here, and the one thing to do about it.
fn nothing(s: &App, p: Paint) -> El {
    let query = s.search.query().trim();
    let (title, hint) = if query.is_empty() {
        ("Nothing here.".to_owned(), "New mail lands in the inbox.".to_owned())
    } else {
        (format!("Nothing matches \u{201c}{query}\u{201d}."), "Esc clears the search.".to_owned())
    };
    col()
        .key("mail-empty")
        .w_full()
        .pt(96.0)
        .px(32.0)
        .gap(6.0)
        .items_center()
        .child(text(title).font(p.display()).color(p.muted()).wrap())
        .child(text(hint).font(p.description()).color(p.faint()))
}

/// The prose measure: as wide as the pane allows, never wider than reads well.
const MEASURE: f32 = 600.0;
const READER_PX: f32 = 24.0;

fn reading_font(p: Paint) -> rune::TextStyle {
    let mut font = p.reading();
    if p.spec.idiom.lead == rune_ui::Lead::Plain && font.line_height > 21.0 {
        font.size = font.size.min(15.0);
        font.line_height = 21.0;
    }
    font
}

// Keep the page anchored as the editor folds. Give a partial line's space
// to the reply control instead, measuring from its natural (unadjusted) size.
fn reply_height(cx: &Cx<App>, t: &Thread, p: Paint, open: bool) -> f32 {
    let base = if open { 84.0 } else { 36.0 };
    let field = if open { "reply-body" } else { "reply-bar" };
    let gap = if p.spec.bg_well.is_some() { 2.0 * surface::WELL_INSET + 2.0 } else { 8.0 };
    let edge = cx.layout("reader-foot").zip(cx.layout_size(field))
        .map(|(foot, field)| foot[1] - gap + field[1] - base);
    // Register each dependency on first mount, before any bounds exist.
    for (i, m) in t.messages.iter().enumerate() {
        let key = format!("msg-{i}");
        let who = cx.layout(&format!("{key}/who"));
        // Keep attribution and the first line together, including the gap between them.
        let body = cx.layout(&format!("{key}/body"));
        if let (Some(edge), Some([_, y, _, h])) = (edge, who)
            && y < edge && edge < body.map_or(y + h, |r| r[1] + reading_font(p).line_height) {
            return base + edge - y;
        }
        for n in 1..=m.body.split("\n\n").count() {
            let paragraph = cx.layout(&format!("{key}/body/p-{n}"));
            if let (Some(edge), Some([_, y, _, h])) = (edge, paragraph) && y < edge && edge < y + h {
                return base + (edge - y) % reading_font(p).line_height;
            }
        }
    }
    base
}

fn reader(s: &App, p: Paint, cx: &Cx<App>) -> El {
    let Some(t) = s.open_thread() else {
        return col()
            .key("reader-empty")
            .w_full()
            .h_full()
            .center()
            .child(text("No thread selected").font(p.description()).color(p.faint()));
    };
    let people = t.people();
    let mut page = col().key(format!("thread-{}", t.id)).w_full().transition(rune::Transition::none()).instant_changes();
    page = page.child(head(t, &people, p, (s.reader.width - 2.0 * READER_PX).min(MEASURE)));
    for (i, m) in t.messages.iter().enumerate() {
        page = page.child(message(i, m, p));
    }
    col()
        .key("reader")
        .animated_changes()
        .w_full()
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .motion(motion::fold(p))
        .child(surface::well(
            col().key("reader-scroll").w_full().max_w(MEASURE + 2.0 * READER_PX).px(READER_PX).pt(20.0).pb(p.reading().line_height)
                .child(page).motion(motion::fold(p)).mb(if p.spec.bg_well.is_some() { 0.0 } else { 8.0 })
                .scroll(ScrollSpec::default())
                // The footer already snaps to a line boundary. Feather just the
                // raster edge so the last complete line retains its full ink.
                .scroll_fade(surface::edge_fade(p).with_end(rune::ScrollFade::strength(3.0).linear())),
            p,
        ).grow(1.0).min_h(0.0).motion(motion::fold(p)))
        .child(reply(s, t, &people, p, reply_height(cx, t, p, s.reply_open)))
}

fn head(t: &Thread, people: &[&str], p: Paint, measure: f32) -> El {
    let n = t.messages.len();
    let mut meta = match n {
        1 => t.sender.to_owned(),
        _ => format!("{n} messages between {}", join(people)),
    };
    if t.mailbox == Mailbox::Drafts {
        meta = format!("Draft to {}", t.sender);
    }
    col()
        .key("reader-head")
        .w_full()
        .gap(8.0)
        .pb(18.0)
        .child(Headline::new("subject", t.subject).line(t.mailbox.title()).kicker(format!("Thread \u{b7} {}", t.time)).measure(measure).build(p))
        .child(text(meta).key("thread-meta").font(p.description()).color(p.muted()).truncate())
}

fn message(index: usize, m: &Message, p: Paint) -> El {
    let mut who = row().key("who").w_full().gap(8.0).center_y();
    if m.unread {
        who = who.child(ornament::marker(p, if p.spec.idiom.quiet_marks { p.spec.ink } else { p.spec.accent }, true).w(12.0));
    }
    who = who
        .child(text(m.from).key("sender").font(p.strong()).color(p.text()).truncate().grow(1.0).shrink().min_w(0.0))
        .child(text(m.when).key("received").font(p.tabular(p.meta())).color(p.faint()).nowrap());
    if p.spec.idiom.catalogue {
        // A catalogue records a letter as it records an object: numbered, attributed, dated.
        let files = match m.files.len() {
            0 => "none".to_owned(),
            1 => m.files[0].name.to_owned(),
            n => format!("{n} files"),
        };
        who = ornament::register(p, "who", &[("No.", format!("{:02}", index + 1)), ("From", m.from.to_owned()), ("Received", m.when.to_owned()), ("Enclosed", files)]);
    }
    // The thread opens the way the direction opens a text; later messages begin plainly.
    let mut body = Prose::new("body", m.body).lead(index == 0).build(p);
    // A split reader is narrower than an essay. Keep its face and tighten
    // long-form leading without displacing illuminated or raised initials.
    let font = reading_font(p);
    if font.line_height < p.reading().line_height {
        body = body.gap(9.0);
        for paragraph in &mut body.children {
            *paragraph = std::mem::replace(paragraph, el()).font(font);
        }
    }
    let blocks = surface::blocks(p);
    let mut section = col().key(format!("msg-{index}")).w_full().gap(6.0).child(who).child(body);
    // On a continuous page a rule parts one message from the next; set as blocks, each is its own.
    if !blocks {
        section = section.pt(12.0).border_sides([p.hair.max(0.5), 0.0, 0.0, 0.0], p.spec.border);
    }
    if !m.files.is_empty() {
        let mut files = row().key("files").pt(6.0).gap(6.0).flex_wrap();
        for (i, f) in m.files.iter().enumerate() {
            let name = f.name;
            files = files.child(
                AttachmentChip::new(format!("file-{i}"), f.name)
                    .size_label(f.size)
                    .on_press(move |s: &mut App, tx: &mut Tx| s.toast(Toast::new(format!("Opened {name}")), tx))
                    .build(p),
            );
        }
        section = section.child(files);
    }
    if blocks { surface::block(section, p, index).mt(14.0) } else { section.pb(12.0) }
}

/// The reply: one quiet line until it is wanted, then the composer in its place.
fn reply(s: &App, t: &Thread, people: &[&str], p: Paint, height: f32) -> El {
    let to = join(people);
    let body = if s.reply_open {
        Composer::new("reply", &s.composer, |s: &mut App| &mut s.composer)
            .placeholder(format!("Reply to {to}"))
            .submit_label("Send")
            .min_height(height)
            .on_submit(|s: &mut App, tx: &mut Tx| s.send_reply(tx))
            .build(p)
            .instant_changes()
    } else {
        row().key("reply-bar").w_full().h(height).px(11.0).gap(9.0).center_y()
            .role("button")
            .label(format!("Reply to {to}"))
            .on_press(|s: &mut App, tx: &mut Tx| s.open_reply(tx))
            .children((p.theme != rune_ui::DirectionTheme::RawText).then(|| icon(&icons::REPLY, 15.0).color(p.muted()).a11y_hidden()))
            .child(text(format!("Reply to {to}")).key("reply-label").font(p.row_title()).color(p.muted()).truncate().grow(1.0).shrink().min_w(0.0))
            .child(surface::mini_caps(p, "reply-key", &["R"], 17.0))
    };
    let body = if !p.reduced_motion {
        // Clear the outgoing label before the incoming text becomes visible.
        body.transition(rune::Transition::opacity())
            .transition_motion(rune::Curve::tween(0.085, rune::Easing::EASE_OUT), rune::Curve::tween(0.045, rune::Easing::EASE_OUT))
            .enter_delay(0.045)
    } else {
        body.transition(rune::Transition::none())
    };
    // Keep the field itself alive on both legs. Only one set of words ever
    // occupies the slot, and the editor never scales while its clip opens.
    let slot = el().key("reply-slot").w_full().motion(motion::fold(p)).clip_rounded(p.m.radii.md);
    let slot = surface::control_field(slot, p, p.m.radii.md, false);
    let slot = if p.spec.one_live_field { surface::field_print(slot, p, p.m.radii.md) } else { slot };
    let archived = t.mailbox == Mailbox::Archive;
    let hints = KeyHintBar::new("reader-hints")
        .hint(&["E"], if archived { "archived" } else { "archive" })
        .hint(&["U"], if t.unread { "mark read" } else { "mark unread" })
        .right_hint(&["J", "K"], "next, previous")
        .top_rule(false)
        .build(p);
    col()
        .key("reader-foot")
        .w_full()
        .max_w(MEASURE + 2.0 * READER_PX)
        .px(READER_PX)
        .pt(12.0)
        .pb(6.0)
        .gap(2.0)
        .motion(motion::fold(p))
        .child(slot.child(body))
        .child(hints.mx(-12.0).motion(motion::fold(p)))
}

/// "Maya", "Maya and Tomás", "Maya, Tomás and Wen".
fn join(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

#[test]
fn reading_clearance() {
    use rune_ui::DirectionTheme::{SwissTypographic, TufteDataInk, WarmPaper};
    for theme in [WarmPaper, TufteDataInk, SwissTypographic] {
        for scale in [1.25, 1.5] {
            let mut rt = rune::Runtime::new(App::default(), crate::frame::view, crate::state::WINDOW, rune::Env::new(false, scale));
            rt.state.set_theme(theme);
            rt.frame(0.0);
            rt.settle_all();
            rt.frame(1.0);
            let bottom = |r: [f32; 4]| r[1] + r[3];
            let reader = rt.presented("reader-scroll").unwrap().0;
            let paragraph = rt.presented("msg-1/body/p-2").unwrap().0;
            assert!(bottom(paragraph) + 24.0 <= bottom(reader), "{theme:?} {scale}: {paragraph:?}");
            if theme == SwissTypographic {
                let list = rt.presented("mail-scroll").unwrap().0;
                let sender = rt.presented("row-expenses/lead/sender").unwrap().0;
                assert!(sender[1] >= bottom(list) || bottom(sender) <= bottom(list));
            }
        }
    }
}

#[test]
fn reader_opens_on_a_whole_line_before_any_input() {
    for &theme in rune_ui::DirectionTheme::VANGUARD {
        let mut rt = crate::app().headless_runtime(crate::state::WINDOW, rune::Env::new(false, 2.));
        rt.state.set_theme(theme);
        rt.frame(0.0);
        let [_, top, _, height] = rt.presented("mail-scroll").unwrap().0;
        let last = rt.elements().into_iter().filter(|e| {
            e.path.contains("/mail-scroll/") && e.rect[1] < top + height &&
                e.key.as_deref().is_some_and(|k| k.starts_with("day-") || k.starts_with("row-"))
        }).max_by(|a, b| a.rect[1].total_cmp(&b.rect[1])).unwrap();
        assert!(last.key.as_deref().unwrap().starts_with("row-"), "{theme:?}: {}", last.path);
        let [_, y, _, h] = rt.presented("reader-scroll").unwrap().0;
        let who = rt.presented("msg-2/who").unwrap().0;
        let first = rt.presented("msg-2/body/p-1").unwrap().0;
        let edge = y + h;
        // The complete-line check below also applies to this first paragraph.
        assert!(who[1] >= edge - 1.0 || first[1] < edge - 1.0,
            "{theme:?}: orphaned attribution {who:?}, body {first:?}, edge {edge}");
        for e in rt.elements().into_iter().filter(|e| e.path.contains("/reader-scroll/") && e.text.is_some()) {
            let exposed = y + h - e.rect[1];
            if exposed <= 0.0 || exposed >= e.rect[3] - 1.0 { continue; }
            let line = e.text_style.unwrap().line_height;
            let phase = exposed % line;
            assert!(phase <= 1.0 || phase >= line - 1.0, "{theme:?} {}: {exposed}/{line}", e.path);
        }
    }
}
