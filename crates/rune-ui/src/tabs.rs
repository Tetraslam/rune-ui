//! Lightweight horizontal filter/view tab strip with tabular counts and direction-aware active indicator.

use rune::{Color, El, Icon, Tx, TxHandler, icon, row, text};

use crate::color::mix_srgb;
use crate::theme::{Paint, SurfaceStyle};

/// One tab in a [`TabBar`].
#[derive(Clone, Debug)]
pub struct TabItem {
    pub id: String,
    pub label: String,
    pub count: Option<usize>,
    pub icon: Option<&'static Icon>,
}

impl TabItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), count: None, icon: None }
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }

    pub fn icon(mut self, glyph: &'static Icon) -> Self {
        self.icon = Some(glyph);
        self
    }
}

/// Horizontal tab / filter bar suited for pane headers and list toolbars.
pub struct TabBar {
    key: String,
    items: Vec<TabItem>,
    active: String,
    on_pick: Option<Box<dyn Fn(String) -> TxHandler>>,
}

impl TabBar {
    pub fn new(key: impl Into<String>, items: Vec<TabItem>, active: impl Into<String>) -> Self {
        Self { key: key.into(), items, active: active.into(), on_pick: None }
    }

    pub fn on_pick<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        let f = std::rc::Rc::new(f);
        self.on_pick = Some(Box::new(move |id: String| {
            let f = std::rc::Rc::clone(&f);
            TxHandler::new(move |s: &mut S, _: &mut Tx| f(s, &id))
        }));
        self
    }

    pub fn build(self, p: Paint) -> El {
        let style = p.spec.surface_style;
        let radius = p.m.radii.sm;
        let mut strip = row().key(self.key).role("tablist").gap(3.0).center_y();

        for item in self.items {
            let on = item.id == self.active;
            let (fill, fg, count_fg) = if on {
                match style {
                    SurfaceStyle::HardOffset | SurfaceStyle::PixelStep => {
                        (p.spec.primary_fill, p.spec.primary_ink, p.spec.primary_ink.alpha(0.85))
                    }
                    SurfaceStyle::TechnicalHairline | SurfaceStyle::PrintOutline => {
                        (mix_srgb(p.spec.bg_panel, p.spec.accent, 0.12), p.text(), p.accent())
                    }
                    _ => (mix_srgb(p.spec.bg_panel, p.spec.ink, if p.dark() { 0.11 } else { 0.07 }), p.text(), p.muted()),
                }
            } else {
                (Color::TRANSPARENT, p.muted(), p.faint())
            };

            let tab_px = if p.spec.type_voice.label_uppercase { 7.0 } else { 9.0 };
            let mut tab = p
                .corner(
                    row()
                        .key(format!("tab-{}", item.id))
                        .role("tab")
                        .h(28.0)
                        .px(tab_px)
                        .gap(5.0)
                        .center_y(),
                    radius,
                )
                .fill(fill)
                .hover_fill(if on { fill } else { p.k.c.hover });

            if on && matches!(style, SurfaceStyle::HardOffset | SurfaceStyle::PixelStep | SurfaceStyle::BevelClassic) {
                tab = tab.border(p.spec.border_width.max(1.0), p.spec.border_strong);
            } else if on && matches!(style, SurfaceStyle::TechnicalHairline | SurfaceStyle::PrintOutline) {
                tab = tab.border_sides([0.0, 0.0, 2.0, 0.0], p.spec.accent);
            }

            if let Some(glyph) = item.icon {
                tab = tab.child(icon(glyph, 13.0).color(fg).a11y_hidden());
            }
            let lbl = if p.spec.type_voice.label_uppercase { item.label.to_uppercase() } else { item.label };
            tab = tab.child(text(lbl).font(if on { p.strong() } else { p.row_title() }).color(fg).nowrap());
            if let Some(n) = item.count.filter(|&n| n > 0) {
                tab = tab.child(text(n.to_string()).font(p.tabular(p.tag())).color(count_fg).nowrap());
            }
            if let Some(ref wire) = self.on_pick {
                tab = tab.on_press(wire(item.id));
            }
            strip = strip.child(tab);
        }
        strip
    }
}

/// Cycles `active` forward (`+1`) or backward (`-1`) across `ids`.
pub fn cycle_tab<'a>(ids: &[&'a str], active: &str, step: isize) -> &'a str {
    if ids.is_empty() {
        return "";
    }
    let idx = ids.iter().position(|&id| id == active).unwrap_or(0) as isize;
    let next = (idx + step).rem_euclid(ids.len() as isize) as usize;
    ids[next]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{Density, DirectionTheme, Paint};

    #[test]
    fn cycle_wraps_cleanly() {
        let ids = ["all", "unread", "starred"];
        assert_eq!(cycle_tab(&ids, "all", -1), "starred");
        assert_eq!(cycle_tab(&ids, "starred", 1), "all");
    }

    #[test]
    fn tab_bar_builds_in_every_surface_style() {
        let items = vec![TabItem::new("all", "All"), TabItem::new("open", "Open").count(4)];
        for theme in [
            DirectionTheme::WarmPaper,
            DirectionTheme::Neobrutalism,
            DirectionTheme::SwissTypographic,
            DirectionTheme::RetroWin95,
        ] {
            let p = Paint::themed(theme, false, Density::Standard, 2.0);
            let _ = TabBar::new("tabs", items.clone(), "open").build(p);
        }
    }
}
