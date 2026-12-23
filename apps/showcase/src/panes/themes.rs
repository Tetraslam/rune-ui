//! Interactive 43-direction theme gallery grouped by category, with live swatches,
//! Light/Dark & ShellStyle switches, and instant switching.

use rune::{El, col, el, row, text};
use rune_ui::{
    Badge, DirectionCategory, DirectionTheme, Paint, Segmented, SettingsRow, SettingsSection, ShellStyle, SurfaceLevel,
    Tone, page, surface,
};

use crate::state::Studio;

pub fn view(s: &Studio, p: Paint) -> El {
    let shell_labels: Vec<&str> = ShellStyle::ALL.iter().map(|sh| sh.label()).collect();
    let frame_section = SettingsSection::new("frame", "Window & Frame")
        .row(
            SettingsRow::new("shell-style", "Shell layout")
                .description("Switch between floating panel, flush hairline, or floating sidebar island.")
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
        let themes: Vec<DirectionTheme> = DirectionTheme::ALL
            .into_iter()
            .filter(|t| t.category() == category)
            .collect();

        let mut grid = row().key(format!("cat-grid-{category:?}")).w_full().gap(10.0).flex_wrap();
        for theme in themes {
            grid = grid.child(theme_card(theme, theme == s.theme, dark, p));
        }

        sections.push(
            col()
                .key(format!("cat-{category:?}"))
                .w_full()
                .gap(p.m.label_gap)
                .child(
                    row()
                        .w_full()
                        .px(p.m.row_px)
                        .justify_between()
                        .center_y()
                        .child(p.section_label(category.label())),
                )
                .child(grid),
        );
    }

    page(p, "themes", sections)
}

fn theme_card(theme: DirectionTheme, active: bool, dark: bool, p: Paint) -> El {
    let spec = theme.spec(dark);
    let swatch = |c, k: &str| {
        el().key(k.to_owned())
            .size(16.0, 16.0)
            .radius(if spec.radii.xs == 0.0 { 0.0 } else { 4.0 })
            .fill(c)
            .border(0.5, spec.border_strong)
    };

    let swatches = row()
        .key("swatches")
        .gap(4.0)
        .center_y()
        .child(swatch(spec.bg_panel, "sw-panel"))
        .child(swatch(spec.bg_card, "sw-card"))
        .child(swatch(spec.ink, "sw-ink"))
        .child(swatch(spec.accent, "sw-accent"))
        .child(swatch(spec.primary_fill, "sw-primary"));

    let mut head = row()
        .key("card-head")
        .w_full()
        .justify_between()
        .center_y()
        .gap(6.0)
        .child(text(theme.label()).font(p.strong()).color(p.text()).truncate());
    if active {
        head = head.child(Badge::new("Active").tone(Tone::Accent).build(p));
    }

    let card = col()
        .key(format!("theme-card-{}", theme.id()))
        .w(234.0)
        .px(12.0)
        .py(10.0)
        .gap(8.0)
        .on_press(move |st: &mut Studio| st.set_theme(theme))
        .child(head)
        .child(text(theme.summary()).font(p.description()).color(p.muted()).wrap().w_full())
        .child(swatches);

    let styled = surface::apply(card, p, SurfaceLevel::Card, p.m.radii.lg);
    if active {
        styled.border(2.0, p.spec.accent)
    } else {
        styled.hover_fill(p.k.c.hover)
    }
}
