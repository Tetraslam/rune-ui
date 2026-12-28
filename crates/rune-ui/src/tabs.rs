//! Lightweight horizontal filter/view tab strip with tabular counts and direction-aware active indicator.

use rune::{El, Icon, Tx, TxHandler, el, icon, row, text};

use crate::DirectionTheme::Dither;
use crate::interact;
use crate::surface;
use crate::theme::{Paint, TabStyle};

/// Room round the strip for a focus ring inside the scroll clip. A toolbar that wants the first
/// tab on its text rail pads its leading edge by the rail less this.
pub const STRIP_PAD: f32 = 3.0;

/// How far a tab's label stands in from the tab's own edge in this direction's tab idiom, so a
/// toolbar can put the first label (not the first pill) on its text rail.
pub fn lead_inset(p: Paint) -> f32 {
    // A bare underline needs no room beside its label; a swept or filled ground does.
    if p.spec.idiom.tab == TabStyle::Underline && p.theme != Dither { 0.0 } else { 9.0 }
}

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
        let spec = p.spec;
        let style = spec.idiom.tab;
        let radius = p.m.radii.sm;
        let h = 28.0;
        let px = lead_inset(p);
        let gap = if px == 0.0 { 14.0 } else { 3.0 };
        // Reserve both font weights: picking a tab must not move the other hit targets.
        let width_of = |item: &TabItem| {
            let label = if spec.type_voice.label_uppercase { item.label.to_uppercase() } else { item.label.clone() };
            let measure = |font| crate::fonts::measure_cached(font, &label).ceil();
            let count = item
                .count
                .filter(|&n| n > 0)
                .map_or(0., |n| 5. + crate::fonts::measure_cached(p.tabular(p.tag()), &n.to_string()).ceil());
            let icon = if item.icon.is_some() { 18. } else { 0. };
            (measure(p.strong()).max(measure(p.row_title())) + count + 2. * px + icon).max(24.)
        };
        // A strip wider than its room scrolls sideways under the wheel, fading at the edge it
        // runs past, instead of pushing its neighbours out of the toolbar.
        let mut strip = row()
            .key(self.key)
            .role("tablist")
            .focus_group()
            .focus_group_axis(rune::FocusGroupAxis::Horizontal)
            .focus_group_active(format!("tab-{}", self.active))
            .gap(gap)
            .center_y()
            .shrink()
            .min_w(0.0)
            .px(STRIP_PAD)
            .py(STRIP_PAD)
            .scroll_x()
            .scroll_x_wheel(true)
            .scroll_fade(surface::edge_fade(p));

        let mut actions = Vec::new();
        let mut left = STRIP_PAD;
        for item in self.items {
            let width = width_of(&item);
            let on = item.id == self.active;
            let (fg, count_fg) = match (on, style) {
                (false, _) => (p.muted(), p.muted()),
                (true, TabStyle::Invert) => (spec.primary_ink, spec.primary_ink),
                (true, TabStyle::Boxed) => (spec.select_ink, spec.select_muted),
                (true, _) => (p.text(), p.muted()),
            };
            // A tab's own content changes in one frame: its label takes its weight and its count its
            // ink at once, so nothing is ever drawn twice or over its neighbour. Only the
            // indicator, where the direction moves one, travels.
            let mut tab = row()
                .key(format!("tab-{}", item.id))
                .role("tab")
                .cursor(rune::Cursor::Pointer)
                .a11y_selected(on)
                .w(width)
                .h(h)
                .px(px)
                .gap(5.0)
                .center_y()
                .keyboard_focus_only()
                .focusable(true)
                .instant_changes()
                .motion(rune::Spring::NONE);

            // Knockout ink and its ground must arrive together, even during a reversal.
            // Only low-contrast indicators travel under neighbouring labels.
            tab = interact::focus_ring(tab, p, -1.);
            let plate = || el().key("tab-underlay").absolute(left, STRIP_PAD).size(width, h);
            if on {
                match style {
                    TabStyle::Invert => tab = p.corner(tab, radius).fill(spec.primary_fill),
                    TabStyle::Boxed => {
                        let rim = if p.theme == Dither { spec.accent.alpha(0.45) } else { spec.border_strong };
                        tab = p.corner(tab, radius).fill(spec.select_fill).border(p.hair, rim);
                    }
                    TabStyle::Underline => {
                        let depth = match p.theme {
                            crate::DirectionTheme::Editorial => 1.5,
                            crate::DirectionTheme::Drafting => p.hair,
                            _ => 2.,
                        };
                        let rule = plate().absolute(left, STRIP_PAD + h - depth).h(depth).fill(spec.accent);
                        strip = strip.child(crate::motion::underlay(rule, p));
                    }
                    _ => {
                        let pill = p.corner(plate(), radius).fill(surface::tint(p, 0.11, 0.07));
                        strip = strip.child(crate::motion::underlay(pill, p));
                    }
                }
            } else {
                // Reversed copy may never be caught between two grounds.
                let cut = (rune::Anim::INSTANT, rune::Anim::INSTANT);
                let (arrive, leave) = if style == TabStyle::Invert { cut } else { interact::hover_curves(p) };
                tab = p.corner(tab.hover_group(), radius).hover_motion(arrive, leave);
                tab = match style {
                    TabStyle::Invert => tab.hover_fill(p.text()),
                    TabStyle::Underline => tab,
                    _ => tab.hover_fill(p.k.c.hover),
                };
            }
            // Selection changes the ground, never the identity of the moving wash.
            if p.theme == Dither {
                tab = crate::button::curtain(tab, p, interact::curtain(p, spec.bg_panel), radius, None)
                    .child(interact::halo(p, radius));
            }
            left += width + gap;
            // Unselected copy takes the hover in its ink: paper on Computah's reversed ground, full
            // ink elsewhere.
            let lit = (!on).then(|| if style == TabStyle::Invert { spec.bg_panel } else { p.text() });
            let answer = |part: El| match lit {
                Some(ink) => part.group_color(ink),
                None => part,
            };
            if let Some(glyph) = item.icon {
                let glyph = answer(icon(glyph, 13.0).key("icon").color(fg).a11y_hidden());
                tab = tab.child(if on { glyph } else { interact::glint(glyph, p) });
            }
            let label = if spec.type_voice.label_uppercase { item.label.to_uppercase() } else { item.label };
            let font = if on { p.strong() } else { p.row_title() };
            tab = tab.child(answer(text(label).key("label").font(font).color(fg).nowrap()));
            if let Some(n) = item.count.filter(|&n| n > 0) {
                tab = tab.child(answer(text(n.to_string()).key("count").font(p.tabular(p.tag())).color(count_fg).nowrap()));
            }
            if let Some(ref wire) = self.on_pick {
                let action = wire(item.id);
                actions.push(action.clone());
                tab = tab.on_press(action);
            }
            strip = strip.child(tab.a11y_selected(on));
        }
        strip.on_focus_group_move_handler(move |state, mv, tx| {
            if let Some(action) = actions.get(mv.index) {
                action.call(state, tx);
                if let Some(key) = mv.key { tx.scroll_into_view(key); }
            }
        })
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
    fn short_tabs_still_have_a_full_hit_target() {
        for theme in DirectionTheme::ALL {
            let p = Paint::themed(theme, false, Density::Compact, 1.25);
            let mut rt = rune::Runtime::new(p, |p, _| {
                TabBar::new("tabs", vec![TabItem::new("all", "All")], "all").build(*p)
            }, (160., 40.), rune::Env::new(false, 1.25));
            rt.frame(0.);
            let [_, _, w, h] = rt.presented("tab-all").unwrap().0;
            assert!(w >= 24. && h >= 24., "{theme:?}: {w}×{h}");
        }
    }

    #[test]
    fn cycle_wraps_cleanly() {
        let ids = ["all", "unread", "starred"];
        assert_eq!(cycle_tab(&ids, "all", -1), "starred");
        assert_eq!(cycle_tab(&ids, "starred", 1), "all");
    }

    #[test]
    fn every_direction_marks_one_tab_and_answers_on_the_others() {
        let items = vec![TabItem::new("all", "All"), TabItem::new("open", "Open").count(4)];
        for theme in DirectionTheme::ALL {
            for dark in [false, true] {
                let p = Paint::themed(theme, dark, Density::Standard, 2.0);
                let strip = TabBar::new("tabs", items.clone(), "open").build(p);
                let tab = |key: &str| strip.children.iter().find(|c| c.key_ref() == Some(key)).unwrap();
                let swept = tab("tab-all").children.iter().any(|c| c.key_ref() == Some("curtain"));
                assert_eq!(swept, theme == DirectionTheme::Dither);
                let travels = strip.children.iter().any(|c| c.key_ref() == Some("tab-underlay"));
                assert!(travels != (tab("tab-open").vis.fill.a > 0.0), "{theme:?}: one mark, never two");
            }
        }
    }
}
