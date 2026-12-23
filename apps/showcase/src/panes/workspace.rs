//! Realistic master-detail desktop Workspace mini-app exercising all new desktop primitives:
//! SplitPane, TabBar, SearchBar, SelectionBar, ListSectionHeader, ListRow, Badge, AttachmentChip,
//! Callout, Composer, and KeyHintBar.

use rune::{El, ScrollSpec, Tx, col, row, text};
use rune_ui::{
    AttachmentChip, Badge, Button, ButtonSize, ButtonTone, Callout, Composer, EmptyState, KeyHintBar, ListRow,
    ListSectionHeader, Paint, SearchBar, SelectionBar, SplitPane, TabBar, TabItem, Toast, Tone, icons,
};

use crate::state::{Studio, ThreadItem};

pub fn view(s: &Studio, p: Paint) -> El {
    let list_pane = build_list_pane(s, p);
    let detail_pane = build_detail_pane(s, p);

    SplitPane::new(
        "workspace-split",
        list_pane,
        detail_pane,
        &s.workspace.split,
        |st: &mut Studio| &mut st.workspace.split,
    )
    .build(p)
}

fn build_list_pane(s: &Studio, p: Paint) -> El {
    let ws = &s.workspace;
    let vis = ws.visible_indices();
    let priority_n = ws.threads.iter().filter(|t| t.tab == "priority" || t.unread).count();
    let awaiting_n = ws.threads.iter().filter(|t| t.tab == "awaiting").count();
    let starred_n = ws.threads.iter().filter(|t| t.starred).count();

    let left_controls = if ws.list.has_picked() {
        SelectionBar::new("ws-selection-bar", ws.list.picked_count())
            .action(
                Button::new("Mark read")
                    .key("bulk-read")
                    .size(ButtonSize::Small)
                    .tone(ButtonTone::Neutral)
                    .on_press(|st: &mut Studio, tx: &mut Tx| {
                        let picked = st.workspace.list.picked.clone();
                        for t in &mut st.workspace.threads {
                            if picked.contains(&t.id) {
                                t.unread = false;
                            }
                        }
                        st.workspace.list.clear_picked();
                        st.toast(Toast::success("Marked selected items read"), tx);
                    })
                    .build(p),
            )
            .on_clear(|st: &mut Studio| st.workspace.list.clear_picked())
            .build(p)
    } else {
        TabBar::new(
            "ws-tabs",
            vec![
                TabItem::new("all", "All"),
                TabItem::new("priority", "Priority").count(priority_n),
                TabItem::new("awaiting", "Awaiting").count(awaiting_n),
                TabItem::new("starred", "Starred").count(starred_n),
            ],
            ws.tab.clone(),
        )
        .on_pick(|st: &mut Studio, id: &str| {
            st.workspace.tab = id.to_owned();
            st.workspace.list.selected = 0;
        })
        .build(p)
    };

    let search = SearchBar::new("ws-search", &ws.search, |st: &mut Studio| &mut st.workspace.search)
        .placeholder("Filter…")
        .syntax_hint("Filter by sender, subject, or tag · Esc to clear")
        .width(136.0)
        .build(p);

    let toolbar = row()
        .key("ws-toolbar")
        .w_full()
        .min_h(48.0)
        // The first tab starts on the list's text rail, under the pane title.
        .pl(p.m.row_px - rune_ui::tabs::STRIP_PAD)
        .pr(p.m.row_px - 4.0)
        .py(5.0)
        .gap(10.0)
        .center_y()
        .justify_between()
        .border_sides([0.0, 0.0, p.hair.max(0.5), 0.0], p.spec.border)
        .child(left_controls)
        .child(search);

    let mut rows = col().key("ws-list-rows").w_full().py(6.0).gap(2.0);
    if vis.is_empty() {
        rows = rows.child(
            EmptyState::new("ws-empty", &icons::INBOX, "No matching threads")
                .description("Adjust the filter or press Esc to clear search.")
                .hint(&["Esc"])
                .build(p),
        );
    } else {
        let vis_ids: Vec<String> = vis.iter().map(|&i| ws.threads[i].id.clone()).collect();
        let mut last_group = "";
        for (pos, &ti) in vis.iter().enumerate() {
            let item = &ws.threads[ti];
            if item.group != last_group {
                rows = rows.child(
                    ListSectionHeader::new(format!("grp-{}", item.group), item.group)
                        .first(last_group.is_empty())
                        .build(p),
                );
                last_group = item.group;
            }
            let selected = pos == ws.list.selected;
            let picked = ws.list.is_picked(&item.id);
            let ids_click = vis_ids.clone();
            let mut list_row = ListRow::new(format!("row-{}", item.id), item.sender)
                .secondary(item.subject)
                .trailing(item.time)
                .tag(item.tag, item.tag_tone)
                .glide("ws-cursor")
                .unread(item.unread)
                .selected(selected)
                .picked(picked)
                .on_press(move |st: &mut Studio, tx: &mut Tx| {
                    let mods = tx.mods();
                    st.workspace.list.handle_click(pos, &ids_click, mods.shift, mods.cmd || mods.ctrl);
                    st.workspace.split.open = true;
                });
            if !ws.split.open {
                list_row = list_row.snippet(item.snippet);
            }
            rows = rows.child(list_row.build(p));
        }
    }

    let scroll = rows
        .key("ws-list-scroll")
        .scroll(ScrollSpec::default())
        .grow(1.0)
        .min_h(0.0);

    let footer = KeyHintBar::new("ws-list-hints")
        .hint(&["J", "K"], "navigate")
        .hint(&["/"], "filter")
        .hint(&["V"], "toggle detail")
        .right_hint(&["G"], "go chord")
        .build(p);

    col()
        .key("ws-list-pane")
        .w_full()
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .child(toolbar)
        .child(scroll)
        .child(footer)
}

fn build_detail_pane(s: &Studio, p: Paint) -> El {
    let Some(item) = s.workspace.active_thread().cloned() else {
        return col()
            .key("ws-detail-empty")
            .w_full()
            .h_full()
            .center()
            .child(EmptyState::new("no-thread", &icons::MAIL, "Select an item").build(p));
    };

    let header = detail_header(&item, p);
    let body_paragraphs = item.body.split("\n\n").enumerate().map(|(i, para)| {
        text(para.to_owned())
            .key(format!("para-{i}"))
            .font(p.reading())
            .color(p.text())
            .wrap()
            .w_full()
    });

    let mut content = col()
        .key("ws-detail-body")
        .w_full()
        .px(22.0)
        .pt(16.0)
        .pb(18.0)
        .gap(14.0)
        .child(header);

    if !item.attachments.is_empty() {
        let mut att_row = row().key("detail-atts").gap(6.0).flex_wrap();
        for (i, (fname, sz)) in item.attachments.iter().enumerate() {
            let name = (*fname).to_owned();
            att_row = att_row.child(
                AttachmentChip::new(format!("det-att-{i}"), name.clone())
                    .size_label(*sz)
                    .on_press(move |st: &mut Studio, tx: &mut Tx| {
                        st.toast(Toast::new(format!("Opened {name}")), tx);
                    })
                    .build(p),
            );
        }
        content = content.child(att_row);
    }

    content = content
        .child(p.divider())
        .children(body_paragraphs);

    if item.tag_tone == Tone::Danger {
        content = content.child(
            Callout::danger("ws-alert", "Action recommended")
                .description("Outer spread shadows halo around continuous corners. Switch to inner rims.")
                .build(p),
        );
    }

    let composer = Composer::new("ws-composer", &s.workspace.composer, |st: &mut Studio| &mut st.workspace.composer)
        .placeholder(format!("Reply to {}…", item.sender))
        .submit_label("Send reply")
        .min_height(68.0)
        .on_submit(|st: &mut Studio, tx: &mut Tx| {
            st.workspace.composer.body = rune::TextEdit::new("").rich();
            st.workspace.composer.attachments.clear();
            st.toast(Toast::success("Reply sent"), tx);
        })
        .build(p);

    let scroll = content
        .scroll(ScrollSpec::default())
        .grow(1.0)
        .min_h(0.0);

    col()
        .key("ws-detail-pane")
        .w_full()
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .fill(p.spec.bg_card)
        .child(scroll)
        .child(col().px(14.0).py(12.0).child(composer))
}

fn detail_header(item: &ThreadItem, p: Paint) -> El {
    let tid = item.id.clone();
    // A quiet toggle: the title is the hero of this pane, not its star.
    let star_btn = Button::new(if item.starred { "Starred" } else { "Star" })
        .key("detail-star")
        .size(ButtonSize::Small)
        .tone(if item.starred { ButtonTone::Neutral } else { ButtonTone::GhostMuted })
        .icon(&icons::STAR)
        .help(if item.starred { "Remove the star" } else { "Star this thread" })
        .on_press(move |st: &mut Studio| {
            if let Some(t) = st.workspace.threads.iter_mut().find(|x| x.id == tid) {
                t.starred = !t.starred;
            }
        })
        .build(p);

    col()
        .key("detail-head")
        .w_full()
        .gap(8.0)
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(Badge::new(item.tag).tone(item.tag_tone).build(p))
                .child(rune::el().grow(1.0))
                .child(star_btn),
        )
        .child(text(p.format_title(item.subject)).font(p.headline()).color(p.text()).wrap().w_full())
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(text(item.sender).font(p.strong()).color(p.text()).nowrap())
                .child(text(item.handle).font(p.mono()).color(p.faint()).truncate().grow(1.0).shrink().min_w(0.0))
                .child(text(item.time).font(p.tabular(p.meta())).color(p.muted()).nowrap()),
        )
}
