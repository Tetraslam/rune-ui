//! Lightweight horizontal filter/view tab strip with tabular counts and direction-aware active indicator.

use rune::{Color, El, Icon, Shadow, Tx, TxHandler, el, icon, row, text};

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
        let gap = match style {
            TabStyle::Folder => 0.0,
            TabStyle::Underline | TabStyle::Plain | TabStyle::Bracket => 14.0,
            _ => 3.0,
        };
        // Reserve both font weights: picking a tab must not move the other hit targets.
        let width_of = |item: &TabItem| {
            let label = if spec.type_voice.label_uppercase { item.label.to_uppercase() } else { item.label.clone() };
            let label = if style == TabStyle::Bracket { format!("[{label}]") } else { label };
            let measure = |font| crate::fonts::measure_cached(font, &label).ceil();
            let count = item
                .count
                .filter(|&n| n > 0)
                .map_or(0., |n| 5. + crate::fonts::measure_cached(p.tabular(p.tag()), &n.to_string()).ceil());
            let icon = if item.icon.is_some() { 18. } else { 0. };
            (measure(p.strong()).max(measure(p.row_title())) + count + 2. * tab_px(style) + icon).max(24.)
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

        let mut actions = Vec::new();
        let mut left = STRIP_PAD;
        for item in self.items {
            let width = width_of(&item);
            let on = item.id == self.active;
            let quiet = (p.muted(), p.muted());
            let (fg, count_fg) = match (on, style) {
                (false, _) => quiet,
                (true, _) if p.theme == crate::DirectionTheme::EvangelionNerv && !p.dark() => (Color::WHITE, Color::WHITE),
                (true, _) if p.theme == crate::DirectionTheme::RisographZine => {
                    let ink = if p.dark() { spec.bg_panel } else { Color::WHITE };
                    (ink, ink)
                }
                (true, TabStyle::Invert | TabStyle::Slab) => (spec.primary_ink, spec.primary_ink),
                (true, TabStyle::Boxed) if spec.surface_style == SurfaceStyle::HardOffset => (spec.primary_ink, spec.primary_ink),
                (true, TabStyle::Boxed) => (spec.select_ink, spec.select_muted),
                (true, TabStyle::Gloss) => (Color::WHITE, Color::WHITE),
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
                .instant_changes()
                .motion(rune::Spring::NONE);

            if style == TabStyle::Folder {
                // Lift the painted cap, never the hit target. Both joints stay mounted
                // when a pick transfers the unbroken page edge to its neighbour.
                let cap = el().key("folder-cap").pin(Some(0.), Some(-2.), Some(0.), Some(0.)).inert().a11y_hidden();
                let cap = if on {
                    cap.fill(spec.bg_panel)
                        .box_shadow(Shadow { x: 1., y: 1., color: spec.bevel_light, inset: true, ..Shadow::default() })
                        .box_shadow(Shadow { x: -1., color: spec.bevel_dark, inset: true, ..Shadow::default() })
                        .border_sides([1., 1., 0., 1.], spec.border_strong)
                } else { cap };
                let seam = el().key("tab-seam").pin(Some(0.), None, Some(0.), Some(-1.)).h(1.)
                    .fill(if on { spec.bg_panel } else { spec.border_strong }).inert().a11y_hidden();
                tab = tab.child(cap).child(seam);
            }
            tab = crate::interact::focus_ring(tab, p, -1.);

            // Knockout ink and its ground must arrive together, even during a reversal.
            // Only low-contrast indicators travel under neighbouring labels.
            let fixed = matches!(style, TabStyle::Invert | TabStyle::Slab | TabStyle::Gloss | TabStyle::Boxed)
                || style == TabStyle::Folder;
            let dress = |plate: El| match (on, style) {
                (true, TabStyle::Pill) if p.theme == crate::DirectionTheme::WarmPaper =>
                    plate.fill(spec.select_fill).border_sides([0., 0., 0., 2.], spec.accent),
                (true, TabStyle::Pill) if p.theme == crate::DirectionTheme::BraunFunctionalism =>
                    p.corner(plate, radius).fill(spec.select_fill).border_sides([0., 0., 2., 0.], spec.accent),
                (true, TabStyle::Underline) if p.theme == crate::DirectionTheme::TufteDataInk =>
                    plate.absolute(left, STRIP_PAD + h - p.hair).h(p.hair).fill(spec.accent),
                // Full signal orange is for marks; white text needs a deeper plate.
                (true, TabStyle::Invert) if p.theme == crate::DirectionTheme::EvangelionNerv && !p.dark() =>
                    plate.fill(crate::color::srgb(0xc93f00)),
                (true, TabStyle::Invert) if p.theme == crate::DirectionTheme::RisographZine =>
                    plate.fill(crate::color::srgb(if p.dark() { 0x36d6e7 } else { 0x2d1678 }))
                        .box_shadow(Shadow { x: 1.2, y: 1.2, color: spec.accent, ..Shadow::default() }),
                (true, TabStyle::Pill) => p.corner(plate, radius).fill(surface::tint(p, 0.11, 0.07)),
                (true, TabStyle::Underline) if spec.sketch => plate.children(crate::sketch::underline(p, "tab-rule", spec.accent)),
                (true, TabStyle::Underline) => plate.absolute(left, STRIP_PAD + h - 2.).h(2.).fill(spec.accent),
                (true, TabStyle::Invert) => p.corner(plate, radius).fill(spec.primary_fill),
                (true, TabStyle::Slab) => plate.fill(spec.primary_fill).slant(ornament::LEAN).box_shadow(Shadow {
                    x: 2.,
                    y: 2.,
                    color: spec.shadow_color,
                    ..Shadow::default()
                }),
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
            // Keep multi-layer plates mounted. Knockout text and the entire stack
            // switch together, with no one-frame remount of a child reflection.
            let layered = style == TabStyle::Gloss || (style == TabStyle::Invert && p.theme == crate::DirectionTheme::UkiyoeWoodblock);
            if layered {
                let plate = el().key("tab-face").absolute(0., 0.).w_full().h_full().inert().a11y_hidden();
                let plate = if style == TabStyle::Gloss {
                    surface::aqua_gel(plate, p, h / 2.).clip_rounded(h / 2.)
                } else {
                    plate.fill(spec.primary_fill).border(1.5, spec.border_strong)
                        .child(el().key("cartouche").pin(Some(2.5), Some(2.5), Some(2.5), Some(2.5))
                            .border(p.hair, spec.primary_ink).inert().a11y_hidden())
                };
                if on {
                    // The label's own ground must also carry the knockout contrast.
                    tab = if style == TabStyle::Gloss { tab.radius(h / 2.).fill(surface::sapphire(p)) }
                        else { tab.fill(spec.primary_fill) };
                }
                tab = tab.child(plate.layer_opacity(f32::from(on)).instant_changes());
            } else if on && fixed {
                tab = dress(tab);
            } else if on && !matches!(style, TabStyle::Plain | TabStyle::Bracket) {
                let plate = el().key("tab-underlay").absolute(left, STRIP_PAD).size(width, h);
                strip = strip.child(crate::motion::underlay(dress(plate), p));
            }
            left += width + gap;
            tab = match (on, style) {
                (false, TabStyle::Gloss) => p.corner(tab, h / 2.0).hover_fill(p.k.c.hover),
                (false, TabStyle::Pill | TabStyle::Invert | TabStyle::Boxed) => p.corner(tab, radius).hover_fill(p.k.c.hover),
                _ => tab,
            };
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
            if !on && matches!(style, TabStyle::Underline | TabStyle::Plain | TabStyle::Bracket | TabStyle::Slab) {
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
        for theme in [DirectionTheme::SwissTypographic, DirectionTheme::TufteDataInk] {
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
    #[ignore = "requires headless GPU rasterization"]
    fn folder_focus_is_one_device_pixel_on_one_off() -> Result<(), String> {
        use rune::{App, AppSpec, col, tooling::HeadlessStepperConfig};
        let spec = AppSpec {
            fonts: crate::fonts::FONTS,
            families: crate::fonts::FAMILIES,
            ..AppSpec::new("Folder proof", (1280., 800.), || (), |_, _| {
                let p = Paint::themed(DirectionTheme::RetroWin95, false, Density::Standard, 2.);
                let tabs = TabBar::new("folders", vec![
                    TabItem::new("general", "General"),
                    TabItem::new("archive", "Archiving"),
                    TabItem::new("rules", "Rules"),
                ], "general").build(p);
                let field = surface::control_field(row().h(28.).center_y().px(8.), p, 0., false)
                    .child(text("Personal folders").font(p.row_title()).color(p.text()));
                let list = col().padding(8.).gap(4.).children(["Inbox", "Drafts", "Sent", "Archive"]
                    .map(|name| text(name).font(p.row_title()).color(p.text())));
                col().size(1280., 800.).fill(p.spec.bg_panel).center().child(
                    col().w(410.).child(tabs).child(col().padding(12.).gap(8.)
                        .child(field).child(surface::well(list, p).h(160.))
                        .child(crate::Button::new("Apply").key("apply").build(p))))
            })
        };
        let mut gpu = App::new(spec).headless_stepper(HeadlessStepperConfig::default().size(1280., 800.).scale(2.))?;
        gpu.step_frames(2)?;
        gpu.runtime_mut().update(|_, tx| tx.focus("tab-general", true));
        gpu.step_frames(12)?;
        let [x, y, _, h] = gpu.runtime().presented("tab-general").unwrap().0;
        let frame = gpu.read_rgba_buffer()?;
        let pixels = rune::FramePixels { width: 2560, height: 1600, scale: 2., rgba: frame.bytes.into() };
        if let Some(dir) = std::env::var_os("RUNE_MATERIAL_PROOFS") {
            std::fs::write(std::path::PathBuf::from(dir).join("folder.png"), pixels.to_png().unwrap()).unwrap();
        }
        let start = ((2. * y).round() as usize + 10) * 2560 + (2. * x).round() as usize + 20;
        let dots: Vec<_> = (start..start + 32).map(|i| pixels.rgba[4 * i]).collect();
        assert!(dots.windows(2).all(|w| w[0].abs_diff(w[1]) > 100), "{dots:?} at {x},{y}");
        let seam = (2. * (y + h)).round() as usize * 2560 + (2. * x).round() as usize + 20;
        assert!((seam..seam + 32).all(|i| pixels.rgba[4 * i] == 192));
        gpu.finish()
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
