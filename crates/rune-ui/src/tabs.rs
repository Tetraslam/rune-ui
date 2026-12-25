//! Lightweight horizontal filter/view tab strip with tabular counts and direction-aware active indicator.

use rune::{Color, El, Icon, Shadow, Tx, TxHandler, el, icon, row, text};

use crate::color::mix_srgb;
use crate::ornament;
use crate::surface;
use crate::theme::{Paint, SurfaceStyle, TabStyle};

/// Room round the strip for a leaning slab and a hard offset shadow. A toolbar that wants the
/// first tab on its text rail pads its leading edge by the rail less this.
pub const STRIP_PAD: f32 = 3.0;

/// How far a tab's label stands in from the tab's own edge in this direction's tab idiom, so a
/// toolbar can put the first label (not the first pill) on its text rail.
pub fn lead_inset(p: Paint) -> f32 {
    tab_px(p.spec.idiom.tab)
}

fn tab_px(style: TabStyle) -> f32 {
    match style {
        TabStyle::Underline | TabStyle::Plain | TabStyle::Bracket => 0.0,
        TabStyle::Slab => 14.0,
        TabStyle::Folder => 11.0,
        _ => 9.0,
    }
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

type MoveWire = Box<dyn FnOnce(El, Vec<String>) -> El>;

/// Horizontal tab / filter bar suited for pane headers and list toolbars.
pub struct TabBar {
    on_move: Option<MoveWire>,
    key: String,
    items: Vec<TabItem>,
    active: String,
    on_pick: Option<Box<dyn Fn(String) -> TxHandler>>,
}

impl TabBar {
    pub fn new(key: impl Into<String>, items: Vec<TabItem>, active: impl Into<String>) -> Self {
        Self { key: key.into(), items, active: active.into(), on_pick: None, on_move: None }
    }

    pub fn on_pick<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        let f = std::rc::Rc::new(f);
        let moved = f.clone();
        self.on_move = Some(Box::new(move |strip, ids| {
            strip.focus_group().focus_group_axis(rune::FocusGroupAxis::Horizontal)
                .on_focus_group_move(move |s: &mut S, item, tx| {
                    if let Some(id) = ids.get(item.index) {
                        moved(s, id);
                        if let Some(key) = item.key { tx.scroll_into_view(key); }
                    }
                })
        }));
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
        let gap = match style {
            TabStyle::Folder => 0.0,
            TabStyle::Underline | TabStyle::Plain | TabStyle::Bracket => 14.0,
            _ => 3.0,
        };
        // Reserve both font weights: picking a tab must not move the other hit targets.
        let width_of = |item: &TabItem| {
            let label = if spec.type_voice.label_uppercase { item.label.to_uppercase() } else { item.label.clone() };
            let label = if style == TabStyle::Bracket { format!("[{label}]") } else { label };
            let measure = |font| rune::text::measure(&label, &[], font, None).0.ceil();
            let count = item
                .count
                .filter(|&n| n > 0)
                .map_or(0., |n| 5. + rune::text::measure(&n.to_string(), &[], p.tabular(p.tag()), None).0.ceil());
            measure(p.strong()).max(measure(p.row_title())) + count + 2. * tab_px(style) + if item.icon.is_some() { 18. } else { 0. }
        };
        // A strip wider than its room scrolls sideways under the wheel, fading at the edge it
        // runs past, instead of pushing its neighbours out of the toolbar. The padding leaves
        // room for a slab's lean and a hard shadow inside the scroll clip.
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

        if let Some(wire) = self.on_move {
            strip = wire(strip, self.items.iter().map(|t| t.id.clone()).collect())
                .focus_group_active(format!("tab-{}", self.active));
        }
        let mut actions = Vec::new();
        let mut left = STRIP_PAD;
        for item in self.items {
            let width = width_of(&item);
            let on = item.id == self.active;
            let quiet = (p.muted(), p.faint());
            let (fg, count_fg) = match (on, style) {
                (false, _) => quiet,
                (true, TabStyle::Invert | TabStyle::Slab) => (spec.primary_ink, spec.primary_ink.alpha(0.8)),
                (true, TabStyle::Gloss) => (spec.select_ink, spec.select_muted),
                (true, _) => (p.text(), p.muted()),
            };
            let px = tab_px(style);
            // A tab's own content changes in one frame: its label takes its weight and its count its
            // ink at once, so nothing is ever drawn twice or over its neighbour. Only the
            // indicator, where the direction moves one, travels.
            let mut tab = row()
                .key(format!("tab-{}", item.id))
                .role("tab")
                .a11y_selected(on)
                .w(width)
                .h(h)
                .px(px)
                .gap(5.0)
                .center_y()
                .keyboard_focus_only()
                .focusable(true)
                .focus_ring(crate::interact::ring(p).0, crate::interact::ring_offset(p, -1.0), crate::interact::ring(p).2)
                .instant_changes()
                .motion(rune::Spring::NONE);

            // One persistent sibling behind the whole strip, never a matched overlay.
            let plate = el().key("tab-underlay").absolute(left, STRIP_PAD).size(width, h);
            let plate = match (on, style) {
                (true, TabStyle::Pill) => p.corner(plate, radius).fill(surface::tint(p, 0.11, 0.07)),
                (true, TabStyle::Underline) if spec.sketch => plate.children(crate::sketch::underline(p, "tab-rule", spec.accent)),
                (true, TabStyle::Underline) => plate.absolute(left, STRIP_PAD + h - 2.).h(2.).fill(spec.accent),
                (true, TabStyle::Invert) => p.corner(plate, radius).fill(spec.primary_fill),
                (true, TabStyle::Folder) => {
                    // A raised index tab: lit on top and at the sides, open to the page below.
                    let (light, shade) = (spec.bevel_light, spec.bevel_dark);
                    plate
                        .fill(spec.bg_panel)
                        .box_shadow(Shadow { x: 1.0, y: 1.0, blur: 0.0, color: light, inset: true, ..Shadow::default() })
                        .box_shadow(Shadow { x: -1.0, blur: 0.0, color: shade, inset: true, ..Shadow::default() })
                        .border_sides([1.0, 1.0, 0.0, 1.0], spec.border_strong)
                }
                (true, TabStyle::Slab) => plate.fill(spec.primary_fill).slant(ornament::LEAN).box_shadow(Shadow {
                    x: 2.,
                    y: 2.,
                    color: spec.shadow_color,
                    ..Shadow::default()
                }),
                (true, TabStyle::Gloss) => {
                    let fill = spec.select_fill;
                    p.corner(plate, h / 2.0)
                        .fill(fill)
                        .gradient(mix_srgb(fill, Color::WHITE, 0.28), mix_srgb(fill, Color::BLACK, 0.12))
                        .box_shadow(Shadow { y: 1.0, color: Color::WHITE.alpha(0.35), inset: true, ..Shadow::default() })
                        .box_shadow(Shadow { y: 1.0, blur: 2.0, color: spec.shadow_color.alpha(0.25), ..Shadow::default() })
                }
                (true, TabStyle::Boxed) => {
                    let hard = spec.surface_style == SurfaceStyle::HardOffset;
                    let boxed = p
                        .corner(plate, radius)
                        .fill(if hard { spec.primary_fill } else { spec.select_fill })
                        .border(spec.border_width.max(1.0), spec.border_strong);
                    if hard {
                        boxed.box_shadow(Shadow { x: 2.0, y: 2.0, blur: 0.0, color: spec.shadow_color, ..Shadow::default() })
                    } else {
                        boxed
                    }
                }
                _ => plate,
            };
            left += width + gap;
            if on && !matches!(style, TabStyle::Plain | TabStyle::Bracket) {
                strip = strip.child(crate::motion::underlay(plate, p));
            }
            tab = match (on, style) {
                (false, TabStyle::Folder) => tab.border_sides([0.0, 0.0, 1.0, 0.0], spec.border_strong),
                (false, TabStyle::Gloss) => p.corner(tab, h / 2.0).hover_fill(p.k.c.hover),
                (false, TabStyle::Pill | TabStyle::Invert | TabStyle::Boxed) => p.corner(tab, radius).hover_fill(p.k.c.hover),
                _ => tab,
            };
            let fg = if on && style == TabStyle::Boxed && spec.surface_style == SurfaceStyle::HardOffset { spec.primary_ink } else { fg };
            // A count in a filled tab is the tab's own ink a step back, never the page's grey.
            let filled = matches!(style, TabStyle::Invert | TabStyle::Slab | TabStyle::Gloss)
                || style == TabStyle::Boxed && spec.surface_style == SurfaceStyle::HardOffset;
            let count_fg = if on && filled { fg.alpha(0.82) } else { count_fg };

            if let Some(glyph) = item.icon {
                tab = tab.child(icon(glyph, 13.0).color(fg).a11y_hidden());
            }
            let cased = if spec.type_voice.label_uppercase { item.label.to_uppercase() } else { item.label };
            let lbl = match (style, on) {
                (TabStyle::Bracket, true) => format!("[{cased}]"),
                (TabStyle::Bracket, false) => format!(" {cased} "),
                _ => cased,
            };
            // Unselected tabs take the hover in their ink where the idiom has no fill to tint.
            let mut label = text(lbl).key("label").font(if on { p.strong() } else { p.row_title() }).color(fg).nowrap();
            if !on && matches!(style, TabStyle::Underline | TabStyle::Plain | TabStyle::Bracket | TabStyle::Slab | TabStyle::Folder) {
                tab = tab.hover_group();
                label = label.group_color(p.text());
            }
            tab = tab.child(label);
            if let Some(n) = item.count.filter(|&n| n > 0) {
                tab = tab.child(text(n.to_string()).key("count").font(p.tabular(p.tag())).color(count_fg).nowrap());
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
    fn cycle_wraps_cleanly() {
        let ids = ["all", "unread", "starred"];
        assert_eq!(cycle_tab(&ids, "all", -1), "starred");
        assert_eq!(cycle_tab(&ids, "starred", 1), "all");
    }

    #[test]
    fn tab_bar_builds_in_every_surface_style() {
        let items = vec![TabItem::new("all", "All"), TabItem::new("open", "Open").count(4)];
        for theme in [DirectionTheme::WarmPaper, DirectionTheme::Neobrutalism, DirectionTheme::SwissTypographic, DirectionTheme::RetroWin95]
        {
            let p = Paint::themed(theme, false, Density::Standard, 2.0);
            let _ = TabBar::new("tabs", items.clone(), "open").build(p);
        }
    }
}
