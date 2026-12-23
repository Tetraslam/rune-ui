//! The direction gallery: every theme as a live specimen drawn in its own paint (its ground and
//! print, its title face, its selection, tag and button), grouped by category. Picking one
//! re-themes the whole studio.

use rune::{El, col, el, row, text};
use rune_ui::{
    Button, ButtonSize, ButtonTone, DirectionCategory, DirectionTheme, Paint, Segmented, SettingsRow, SettingsSection,
    ShellStyle, StatusPill, SurfaceLevel, Tone, ornament, page, surface,
};

use crate::state::Studio;

/// A specimen's height, and the gap between specimens.
const SPECIMEN_H: f32 = 140.0;
const GAP: f32 = 12.0;

/// A specimen's width: three to a row on the content rail, whatever the density.
fn specimen_w(p: Paint) -> f32 {
    ((p.m.content_max - 2.0 * GAP) / 3.0).floor()
}

pub fn view(s: &Studio, p: Paint) -> El {
    let shell_labels: Vec<&str> = ShellStyle::ALL.iter().map(|sh| sh.label()).collect();
    let recommended = s.theme.recommended_shell();
    let frame_section = SettingsSection::new("frame", "Window")
        .row(
            SettingsRow::new("shell-style", "Shell")
                .description(format!("{} is drawn for the {} shell.", s.theme.label(), recommended.label().to_lowercase()))
                .control(
                    Segmented::new("shell-switch", &shell_labels, Some(s.shell.index()))
                        .fit()
                        .on_pick(|st: &mut Studio, idx, _| st.shell = ShellStyle::from_index(idx))
                        .build(p),
                )
                .build(p),
        )
        .build(p);

    let mut sections = vec![frame_section];
    let dark = p.dark();

    for category in DirectionCategory::ALL {
        let mut grid = row().key(format!("cat-grid-{category:?}")).w_full().gap(GAP).flex_wrap();
        let mut count = 0;
        for theme in DirectionTheme::ALL.into_iter().filter(|t| t.category() == category) {
            grid = grid.child(theme_card(theme, theme == s.theme, dark, p));
            count += 1;
        }
        sections.push(
            col()
                .key(format!("cat-{category:?}"))
                .w_full()
                .gap(p.m.label_gap + 2.0)
                .child(
                    row()
                        .w_full()
                        .gap(10.0)
                        .items_end()
                        .child(p.section_label(category.label()).grow(1.0).shrink().min_w(0.0))
                        .child(text(count.to_string()).font(p.tabular(p.meta())).color(p.faint())),
                )
                .child(grid),
        );
    }

    page(p, "themes", sections)
}

/// One direction, drawn in itself.
fn specimen(theme: DirectionTheme, dark: bool, scale: f32, w: f32) -> El {
    let tp = Paint::themed(theme, dark, theme.recommended_density(), scale);
    let spec = tp.spec;
    let h = SPECIMEN_H;

    // A selected row in the direction's own selection idiom, mark and tag.
    let solid = ornament::selection_is_solid(tp);
    let (on_ink, _) = ornament::selected_inks(tp);
    let row_ink = if solid { on_ink } else { tp.text() };
    let chosen = ornament::selected(row().key("row").w_full().h(26.0).px(8.0).gap(6.0).center_y(), tp, spec.radii.sm)
        .child(ornament::marker(tp, if solid { on_ink } else { spec.accent }, true))
        .child(text("Selected").font(tp.strong()).color(row_ink).grow(1.0).truncate())
        .child(StatusPill::new("Live").key("tag").tone(Tone::Success).compact(true).on_selection(true).build(tp));

    let resting = row()
        .key("rest")
        .w_full()
        .h(24.0)
        .px(8.0)
        .gap(6.0)
        .center_y()
        .child(ornament::marker(tp, spec.accent, false))
        .child(text("At rest").font(tp.row_title()).color(tp.muted()).grow(1.0).truncate())
        .child(text("09:45").font(tp.tabular(tp.meta())).color(tp.faint()));

    let foot = row()
        .key("foot")
        .w_full()
        .pt(4.0)
        .gap(6.0)
        .center_y()
        .child(Button::new("Apply").key("primary").size(ButtonSize::Small).tone(ButtonTone::Primary).focusable(false).build(tp))
        .child(Button::new("Cancel").key("neutral").size(ButtonSize::Small).tone(ButtonTone::Neutral).focusable(false).build(tp));

    let sheet = surface::apply(col().key("sheet").w_full().px(8.0).pt(8.0).pb(9.0).gap(2.0), tp, SurfaceLevel::Panel, spec.radii.lg.min(8.0))
        .child(
            text(tp.format_title(short_name(theme)))
                .key("name")
                .font(tp.title())
                .color(tp.text())
                .truncate()
                .w_full()
                .h(26.0)
                .px(8.0),
        )
        .child(chosen)
        .child(resting)
        .child(foot.px(8.0));

    el().key("specimen")
        .w(w)
        .h(h)
        .fill(spec.bg_window)
        .clip_rounded(6.0)
        .children(ornament::backdrop(tp))
        .child(col().key("stage").w_full().h_full().px(12.0).pt(12.0).child(sheet))
        // The specimen is a picture of the direction: its controls answer nothing.
        .inert()
}

/// The direction's name without its family prefix, to fit a specimen's title line.
fn short_name(theme: DirectionTheme) -> &'static str {
    let label = theme.label();
    label.rsplit(" · ").next().unwrap_or(label)
}

fn theme_card(theme: DirectionTheme, active: bool, dark: bool, p: Paint) -> El {
    let scale = if p.hair > 0.0 { 1.0 / p.hair } else { 1.0 };
    let inset = if active { 4.0 } else { 0.0 };
    let w = specimen_w(p);
    let ring = if active { p.spec.accent } else { p.spec.border };
    let frame = el()
        .key("frame")
        .radius(7.0)
        .border(if active { 2.0 } else { p.hair.max(0.5) }, ring)
        .padding(if active { 2.0 } else { 0.0 })
        .child(specimen(theme, dark, scale, w - inset));

    let mut name = row()
        .key("name-row")
        .w_full()
        .gap(6.0)
        .center_y()
        .child(text(theme.label()).font(p.strong()).color(p.text()).truncate().grow(1.0).shrink().min_w(0.0));
    if active {
        name = name.child(StatusPill::new("Active").key("active").tone(Tone::Accent).compact(true).build(p));
    }

    col()
        .key(format!("theme-card-{}", theme.id()))
        .role("button")
        .label(format!("Use {}", theme.label()))
        .w(w)
        .gap(7.0)
        .pb(8.0)
        .hover_group()
        .focusable(true)
        .keyboard_focus_only()
        .focus_ring(2.0, 3.0, p.k.c.border_focus)
        .on_press(move |st: &mut Studio| st.set_theme(theme))
        .child(frame)
        .child(
            col()
                .key("caption")
                .w_full()
                .px(2.0)
                .gap(2.0)
                .child(name)
                .child(text(theme.summary()).font(p.description()).color(p.muted()).wrap().w_full()),
        )
}
