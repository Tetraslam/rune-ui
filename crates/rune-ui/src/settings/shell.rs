//! The settings window shell: a resizable, collapsible sidebar (`>= 800` pt) or a compact top
//! navigation bar (`< 800` pt) beside or above the content pane, with a header and a fading
//! scroll body. [`ShellStyle`] picks the frame: a floating panel, a flush hairline or a floating
//! sidebar island.
//!
//! At rest the header and the body are one sheet. Once the body scrolls, a hairline fades in
//! along the header's foot and the rows dissolve just under it, so the header reads as a pane of
//! its own over the moving page; scrolled back to the top, both are gone again. The body's
//! overlay scroll bar shows only while it scrolls or the pointer comes to its edge. All of it
//! rides the scroll through live values, so scrolling never rebuilds the view.

use std::rc::Rc;

use rune::{El, Live, ScrollFade, ScrollPos, ScrollSpec, Transition, col, el, row, text};

use super::nav::TAB_GAP;
use super::shell_style::{self, ISLAND_CLEAR, ISLAND_INSET, ShellStyle};
use super::sidebar::{self, Access, FADE_FLOOR, SidebarState, TRAFFIC_LIGHTS_END};
use crate::color::mix_srgb;
use crate::material::{self, Print, Texture};
use crate::ornament;
use crate::DirectionTheme;
use crate::surface::{self, SurfaceLevel};
use crate::theme::{HEADER_H, HeaderStyle, PANEL_INSET, PANEL_RADIUS, Paint, SurfaceStyle};

/// How far a pane body's content dissolves under the header (top) and at the panel's foot, each
/// only while content is hidden past that edge.
const SCROLL_FADE: (f32, f32) = (20.0, 28.0);
/// The gap between the header and a pane's first section at rest.
const REST_TOP: f32 = 4.0;
/// Where the compact top bar's tools may start: 12 points past the zoom button.
const TOOLS_START: f32 = TRAFFIC_LIGHTS_END + 12.0;
/// The compact top bar's tool row, centred on the traffic lights' line (the pane header's
/// centre line in the full layout).
const TOOLS_H: f32 = 32.0;
const TOOLS_TOP: f32 = PANEL_INSET + (HEADER_H - TOOLS_H) / 2.0;
/// How far the compact nav strip fades an edge with tabs scrolled under it.
const NAV_FADE: f32 = 24.0;

const _: () = assert!(TOOLS_TOP + TOOLS_H / 2.0 == PANEL_INSET + HEADER_H / 2.0, "tools sit on the lights' line");
/// Where the sidebar's content starts by default: under its header, which holds the traffic
/// lights and the toggle on the pane header's centre line.
const SIDEBAR_TOP: f32 = PANEL_INSET + HEADER_H + 8.0;

type Controls = Box<dyn FnOnce(Paint, ShellStyle, bool) -> Vec<El>>;

/// The window: a sidebar of navigation beside the content pane (`>= 800` pt), or a compact
/// horizontal top bar above the full-width pane (`< 800` pt), framed in a [`ShellStyle`].
pub struct SettingsShell {
    title: String,
    head: Vec<El>,
    compact_head: Vec<El>,
    nav: Vec<El>,
    foot: Vec<El>,
    compact_foot: Vec<El>,
    actions: Vec<El>,
    body: El,
    bottom_dock: Option<El>,
    top: Option<f32>,
    scroll_y: f32,
    sidebar: Option<SidebarState>,
    controls: Option<Controls>,
    style: ShellStyle,
    fill_body: bool,
    header: Option<bool>,
    toggle: bool,
    status: Option<String>,
}

impl SettingsShell {
    pub fn new(title: impl Into<String>, body: El) -> Self {
        Self {
            title: title.into(),
            head: Vec::new(),
            compact_head: Vec::new(),
            nav: Vec::new(),
            foot: Vec::new(),
            compact_foot: Vec::new(),
            actions: Vec::new(),
            body,
            bottom_dock: None,
            top: None,
            scroll_y: 0.0,
            sidebar: None,
            controls: None,
            style: ShellStyle::default(),
            fill_body: false,
            header: Some(true),
            toggle: true,
            status: None,
        }
    }

    /// A persistent full-width sibling below both navigation and content, over the same
    /// window light and paper as the rest of the shell. The dock supplies its own height.
    pub fn bottom_dock(mut self, dock: El) -> Self {
        self.bottom_dock = Some(dock);
        self
    }

    /// Gives the body the full panel width and height without the centered settings scroll column
    /// (for split panes, virtualized lists, editors, and galleries).
    pub fn fill_body(mut self, fill: bool) -> Self {
        self.fill_body = fill;
        self
    }

    /// Whether the pane carries a header with its title. A workspace whose sidebar already says
    /// where you are does not need one: the content's own toolbar leads.
    pub fn header(mut self, show: bool) -> Self {
        self.header = Some(show);
        self
    }

    /// Leaves the header to the direction: drawn where it is part of the idiom (a 1995 caption
    /// bar, a System 7 pinstripe, a sign band, a masthead), absent where it would only repeat
    /// the sidebar.
    pub fn header_idiomatic(mut self) -> Self {
        self.header = None;
        self
    }

    /// What the window holds, in a line ("23 messages, 3 unread"). It is drawn only where the
    /// direction's windows have a place for it: the sunken status bar at the foot of a 1995
    /// window, the info line under a System 7 title. Everywhere else the content says it.
    pub fn status(mut self, line: impl Into<String>) -> Self {
        self.status = Some(line.into());
        self
    }

    /// Whether the sidebar shows its floating collapse toggle. Off, the sidebar still resizes
    /// and collapses from the app's own shortcut.
    pub fn sidebar_toggle(mut self, show: bool) -> Self {
        self.toggle = show;
        self
    }

    /// How the window frames its sidebar and content ([`ShellStyle::FloatingPanel`] by
    /// default). Give [`NavItem::shell`](super::NavItem::shell) the same style.
    pub fn style(mut self, style: ShellStyle) -> Self {
        self.style = style;
        self
    }

    /// Content at the sidebar's top, above the navigation (an app name, a search row).
    pub fn head(mut self, el: El) -> Self {
        self.head.push(el);
        self
    }

    /// Compact top-bar head controls shown beside traffic lights when `< 800` pt wide.
    pub fn compact_head(mut self, el: El) -> Self {
        self.compact_head.push(el);
        self
    }

    /// Navigation items and group labels, top to bottom (or left to right when compact).
    pub fn nav(mut self, items: impl IntoIterator<Item = El>) -> Self {
        self.nav.extend(items);
        self
    }

    /// Content at the sidebar's foot (appearance switches, version).
    pub fn foot(mut self, el: El) -> Self {
        self.foot.push(el);
        self
    }

    /// Compact top-bar trailing controls shown on the right when `< 800` pt wide.
    pub fn compact_foot(mut self, el: El) -> Self {
        self.compact_foot.push(el);
        self
    }

    /// Controls at the pane header's end, on the control rail.
    pub fn action(mut self, el: El) -> Self {
        self.actions.push(el);
        self
    }

    /// Where the pane body starts scrolled, in points, so the header's hairline is right on the
    /// first frame (a restored pane, a snapshot). Optional: from then on the shell follows the
    /// body's own scroll.
    pub fn scroll_y(mut self, y: f32) -> Self {
        self.scroll_y = if y.is_finite() { y.max(0.0) } else { 0.0 };
        self
    }

    /// Where the sidebar's content starts: by default under its 48-point header, which holds
    /// the macOS traffic lights and the sidebar toggle.
    pub fn sidebar_top(mut self, top: f32) -> Self {
        self.top = Some(top);
        self
    }

    /// A live sidebar: `state`'s width and openness, a drag handle in the seam beside the panel,
    /// and a floating toggle. `access` finds the state in the app's.
    pub fn sidebar<S: 'static>(
        mut self,
        state: &SidebarState,
        access: impl Fn(&mut S) -> &mut SidebarState + 'static,
    ) -> Self {
        let state = *state;
        let access: Access<S> = Rc::new(access);
        self.sidebar = Some(state);
        self.controls = Some(Box::new(move |p: Paint, style: ShellStyle, toggle: bool| {
            let state = state.fitted(p, style);
            let mut controls = Vec::new();
            if state.open {
                controls.push(sidebar::resize_handle(p, state, style, Rc::clone(&access)));
            }
            if toggle {
                controls.push(sidebar::toggle(p, state, style, access));
            }
            controls
        }));
        self
    }

    pub fn build(self, p: Paint) -> El {
        if p.layout.compact_nav { self.build_compact(p) } else { self.build_desktop(p) }
    }

    fn build_compact(self, p: Paint) -> El {
        let m = p.m;
        let style = self.style;
        let island = style == ShellStyle::FloatingSidebar;
        // The bar's content edge: the window's inset, or the island's own padding inside it.
        let edge = if island { ISLAND_INSET } else { PANEL_INSET };
        let lead_x = if island { ISLAND_INSET + edge } else { edge };
        let lead_pad = if self.top.is_some() { m.card_edge() } else { TOOLS_START - lead_x };
        let has_tools = !self.compact_head.is_empty() || !self.compact_foot.is_empty();
        // The tools sit on the lights' line whatever frames them.
        let tools_top = TOOLS_TOP - (lead_x - edge);
        // Both rows share the pane's edges: the tools end on its right edge, and the first
        // tab's pill starts on its left edge.
        let framed = style != ShellStyle::FloatingPanel;
        let mut topbar = col()
            .window_drag()
            .key(if framed { "topbar-rows" } else { "topbar" })
            .w_full()
            .pt(if has_tools { tools_top } else { edge })
            .pb(edge)
            .px(edge)
            .gap(edge);
        if has_tools {
            topbar = topbar.child(
                row()
                    .key("topbar-tools")
                    .w_full()
                    .h(TOOLS_H)
                    .pl(lead_pad)
                    .gap(8.0)
                    .center_y()
                    .children(self.compact_head)
                    .child(el().key("topbar-spacer").grow(1.0).min_w(0.0))
                    .children(self.compact_foot),
            );
        }
        // Tabs scroll sideways under the wheel or trackpad when the window is too narrow for
        // all of them; an edge fades only while tabs are hidden past it.
        let nav_strip = row()
            .key("nav")
            .role("list")
            .w_full()
            .h(m.row_h_compact)
            .gap(TAB_GAP)
            .center_y()
            .scroll_x()
            .scroll_x_wheel(true)
            .scroll_edge_fade(if crate::surface::edge_fade(p) == ScrollFade::strength(0.0) { 0.0 } else { NAV_FADE })
            .scroll_margin(NAV_FADE)
            .focus_group()
            .focus_follows()
            .children(self.nav);
        topbar = topbar.child(nav_strip);
        let bar = match style {
            ShellStyle::FloatingPanel if p.theme == DirectionTheme::RetroClassicMac => topbar.fill(p.spec.bg_sidebar),
            ShellStyle::FloatingPanel => topbar,
            ShellStyle::FlushHairline => {
                col().w_full().fill(style.sidebar_ground(p)).child(topbar).child(shell_style::bar_rule(p))
            }
            ShellStyle::FloatingSidebar => col()
                .w_full()
                .pt(ISLAND_INSET)
                .px(ISLAND_INSET)
                .child(shell_style::island(p, "island").w_full().child(topbar)),
        };
        let bar = if framed { bar.key("topbar").window_drag() } else { bar }.role("navigation");
        let rule = Live::new(if self.fill_body { 1.0 } else { surface::scroll_rule_opacity(self.scroll_y) });
        let pane = match style {
            ShellStyle::FloatingPanel => panel(p).mx(PANEL_INSET).mb(PANEL_INSET),
            _ => bleed(p, style, self.bottom_dock.is_some()).pl(style.content_pl()),
        };
        let body_el = if self.fill_body {
            col().key("body").grow(1.0).shrink().min_w(0.0).min_h(0.0).child(self.body)
        } else {
            pane_body(p, "body", self.body, Some(rule.clone()))
        };
        let (caption, heading) = split_header(p, self.header, &self.title, self.actions, 0., &rule, self.fill_body);
        let pane = pane.children(surface::sheet_print(p)).children(heading)
            .child(body_el);
        cut(col(), p)
            .key("window")
            .role("window")
            .fill(style.ground(p))
            .hover_motion_within(crate::interact::hover_curves(p).0, crate::interact::hover_curves(p).1)
            .children(ornament::backdrop(p))
            .children(caption)
            .child(bar)
            .child(pane)
            .children(self.bottom_dock)
    }

    fn build_desktop(self, p: Paint) -> El {
        let m = p.m;
        let style = self.style;
        let island = style == ShellStyle::FloatingSidebar;
        let state = self.sidebar.unwrap_or_else(|| SidebarState::new(m.sidebar_w)).fitted(p, style);
        let (open, w) = (state.open, state.width);
        let top = self.top.unwrap_or(SIDEBAR_TOP);
        let (pl, pr) = style.sidebar_px(p);
        // An island travels its shadow's reach past the window's edge, so none of it lingers.
        let gone = if island { -(w + ISLAND_CLEAR) } else { -w };
        let mut inner = col()
            .key("sidebar-inner")
            // Pinned to the sidebar's end edge: it slides out as the sidebar narrows.
            .absolute(if open { 0.0 } else { gone }, 0.0)
            .w(w)
            .h_full()
            .pl(pl)
            .pr(pr)
            // The foot ends level with the panel's own inner rhythm, clear of the window's edge.
            .pb(style.sidebar_pb())
            .opacity(if open { 1.0 } else { FADE_FLOOR })
            .opacity_motion(sidebar::spring(p));
        match style {
            ShellStyle::FloatingPanel => {}
            ShellStyle::FlushHairline => {
                // The flush sidebar is a surface of its own: it carries the ground's print, quietened.
                if let Some(print) = material::overlay(p.spec.material.sidebar, p.hair, 0.0) {
                    inner = inner.child(print);
                }
                inner = inner.child(shell_style::hairline(p, w));
            }
            ShellStyle::FloatingSidebar => inner = inner.child(shell_style::island_frame(p)),
        }
        let inner = inner
            // The traffic lights and the toggle's slot, on the pane header's centre line.
            .child(el().key("sidebar-header").w_full().h(top).window_drag())
            .children(self.head.into_iter().enumerate().map(|(i, head)| {
                if i == 0 && p.theme == DirectionTheme::UkiyoeWoodblock && !p.dark() {
                    head.fill(p.spec.bg_card).border(1., p.text())
                        .box_shadow(rune::Shadow { spread: 2., inset: true, color: p.spec.bg_window, ..Default::default() })
                } else { head }
            }))
            .child(col().key("nav").role("list").focus_group().focus_follows().children(self.nav))
            .child(el().key("spacer").grow(1.0))
            .children(self.foot);
        // The sidebar's width moves the pane's edge; its contents keep their width.
        let mut sidebar = el()
            .key("sidebar")
            .role("navigation")
            .w(if open { w } else { 0.0 })
            .h_full()
            .motion(sidebar::spring(p));
        // The island casts its shadow past its slot; the others clip at their edge.
        if !island {
            sidebar = sidebar.clip_soft(0.0);
        }
        if let (ShellStyle::FlushHairline, Some(fill)) = (style, style.sidebar_fill(p)) {
            sidebar = sidebar.fill(fill);
        }
        // Beside a floating panel the sidebar's copy sits on the window ground itself: a veil of
        // the ground colour quietens the print behind it and leaves the gutters at full strength.
        if style == ShellStyle::FloatingPanel && !p.spec.material.ground.is_none() {
            let m = p.spec.material;
            let shown = if m.ground.strength > 0.0 { m.sidebar.strength / m.ground.strength } else { 1.0 };
            if shown < 0.999 {
                sidebar = sidebar.child(
                    el().key("sidebar-veil")
                        .absolute(0.0, 0.0)
                        .w_full()
                        .h_full()
                        .fill(p.spec.bg_window.alpha((1.0 - shown).clamp(0.0, 1.0)))
                        .inert()
                        .a11y_hidden(),
                );
            }
        }
        let sidebar = sidebar.child(inner);
        let clearance = if self.controls.is_some() { sidebar::title_clearance(p, open, style) } else { 0.0 };
        let rule = Live::new(if self.fill_body { 1.0 } else { surface::scroll_rule_opacity(self.scroll_y) });
        // Tiles float on the window ground itself: the pane is an unpainted frame one gutter in
        // on every side, whatever the shell, so every gap round a tile is the same.
        let tiles = self.fill_body && p.spec.tiled_panes;
        let pane = match style {
            _ if tiles => col()
                .key("panel")
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .min_h(0.0)
                .pl(if style == ShellStyle::FloatingPanel { PANEL_INSET } else { style.tile_pl() })
                .pt(PANEL_INSET)
                .pr(PANEL_INSET)
                .pb(PANEL_INSET),
            ShellStyle::FloatingPanel => panel(p).ml(PANEL_INSET).mt(PANEL_INSET).mr(PANEL_INSET).mb(PANEL_INSET),
            _ => bleed(p, style, self.bottom_dock.is_some()).pt(PANEL_INSET).pl(style.content_pl()),
        };
        let body_el = if self.fill_body {
            col().key("body").grow(1.0).shrink().min_w(0.0).min_h(0.0).child(self.body)
        } else {
            pane_body(p, "body", self.body, Some(rule.clone()))
        };
        let clearance = if self.toggle { clearance } else { 0.0 };
        let status = self.status.filter(|_| is_caption(p) && shows_header(p, self.header));
        let striped = p.spec.idiom.header == HeaderStyle::Striped;
        let (caption, heading) = split_header(p, self.header, &self.title, self.actions, clearance, &rule, self.fill_body);
        // A floating panel's frame continues behind the caption. Its contents
        // start below it, on the same rail as the sidebar.
        let pane = if caption.is_some() && style == ShellStyle::FloatingPanel {
            pane.mt(PANEL_INSET - CAPTION_H).pt(CAPTION_H)
        } else { pane };
        let pane = pane.motion(sidebar::spring(p)).children(surface::sheet_print(p)).children(heading)
            .children(status.clone().filter(|_| striped).map(|line| info_line(p, &line)))
            .child(body_el)
            .children(status.filter(|_| !striped).map(|line| status_bar(p, &line)));
        let toggle = self.toggle;
        let controls = self.controls.map(|controls| controls(p, style, toggle)).unwrap_or_default();
        let stacked = caption.is_some() || self.bottom_dock.is_some();
        let window = cut(if stacked { col() } else { row() }, p)
            .key("window")
            .role("window")
            .fill(style.ground(p))
            .w_full()
            .h_full()
            .hover_motion_within(crate::interact::hover_curves(p).0, crate::interact::hover_curves(p).1)
            .children(ornament::backdrop(p));
        let window = if stacked {
            let workspace = row().key("workspace").w_full().grow(1.).shrink().min_h(0.).child(sidebar).child(pane);
            if let Some(bar) = caption {
                return window.child(bar.paint_order(1)).child(workspace.children(controls)).children(self.bottom_dock);
            }
            window.child(workspace).children(self.bottom_dock)
        } else {
            window.child(sidebar).child(pane)
        };
        window
            // The empty inset above the pane moves the window, as a titlebar does.
            .child(el().key("drag-inset").absolute(0.0, 0.0).w_full().h(PANEL_INSET).window_drag())
            .children(controls)
    }
}

/// A window in a direction that cuts lands every change inside it in the frame it happens:
/// nothing fades in, nothing slides. (Rune's default for a mounted element is a 0.3 s fade,
/// which is exactly the later decade these directions are not from.)
fn cut(window: El, p: Paint) -> El {
    if p.spec.motion == crate::theme::MotionProfile::Instant { window.instant_changes() } else { window }
}

/// The info line under a System 7 title: what the window holds, centred, over a rule.
fn info_line(p: Paint, line: &str) -> El {
    row()
        .key("info-line")
        .w_full()
        .h(20.0)
        .center()
        .border_sides([0.0, 0.0, 1.0, 0.0], p.spec.border_strong)
        .child(text(line.to_owned()).key("info").w_full().align(rune::Align::Center).font(p.meta()).color(p.text()).truncate())
}

/// The status bar at the foot of a 1995 window: one sunken cell that runs the window's width.
fn status_bar(p: Paint, line: &str) -> El {
    let cell = row().key("status-cell").grow(1.0).h(20.0).px(6.0).center_y();
    let cell = if p.spec.surface_style == SurfaceStyle::BevelClassic {
        let edge = |d: f32, color| rune::Shadow { x: d, y: d, blur: 0.0, color, inset: true, ..rune::Shadow::default() };
        cell.box_shadow(edge(1.0, p.spec.bevel_dark)).box_shadow(edge(-1.0, p.spec.bevel_light))
    } else {
        cell.border_sides([1.0, 0.0, 0.0, 0.0], p.spec.border_strong)
    };
    row()
        .key("status-bar")
        .w_full()
        // On the wells' own rails: a gutter in from each side and up from the window's foot.
        .px(PANEL_INSET)
        .pb(PANEL_INSET)
        .child(cell.child(text(line.to_owned()).key("status").w_full().font(p.meta()).color(p.text()).truncate()))
}

/// Whether the pane header is drawn: as asked, or (left to the direction) only where the
/// header is one of the direction's own structures.
fn shows_header(p: Paint, asked: Option<bool>) -> bool {
    asked.unwrap_or(is_caption(p))
}

/// Whether the direction's header is an operating system's caption bar: the one header that
/// belongs on every window, and that stands a caption's height, not a toolbar's.
fn is_caption(p: Paint) -> bool {
    matches!(p.spec.idiom.header, HeaderStyle::TitleBar | HeaderStyle::Striped)
}

/// A caption bar's height.
const CAPTION_H: f32 = 28.0;

/// How tall the pane header stands in this direction.
pub fn header_height(p: Paint) -> f32 {
    if is_caption(p) { CAPTION_H } else { p.m.header_h }
}

fn printed_window(p: Paint) -> bool {
    let m = p.spec.material;
    p.spec.atmosphere != crate::theme::Atmosphere::None || m.backdrop.is_some() || m.glow.is_some() || !m.ground.is_none()
}

#[cfg(test)]
mod dock_tests {
    use super::*;
    use crate::theme::{Density, DirectionTheme};
    use rune::{App, AppSpec, Cx, Env};

    #[test]
    fn mac_caption_centres_the_title_between_live_window_boxes() {
        for compact in [false, true] {
            let mut p = Paint::themed(DirectionTheme::RetroClassicMac, false, Density::Standard, 2.);
            p.layout.compact_nav = compact;
            let mut rt = rune::Runtime::new(p, |p, _| {
                SettingsShell::new("Inbox", col().w_full()).header_idiomatic().fill_body(true)
                    .action(el().size(48., 24.)).build(*p)
            }, (960., 640.), Env::new(false, 2.));
            rt.frame(0.);
            assert_eq!(rt.presented("pane-header").unwrap().0, [0., 0., 960., CAPTION_H]);
            let [x, _, w, _] = rt.presented("title-knockout").unwrap().0;
            assert!((x + w * 0.5 - 480.).abs() < 1.);
            for (label, left) in [("Close", 6.), ("Maximize or restore", 930.)] {
                assert_eq!(rt.presented(label).unwrap().0, [left, 2., 24., 24.]);
                assert!(rt.find(label).is_some());
            }
        }
    }

    #[test]
    fn classic_caption_spans_navigation_and_content() {
        for compact in [false, true] {
            let mut p = Paint::themed(DirectionTheme::RetroWin95, false, Density::Standard, 2.);
            p.layout.compact_nav = compact;
            let mut rt = rune::Runtime::new(p, |p, _| {
                SettingsShell::new("Inbox", col().w_full()).header_idiomatic().fill_body(true).build(*p)
            }, (960., 640.), Env::new(false, 2.));
            rt.frame(0.);
            assert_eq!(rt.presented("pane-header").unwrap().0, [0., 0., 960., CAPTION_H]);
            let nav = rt.presented(if compact { "topbar" } else { "sidebar" }).unwrap().0;
            assert!(nav[1] >= CAPTION_H);
            for button in ["Minimize", "Maximize or restore", "Close"] {
                let (x, y) = rt.find(button).unwrap();
                assert!(x > 880. && y < CAPTION_H);
            }
        }
    }

    #[test]
    fn flush_backdrop_spans_both_layouts_with_or_without_a_dock() {
        let view = |&(compact, docked): &(bool, bool), _: &mut Cx<(bool, bool)>| {
            let mut p = Paint::themed(DirectionTheme::Lens, false, Density::Standard, 1.0);
            p.layout.compact_nav = compact;
            let shell = SettingsShell::new("Cinema", el().grow(1.0)).style(ShellStyle::FlushHairline)
                .fill_body(true).header(false);
            let shell = if docked { shell.bottom_dock(row().key("transport").w_full().h(60.0)) } else { shell };
            shell.build(p).instant_changes()
        };
        for compact in [false, true] {
            for docked in [false, true] {
                let spec = AppSpec::new("shell", (960., 640.), <(bool, bool)>::default, view);
                let mut rt = App::new(spec).headless_runtime((960., 640.), Env::new(false, 1.));
                rt.state = (compact, docked);
                rt.frame(0.);
                assert_eq!(rt.find("transport"), docked.then_some((480., 610.)));
                assert_eq!(rt.find("backdrop"), Some((480., 320.)));
            }
        }
    }
}

/// A full-bleed content pane: no panel of its own, the window's ground is its page.
fn bleed(p: Paint, style: ShellStyle, docked: bool) -> El {
    let pane = col().key("panel").grow(1.0).shrink().min_w(0.0).min_h(0.0).clip_soft(0.0);
    // Flush, the page is a printed surface; beside an island it is the window ground, already printed.
    if style == ShellStyle::FlushHairline && !docked && !printed_window(p) { material::printed(pane, p.spec.material.panel, p.hair, 0.0) } else { pane }
}

fn panel(p: Paint) -> El {
    let panel = col().key("panel").grow(1.0).shrink().min_w(0.0).min_h(0.0);
    let r = if p.m.radii.xl == 0.0 { 0.0 } else { PANEL_RADIUS.min(p.m.radii.xl) };
    let panel = surface::apply(panel, p, SurfaceLevel::Panel, r).clip_soft(0.0);
    material::printed(panel, p.spec.material.panel, p.hair, r)
}

/// How tall a striped title's band of pinstripes is: six lines.
const STRIPES_H: f32 = 12.0;
/// A caption bar's inset inside a bevelled window frame.
const CAPTION_INSET: f32 = 3.0;

/// The pane header's ornament under its title, and whether the scroll-linked hairline still
/// belongs under it.
fn header_dressing(p: Paint) -> (Vec<El>, bool) {
    let s = p.spec;
    let h = header_height(p);
    let layer = |key: &str| el().key(key.to_owned()).absolute(0.0, 0.0).w_full().h_full().inert().a11y_hidden();
    match s.idiom.header {
        HeaderStyle::Plain | HeaderStyle::Markdown | HeaderStyle::Cartouche | HeaderStyle::Slab | HeaderStyle::TitleBlock => {
            (Vec::new(), true)
        }
        HeaderStyle::TitleBar => {
            let fill = s.header_fill;
            let band = if s.surface_style == SurfaceStyle::BevelClassic {
                layer("caption").px(CAPTION_INSET).py(CAPTION_INSET).child(el().w_full().h_full().fill(fill))
            } else if s.surface_style == SurfaceStyle::AquaGloss {
                layer("caption")
                    .fill(fill)
                    .gradient(mix_srgb(fill, rune::Color::WHITE, 0.30), mix_srgb(fill, rune::Color::BLACK, 0.14))
                    .border_sides([0.0, 0.0, 1.0, 0.0], mix_srgb(fill, rune::Color::BLACK, 0.45))
                    .box_shadow(rune::Shadow { y: 1.0, color: rune::Color::WHITE.alpha(0.40), inset: true, ..rune::Shadow::default() })
            } else {
                layer("caption").fill(fill)
            };
            (vec![band], false)
        }
        HeaderStyle::Band => (vec![layer("band").fill(s.header_fill)], false),
        HeaderStyle::Striped => {
            let stripes = material::overlay(Print::new(Texture::Pinstripe, s.ink, 1.0), p.hair, 0.0);
            let band = layer("stripes")
                .px(8.0)
                .center_y()
                .child(el().w_full().h(STRIPES_H).children(stripes));
            (vec![band.border_sides([0., 0., 1., 0.], s.border_strong)], false)
        }
        HeaderStyle::Masthead => {
            let dh = ornament::divider_height(p);
            (vec![ornament::divider_in(p, "header-foot", s.border_strong).absolute(0.0, h - dh)], false)
        }
        HeaderStyle::Overline => {
            let top = el().key("header-overline").absolute(0.0, 0.0).w_full().h(if p.theme == crate::DirectionTheme::SwissTypographic { 2.0 } else { 3.0 }).fill(s.border_strong).a11y_hidden();
            (vec![top], true)
        }
    }
}

/// The title itself in the header's form: plain, knocked out of a cartouche or slab, boxed.
fn header_title(p: Paint, title: &str) -> El {
    let s = p.spec;
    let copy = match s.idiom.header {
        HeaderStyle::Markdown => title.to_lowercase(),
        _ => p.format_title(title),
    };
    let filled = matches!(s.idiom.header, HeaderStyle::TitleBar | HeaderStyle::Band | HeaderStyle::Cartouche | HeaderStyle::Slab);
    let label = text(copy)
        .key("pane-title")
        .role("heading")
        .level(1)
        .font(if is_caption(p) { p.strong() } else { p.title() })
        .color(if filled { s.header_ink } else { p.text() })
        .truncate();
    let label = if s.idiom.header == HeaderStyle::TitleBar && s.surface_style == SurfaceStyle::BevelClassic {
        label.fill(s.header_fill)
    } else { label };
    match s.idiom.header {
        HeaderStyle::Cartouche => row()
            .key("title-cartouche")
            .border(1.5, s.border_strong)
            .fill(s.bg_panel)
            .padding(3.5)
            .shrink()
            .min_w(0.0)
            .child(row().h(28.0).px(10.0).center_y().shrink().min_w(0.0).fill(s.header_fill).child(label)),
        HeaderStyle::Slab => {
            let under = |key: &str| el().key(key.to_owned()).absolute(0.0, 0.0).w_full().h_full().inert().a11y_hidden();
            row()
                .key("title-slab")
                .h(30.0)
                .px(18.0)
                .center_y()
                .shrink()
                .min_w(0.0)
                .child(under("slab-backing").fill(s.shadow_color).slant(ornament::LEAN).offset(3.0, 3.0))
                .child(under("slab").fill(s.header_fill).slant(ornament::LEAN))
                .child(label)
        }
        HeaderStyle::TitleBlock => row()
            .key("title-block")
            .h(28.0)
            .px(12.0)
            .center_y()
            .shrink()
            .min_w(0.0)
            .border(1.0, s.border_strong)
            .child(label),
        HeaderStyle::Striped => row()
            .key("title-knockout")
            .h(STRIPES_H + 6.0)
            .px(8.0)
            .center_y()
            .shrink()
            .min_w(0.0)
            .fill(s.bg_panel)
            .child(label),
        _ => label.shrink().min_w(0.0),
    }
}

fn mac_caption(p: Paint, title: &str, actions: Vec<El>) -> El {
    let paper = p.spec.bg_panel;
    let ink = p.text();
    let control = |label: &'static str, zoom: bool, action: fn(&mut rune::Tx)| {
        let face = el().size(13., 13.).border(1., ink).inert().a11y_hidden()
            .children(zoom.then(|| el().absolute(0., 0.).size(8., 8.).border(1., ink)));
        row().key(label).role("button").label(label).focusable(true).size(24., 24.)
            .center().fill(paper).press(ink).on_press(rune::TxHandler::any(action)).child(face)
    };
    let rail = || row().grow(1.).w(0.).min_w(24.).center_y();
    row().key("pane-header").window_drag().w_full().h(CAPTION_H).px(6.).center_y()
        .fill(paper).children(header_dressing(p).0)
        .child(rail().child(control("Close", false, rune::Tx::request_user_close)))
        .child(header_title(p, title))
        .child(rail().justify_end()
            .children(actions.into_iter().map(|action| row().fill(paper).child(action)))
            .child(control("Maximize or restore", true, rune::Tx::toggle_maximized)))
}

// Keep the caption outside the resizable workspace. Route close through the app’s veto.
fn split_header(p: Paint, show: Option<bool>, title: &str, actions: Vec<El>, clearance: f32, rule: &Live<f32>, full: bool) -> (Option<El>, Option<El>) {
    if !shows_header(p, show) { return (None, None); }
    if p.theme == DirectionTheme::RetroClassicMac { return (Some(mac_caption(p, title, actions)), None); }
    if p.theme != DirectionTheme::RetroWin95 { return (None, Some(header(p, title, actions, clearance, rule, full))); }
    let ink = p.text();
    let button = |label: &'static str, glyph: El, action: fn(&mut rune::Tx)| {
        let face = surface::bevel(
            row().size(20., 18.).center().fill(p.spec.bg_panel).inert().a11y_hidden(),
            p,
            true,
        )
        .child(glyph.inert().a11y_hidden());
        row().key(label).role("button").label(label).focusable(true).size(24., 24.).center()
            .press(p.spec.bevel_dark.alpha(0.35)).on_press(rune::TxHandler::any(action))
            .child(face)
    };
    let icon = el().key("app-mark").size(16., 16.).a11y_hidden()
        .child(el().absolute(0., 0.).size(13., 12.).border(1., rune::Color::BLACK).fill(crate::color::srgb(0x00baba)))
        .child(el().absolute(3., 4.).size(13., 12.).fill(rune::Color::WHITE).border(1., rune::Color::BLACK))
        .child(el().absolute(4., 5.).size(11., 3.).fill(p.spec.header_fill));
    let cross = el().size(10., 10.).children([-std::f32::consts::FRAC_PI_4, std::f32::consts::FRAC_PI_4].map(|a| el().absolute(-1., 4.).size(12., 2.).fill(ink).rotate(a)));
    let controls = row().gap(1.).center_y()
        .child(button("Minimize", el().size(8., 2.).offset(-1., 3.).fill(ink), rune::Tx::minimize))
        .child(button("Maximize or restore", el().size(10., 9.).border_sides([2., 1., 1., 1.], ink), rune::Tx::toggle_maximized))
        .child(button("Close", cross, rune::Tx::request_user_close));
    let bar = row().key("pane-header").window_drag().w_full().h(CAPTION_H).px(5.).gap(4.).center_y()
        .fill(p.spec.bg_panel).children(header_dressing(p).0).child(icon).child(header_title(p, title).shrink().min_w(0.))
        .child(el().grow(1.)).children(actions).child(controls);
    (Some(bar), None)
}

fn header(p: Paint, title: &str, actions: Vec<El>, clearance: f32, rule: &Live<f32>, full_width: bool) -> El {
    let hair = p.hair.max(0.5);
    let centred = matches!(p.spec.idiom.header, HeaderStyle::Striped | HeaderStyle::Masthead);
    let (dressing, scroll_rule) = header_dressing(p);
    let spacer = |key: &str| el().key(key.to_owned()).grow(1.0).min_w(0.0).a11y_hidden();
    // The title, then air to the actions; a centred title takes air on both sides.
    let line = |slot: El| {
        let slot = if centred { slot.child(spacer("title-lead")) } else { slot };
        slot.child(header_title(p, title)).child(spacer("title-air")).children(actions)
    };
    let header_bar = row().window_drag().key("pane-header").w_full().h(header_height(p)).children(dressing);
    // A caption bar titles the window, so its title stands at the window's edge whatever the
    // page under it does.
    let header_bar = if full_width || is_caption(p) {
        header_bar.child(line(
            row()
                .key("title-row")
                .w_full()
                .h_full()
                .pl(p.m.row_px + clearance)
                .pr(p.m.row_px)
                .gap(8.0)
                .center_y(),
        ))
    } else {
        let rail = p.m.content_max + 2.0 * p.m.card_edge();
        header_bar
            .child(el().key("toggle-space").grow(1.0).w(0.0).min_w(clearance).h_full())
            .child(line(
                row()
                    .key("title-row")
                    .w(rail)
                    .shrink()
                    .min_w(0.0)
                    .h_full()
                    .pl(p.m.gutter)
                    .pr(p.m.card_edge())
                    .gap(8.0)
                    .center_y(),
            ))
            .child(el().key("rail-end").grow(1.0).w(0.0).h_full())
    };
    if !scroll_rule {
        return header_bar;
    }
    header_bar.child(
        el().key("header-rule")
            .absolute(0.0, header_height(p) - hair)
            .w_full()
            .h(hair)
            .fill(p.spec.border)
            .live_opacity(rule)
            .a11y_hidden(),
    )
}

/// The panel's content column: as wide as the panel until cards reach `content_max`, then
/// centred, so the title stays on the cards' text rail at every width.
fn column(p: Paint, key: &str) -> El {
    col().key(key).w_full().max_w(p.m.content_max + 2.0 * p.m.card_edge()).self_center()
}

/// A vertically scrolling pane body on the page's rails, keyed `key`, with an overlay scroll bar
/// over its end edge. Content fades out under the header and at the panel's foot instead of
/// clipping on a straight line, each edge only while content is hidden past it, so a page at
/// rest is crisp top to bottom.
pub fn scroll_body(p: Paint, key: &str, content: El) -> El {
    pane_body(p, key, content, None)
}

/// [`scroll_body`], driving `rule` (the header's hairline) from its scroll offset.
fn pane_body(p: Paint, key: &str, content: El, rule: Option<Live<f32>>) -> El {
    let (top, bottom) = SCROLL_FADE;
    let mut viewport = col()
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        // Panes swap; they never dissolve into each other.
        .transition(Transition::none())
        .scroll(ScrollSpec { stick_bottom: false })
        .scroll_fade(if crate::surface::edge_fade(p) == ScrollFade::strength(0.0) { ScrollFade::strength(0.0) } else { ScrollFade::strength(top).linear().with_end(ScrollFade::strength(bottom).linear()) })
        // A row brought into view stops clear of the fade under the header.
        .scroll_margin(top)
        .child(column(p, "inset").px(p.m.card_edge()).pt(REST_TOP).pb(bottom).child(content));
    if let Some(rule) = rule {
        // Sets a live value only: a scroll frame moves the hairline without a view rebuild.
        viewport = viewport.on_scroll_offset(move |at: ScrollPos| {
            rule.set(surface::scroll_rule_opacity(at.offset[1]));
        });
    }
    rune_kit::scroll_bar(p.k, &format!("{key}-area"), key, viewport)
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .transition(Transition::none())
}

#[cfg(test)]
#[path = "shell_tests.rs"]
mod tests;
