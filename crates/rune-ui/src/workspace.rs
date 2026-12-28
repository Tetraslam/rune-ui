//! Window chrome and routing shared by desktop apps. The host owns view state;
//! the workspace owns navigation, commands, modal lifetimes and their clocks.
use crate::{
    AppShell, Button, ChordBar, ChordHint, CommandPalette, Density, DirectionTheme, Lens, Paint, SpecimenPalette,
    PaletteItem, PaletteState, PaletteStep, ShellStyle, SidebarSection, SidebarState, Tickable,
    ToastHost, ToastOverlay,
    behaviors::{CommandRegistry, Context, Dispatch},
    icons,
    layers::{DismissReason, FocusReturn, Layer, LayerKind, LayerStack, ModalScope},
};
use crate::theme::ComputahAccent;
use rune::{Cx, El, Icon, Key, KeyEvent, Spring, Tx, col, el, icon, row, text};

use crate::atmosphere::{DITHER_WAKE, FieldClock};

pub struct WorkspaceState {
    pub computah_accent: ComputahAccent,
    /// Integrated angle shared by the backdrop and any host-supplied hero fields.
    pub dither_phase: rune::Live<f32>,
    pub dither_clock: std::sync::Arc<FieldClock>,
    pub dither_rate: f64,
    pub dither_last_t: Option<f64>,
    pub theme: DirectionTheme,
    pub specimen_palette: SpecimenPalette,
    pub dark: Option<bool>,
    pub density: Density,
    pub shell: ShellStyle,
    pub sidebar: SidebarState,
    pub palette: PaletteState,
    pub toasts: ToastHost,
    pub layers: LayerStack,
    pub commands: CommandRegistry<&'static str>,
    pub now: f64,
}

impl WorkspaceState {
    pub fn new(theme: DirectionTheme, dark: bool) -> Self {
        let dither_phase = rune::Live::new(0.);
        Self {
            theme,
            specimen_palette: SpecimenPalette::default().for_dark(dark),
            computah_accent: ComputahAccent::default(),
            dither_clock: FieldClock::new(dither_phase.clone()),
            dither_phase,
            dither_rate: 0.2,
            dither_last_t: None,
            dark: Some(dark),
            density: theme.recommended_density(),
            shell: theme.recommended_shell(),
            sidebar: SidebarState::new(244.),
            palette: PaletteState::default(),
            toasts: ToastHost::new(),
            layers: LayerStack::default(),
            commands: CommandRegistry::default(),
            now: 0.,
        }
    }

    pub fn from_env(default_theme: DirectionTheme, default_dark: bool) -> Self {
        let theme = std::env::var("RUNE_THEME")
            .ok()
            .and_then(|id| DirectionTheme::from_id(id.trim()))
            .unwrap_or(default_theme);
        let dark = match std::env::var("RUNE_DARK")
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase()
            .as_str()
        {
            "1" | "true" | "dark" => true,
            "0" | "false" | "light" => false,
            _ => default_dark,
        };
        let mut ws = Self::new(theme, dark);
        if let Ok(id) = std::env::var("RUNE_COMPUTAH_ACCENT")
            && let Some(accent) = ComputahAccent::parse(&id)
        {
            ws.computah_accent = accent;
        }
        if let Ok(id) = std::env::var("RUNE_SPECIMEN_PALETTE")
            && let Some(palette) = SpecimenPalette::parse(id.trim())
        {
            ws.specimen_palette = palette;
            if theme == DirectionTheme::Specimen {
                ws.dark = Some(palette.dark());
            }
        }
        ws
    }

    /// A palette is an authored light or dark surface, never an inverted color table.
    pub fn set_specimen_palette(&mut self, palette: SpecimenPalette) {
        self.specimen_palette = palette;
        self.dark = Some(palette.dark());
        if self.theme != DirectionTheme::Specimen {
            self.set_theme(DirectionTheme::Specimen);
        }
    }

    pub fn set_theme(&mut self, theme: DirectionTheme) {
        self.theme = theme;
        self.shell = theme.recommended_shell();
        self.density = theme.recommended_density();
        // Global direction stepping also works while browsing a submenu.
        if let Some(id) = self
            .palette
            .breadcrumbs()
            .last()
            .map(|step| step.id.as_str())
            && let Some(step) = self.appearance_step(id)
        {
            let query = self.palette.query().clone();
            let selected = self.palette.selected(step.items.len());
            self.palette.pop_step();
            self.palette.push_step(step);
            *self.palette.query_mut() = query;
            if let Some(index) = selected {
                self.palette.select(index);
            }
        }
    }

    pub fn step_theme(&mut self, by: isize) {
        if by == 0 {
            return;
        }
        let all = DirectionTheme::VANGUARD;
        let at = all
            .iter()
            .position(|&theme| theme == self.theme)
            .unwrap_or(if by > 0 { all.len() - 1 } else { 0 });
        let delta = by.rem_euclid(all.len() as isize) as usize;
        self.set_theme(all[(at + delta) % all.len()]);
    }

    pub fn toggle_dark(&mut self, tx: &mut Tx) {
        let dark = !self.is_dark();
        if self.theme == DirectionTheme::Specimen {
            if matches!(self.specimen_palette, SpecimenPalette::OxidePhosphor | SpecimenPalette::BraunPutty) {
                self.specimen_palette = self.specimen_palette.for_dark(dark);
            }
            tx.instant();
        } else {
            tx.color_motion(Spring::new(0.15, 0.0));
        }
        self.dark = Some(dark);
    }

    /// Explicit mode (light by default). With `dark = None`, use `paint(cx).dark()` for the system value.
    pub fn is_dark(&self) -> bool {
        self.dark.unwrap_or(false)
    }

    pub fn paint<S>(&self, cx: &Cx<S>) -> Paint {
        let mut p = Paint::from_cx_with_inks(cx, self.theme, self.dark, self.density, self.specimen_palette, self.computah_accent);
        if self.theme == DirectionTheme::Dither && !p.renderer.is_cpu() {
            p.field_clock = Some((self.dither_clock.bind(), !p.reduced_motion && cx.window_focused()));
        }
        p
    }

    /// Use `layers.hit(key)` as the visibility predicate when mounting the panel.
    pub fn open_modal(&mut self, key: &str, trigger: &str, scope: ModalScope) -> bool {
        let mut layer = Layer::new(key, LayerKind::Modal { scope });
        layer.focus_return = FocusReturn::Key(trigger.into());
        if self.layers.push(None, layer).is_none() {
            return false;
        }
        self.palette.close();
        self.commands.cancel();
        true
    }

    pub fn close_modal<S: 'static>(
        &mut self,
        key: &str,
        tx: &mut Tx,
        fallback: impl Fn(&S) -> String + 'static,
    ) {
        if let Some(id) = self.layers.hit(key) {
            let result = self.layers.close(id, DismissReason::Imperative, tx.clock());
            restore(result.focus, tx, fallback);
        }
    }

    fn blocked(&self) -> bool {
        self.layers
            .entries()
            .iter()
            .any(|e| e.layer.kind != LayerKind::Persistent)
    }

    /// Call as `ws.handle_key::<App>(...)` from the host key handler. `S` is the
    /// runtime state type for post-layout focus restoration. Return false to
    /// let focused controls and view-local shortcuts handle an unclaimed key.
    pub fn handle_key<S: 'static>(
        &mut self,
        ev: &KeyEvent,
        typing: bool,
        tx: &mut Tx,
        view_focus: impl FnOnce() -> String,
        on_cmd: impl FnOnce(&'static str, &mut Tx),
    ) -> bool {
        let mut mods = ev.mods;
        let mut encoded = [0; 4];
        mods.cmd |= matches!(ev.key, Key::Command(_));
        let primary = mods.cmd || mods.ctrl;
        let key = match &ev.key {
            Key::Text(name) => name.as_str(),
            Key::Command(c) => c.encode_utf8(&mut encoded),
            _ => "",
        };
        let step = match key {
            "[" => -1,
            "]" => 1,
            _ => 0,
        };
        self.commands.advance(tx.clock());
        if primary && mods.alt && !mods.shift && step != 0 {
            self.commands.cancel();
            self.step_theme(step);
            return true;
        }
        let shortcut = primary && !mods.alt && !mods.shift;
        if self.palette.is_open() {
            self.commands.cancel();
            if ev.key == Key::Escape && self.palette.pop_step() {
                return true;
            }
            if ev.key == Key::Escape || (shortcut && key.eq_ignore_ascii_case("k")) {
                self.palette.close();
                tx.focus(view_focus(), true);
                return true;
            }
            return false;
        }
        if self.blocked() {
            self.commands.cancel();
            if ev.key == Key::Escape {
                let result = self.layers.escape(false, tx.clock());
                if !result.closed.is_empty() {
                    let fallback = view_focus();
                    restore(result.focus, tx, move |_: &S| fallback.clone());
                }
                return result.consumed;
            }
            return false;
        }
        if shortcut && key.eq_ignore_ascii_case("k") {
            self.commands.cancel();
            self.palette.open();
            tx.instant();
            return true;
        }
        if shortcut && (key.eq_ignore_ascii_case("b") || key == "\\") {
            self.commands.cancel();
            self.sidebar.toggle();
            return true;
        }
        if key.is_empty() {
            return self.commands.cancel() && ev.key == Key::Escape;
        }
        let context = Context {
            typing,
            ..Default::default()
        };
        match self
            .commands
            .press_named(key, mods, context, false, tx.clock())
        {
            Dispatch::Run(id) => {
                if !self.run_builtin(id, tx) {
                    on_cmd(id, tx);
                }
            }
            Dispatch::Pending => {
                self.commands.tick(tx.clock(), tx);
            }
            Dispatch::Consumed => {}
            Dispatch::Pass => {
                if typing || primary || mods.logo || mods.alt || mods.shift {
                    return false;
                }
                if step != 0 {
                    self.step_theme(step);
                } else if key.eq_ignore_ascii_case("t") {
                    self.toggle_dark(tx);
                } else {
                    return false;
                }
            }
        }
        true
    }

    fn drift(&mut self, now: f64, tx: &mut Tx) {
        if self.theme != DirectionTheme::Dither || !self.dither_clock.mounted() {
            self.dither_last_t = None;
            self.dither_rate = 0.2;
            return;
        }
        let last = self.dither_last_t.unwrap_or(now);
        let dt = (now - last).clamp(0., 0.1);
        self.dither_last_t = Some(now);
        let active = tx.is_hovered("sidebar") || (tx.focus_visible() && tx.focus_within("sidebar"));
        let target = if active { 0.6 } else { 0.2 };
        // Integrate the exponential speed ramp analytically. Changing direction never
        // multiplies the elapsed clock by a new speed or jumps the wave front.
        let tau = 0.15;
        let old = self.dither_rate;
        self.dither_rate = target + (old - target) * (-dt / tau).exp();
        let angle = f64::from(self.dither_phase.get()) + target * dt + tau * (old - self.dither_rate);
        self.dither_phase.set(angle.rem_euclid(std::f64::consts::TAU) as f32);
        self.dither_clock.edge.set(((self.dither_rate - 0.2) / 0.4) as f32);
        tx.wake_at_key(DITHER_WAKE, now + 1. / 120.);
        // Returning false from poll keeps this live-only. Don't mark the shared
        // transaction: the host can still advance a replay or a toast this frame.
    }

    pub fn tick(&mut self, now: f64, tx: &mut Tx, extra: &mut [&mut dyn Tickable]) -> bool {
        self.now = now;
        self.drift(now, tx);
        let mut changed = self.toasts.tick(now, tx) | self.commands.tick(now, tx);
        for item in extra {
            changed |= item.tick(now, tx);
        }
        changed
    }

    pub fn appearance_items(&self) -> Vec<PaletteItem> {
        vec![
            PaletteItem::new("direction", "Change direction", "Appearance")
                .icon(&icons::PALETTE)
                .aliases(&["theme", "style"])
                .subtitle(self.theme.label())
                .submenu(),
            PaletteItem::new("specimen-palette", "Specimen palette", "Appearance")
                .subtitle(self.specimen_palette.for_dark(self.is_dark()).label())
                .submenu(),
            PaletteItem::new("computah-highlight", "Computah highlight", "Appearance")
                .subtitle(self.computah_accent.label())
                .submenu(),
            PaletteItem::new("appearance", "Change appearance", "Appearance")
                .icon(if self.is_dark() {
                    &icons::MOON
                } else {
                    &icons::SUN
                })
                .aliases(&["dark", "light"])
                .subtitle(if self.is_dark() { "Dark" } else { "Light" })
                .submenu(),
            PaletteItem::new("density", "Change density", "Appearance")
                .icon(&icons::SLIDERS)
                .subtitle(self.density.label())
                .submenu(),
        ]
    }

    fn appearance_step(&self, id: &str) -> Option<PaletteStep> {
        let mark = |item: PaletteItem, current| if current { item.keys(&["✓"]) } else { item };
        Some(match id {
            "direction" | "directions" => PaletteStep::new(
                "directions",
                "Direction",
                DirectionTheme::VANGUARD
                    .iter()
                    .map(|&t| {
                        mark(
                            PaletteItem::new(
                                format!("theme:{}", t.id()),
                                t.label(),
                                t.category().label(),
                            )
                            .subtitle(t.summary()),
                            t == self.theme,
                        )
                    })
                    .collect(),
            ),
            "specimen-palette" => PaletteStep::new(
                "specimen-palette",
                "Specimen palette",
                SpecimenPalette::ALL.iter().map(|&palette| {
                    mark(
                        PaletteItem::new(format!("specimen:{}", palette.id()), palette.label(), "Specimen")
                            .subtitle(if palette.dark() { "Dark" } else { "Light" }),
                        self.theme == DirectionTheme::Specimen && self.specimen_palette.for_dark(self.is_dark()) == palette,
                    )
                }).collect(),
            ),
            "computah-highlight" => PaletteStep::new(
                "computah-highlight",
                "Computah highlight",
                ComputahAccent::ALL.into_iter().map(|accent| {
                    mark(PaletteItem::new(format!("computah:{}", accent.id()), accent.label(), "Computah"),
                        self.computah_accent == accent)
                }).collect(),
            ),
            "density" => PaletteStep::new(
                "density",
                "Density",
                Density::ALL
                    .into_iter()
                    .map(|d| {
                        mark(
                            PaletteItem::new(
                                format!("density:{}", d.index()),
                                d.label(),
                                "Density",
                            ),
                            d == self.density,
                        )
                    })
                    .collect(),
            ),
            "appearance" => PaletteStep::new(
                "appearance",
                "Appearance",
                vec![
                    mark(
                        PaletteItem::new("mode:light", "Light", "Appearance").icon(&icons::SUN),
                        !self.is_dark(),
                    ),
                    mark(
                        PaletteItem::new("mode:dark", "Dark", "Appearance").icon(&icons::MOON),
                        self.is_dark(),
                    ),
                ],
            ),
            _ => return None,
        })
    }

    /// Returns false for application-owned IDs. Palette leaf activation already closes the palette.
    pub fn run_builtin(&mut self, id: &str, tx: &mut Tx) -> bool {
        if let Some(step) = self.appearance_step(id) {
            self.palette.push_step(step);
        } else if let Some(theme) = id.strip_prefix("theme:").and_then(DirectionTheme::from_id) {
            self.set_theme(theme);
        } else if let Some(accent) = id.strip_prefix("computah:").and_then(ComputahAccent::parse) {
            self.computah_accent = accent;
            if self.theme != DirectionTheme::Computah { self.set_theme(DirectionTheme::Computah); }
            tx.instant();
        } else if let Some(palette) = id.strip_prefix("specimen:").and_then(SpecimenPalette::parse) {
            self.set_specimen_palette(palette);
            tx.instant();
        } else if let Some(d) = id
            .strip_prefix("density:")
            .and_then(|s| s.parse::<usize>().ok())
            .and_then(|i| Density::ALL.get(i))
        {
            self.density = *d;
            tx.instant();
        } else {
            match id {
                "mode:light" | "mode:dark" => {
                    let dark = id == "mode:dark";
                    if self.is_dark() != dark {
                        self.toggle_dark(tx);
                    }
                    self.dark = Some(dark);
                }
                "sidebar" => self.sidebar.toggle(),
                _ => return false,
            }
        }
        true
    }
}

// Resolve against the mounted window: compaction may have removed the opener.
fn restore<S: 'static>(owner: FocusReturn, tx: &mut Tx, fallback: impl Fn(&S) -> String + 'static) {
    if let Some(key) = owner.resolve(|_| true).map(str::to_owned) {
        let ring = tx.by_keys();
        // The pinned runtime reads layout before committing a handler, and an
        // exiting opener can still have a rect. Use its post-layout hook with
        // an empty highlight batch, then inspect the committed focus targets.
        tx.read_highlights_after_layout(key.clone(), [""; 0], move |_: &mut S, _, tx| {
            tx.read_elements(move |s: &mut S, elements, tx| {
                let live = |key: &str| {
                    elements.iter().any(|e| {
                        let [x, _, w, h] = e.target;
                        (e.key.as_deref() == Some(key) || e.path == key)
                            && e.focusable
                            && !e.exiting
                            && !e.disabled
                            && !e.inert
                            && x + w > 0.
                            && w > 0.
                            && h > 0.
                    })
                };
                tx.focus(if live(&key) { key } else { fallback(s) }, ring);
            });
        });
    }
}

type Action<S> = Box<dyn Fn(&mut S, &str, &mut Tx)>;
type Overlays<'a> = Box<dyn FnOnce(Paint, &mut Vec<El>) + 'a>;

/// One window. Overlay builders may borrow the view's state; event handlers use the lens.
pub struct AppFrame<'a, S: 'static> {
    shell: AppShell,
    state: &'a WorkspaceState,
    lens: Lens<S, WorkspaceState>,
    sections: Vec<SidebarSection>,
    no_sidebar: bool,
    content: Option<El>,
    switcher: bool,
    primary: Option<Button>,
    items: Vec<PaletteItem>,
    run: Option<Action<S>>,
    toast: Option<Action<S>>,
    overlays: Vec<Overlays<'a>>,
    focus: Option<String>,
}

impl<'a, S: 'static> AppFrame<'a, S> {
    pub fn new(title: impl Into<String>, s: &'a S, ws: Lens<S, WorkspaceState>, body: El) -> Self {
        let state = (ws.get)(s);
        Self {
            shell: AppShell::new(title, body).style(state.shell),
            state,
            lens: ws,
            sections: vec![],
            no_sidebar: false,
            content: None,
            switcher: false,
            primary: None,
            items: vec![],
            run: None,
            toast: None,
            overlays: vec![],
            focus: None,
        }
    }
    pub fn fill_body(mut self, fill: bool) -> Self {
        self.shell = self.shell.fill_body(fill);
        self
    }
    pub fn header_idiomatic(mut self) -> Self {
        self.shell = self.shell.header_idiomatic();
        self
    }
    pub fn bottom_dock(mut self, dock: El) -> Self {
        self.shell = self.shell.bottom_dock(dock);
        self
    }
    pub fn status(mut self, line: impl Into<String>) -> Self {
        self.shell = self.shell.status(line);
        self
    }
    pub fn nav_sections(mut self, sections: impl IntoIterator<Item = SidebarSection>) -> Self {
        self.sections.extend(sections);
        self
    }
    /// The body owns navigation at every window width.
    pub fn no_sidebar(mut self) -> Self {
        self.no_sidebar = true;
        self
    }
    pub fn sidebar_head(mut self, el: El) -> Self {
        self.shell = self.shell.head(el);
        self
    }
    pub fn sidebar_foot(mut self, el: El) -> Self {
        self.shell = self.shell.foot(el);
        self
    }
    /// Fill the desktop navigation lane. Compact windows still use `nav_sections`.
    pub fn sidebar_content(mut self, el: El) -> Self {
        self.content = Some(el);
        self
    }
    pub fn direction_switcher(mut self) -> Self {
        self.switcher = true;
        self
    }
    pub fn primary_action(
        mut self,
        key: &str,
        glyph: &'static Icon,
        label: &str,
        shortcut: &[&str],
        on_press: impl Fn(&mut S, &mut Tx) + 'static,
    ) -> Self {
        let mut button = Button::new(label)
            .key(key)
            .icon(glyph)
            .on_press_tx(on_press);
        if !shortcut.is_empty() {
            button = button
                .shortcut(shortcut.join("+"))
                .label(format!("{label}, {}", shortcut.join(" ")));
        }
        self.primary = Some(button);
        self
    }
    pub fn commands(
        mut self,
        items: Vec<PaletteItem>,
        run: impl Fn(&mut S, &str, &mut Tx) + 'static,
    ) -> Self {
        self.items = items;
        self.run = Some(Box::new(run));
        self
    }
    pub fn overlays(mut self, f: impl FnOnce(Paint, &mut Vec<El>) + 'a) -> Self {
        self.overlays.push(Box::new(f));
        self
    }
    pub fn on_toast_action(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.toast = Some(Box::new(f));
        self
    }
    pub fn focus_return(mut self, key: impl Into<String>) -> Self {
        self.focus = Some(key.into());
        self
    }

    pub fn build(self, cx: &mut Cx<S>) -> El {
        cx.keyboard_focus_only();
        let ws = self.state;
        let lens = self.lens;
        let p = ws.paint(cx);
        let mut shell = self.shell;
        if !self.no_sidebar {
            shell = shell.sidebar(&ws.sidebar, move |s: &mut S| &mut (lens.get_mut)(s).sidebar);
            if self.switcher {
                shell = shell.head(switcher(p, lens));
            }
            if let Some(button) = self.primary {
                shell = shell.head(
                    row()
                        .key("primary-slot")
                        .w_full()
                        .pt(8.)
                        .pb(14.)
                        .child(button.build(p).w_full()),
                );
            }
            if self.content.is_none() || p.layout.compact_nav {
                shell = shell.nav(
                    self.sections
                        .into_iter()
                        .flat_map(|section| section.build(p, ws.shell)),
                );
            }
        }
        let mut window = shell.build(p);
        // AppShell always emits a navigation slot. Restrict surgery to its
        // chrome, never matching keys inside the host's body or dock.
        let lane = match window
            .children
            .iter()
            .position(|e| e.key_ref() == Some("workspace"))
        {
            Some(i) => &mut window.children[i],
            None => &mut window,
        };
        if self.no_sidebar {
            lane.children
                .retain(|e| !matches!(e.key_ref(), Some("sidebar" | "topbar")));
        } else if let Some(content) = self.content
            && let Some(inner) = lane
                .children
                .iter_mut()
                .find(|e| e.key_ref() == Some("sidebar"))
                .and_then(|e| {
                    e.children
                        .iter_mut()
                        .find(|c| c.key_ref() == Some("sidebar-inner"))
                })
        {
            inner.children.retain(|c| c.key_ref() != Some("spacer"));
            if let Some(nav) = inner
                .children
                .iter_mut()
                .find(|c| c.key_ref() == Some("nav"))
            {
                *nav = col().key("nav").w_full().grow(1.).min_h(0.).child(content);
            }
        }
        let mut layers = vec![];
        let prefix = ws.commands.prefix();
        if !prefix.is_empty() && !ws.palette.is_open() && !ws.blocked() {
            let hints = ws
                .commands
                .hints(Default::default())
                .filter_map(|cmd| {
                    cmd.keys
                        .get(prefix.len())
                        .map(|k| ChordHint::new(k.key, cmd.label))
                })
                .collect();
            ChordBar::new(
                prefix.iter().map(|s| s.key).collect::<Vec<_>>().join(" "),
                hints,
            )
            .mount(p, &mut layers);
        }
        for overlay in self.overlays {
            overlay(p, &mut layers);
        }
        if ws.palette.is_open() {
            let mut items = self.items;
            items.extend(ws.appearance_items());
            let mut palette = CommandPalette::new(
                &ws.palette,
                items,
                move |s: &mut S| &mut (lens.get_mut)(s).palette,
                move |s, id, tx| {
                    if !(lens.get_mut)(s).run_builtin(id, tx)
                        && let Some(run) = &self.run
                    {
                        run(s, id, tx);
                    }
                },
            )
            .restore_focus_on_run(true);
            if let Some(key) = self.focus {
                palette = palette.focus_return(key);
            } else if !self.no_sidebar && self.switcher && ws.sidebar.open && !p.layout.compact_nav
            {
                palette = palette.focus_return("direction-switcher");
            }
            palette.mount(p, &mut layers);
        }
        let mut toasts =
            ToastOverlay::new(&ws.toasts, move |s: &mut S| &mut (lens.get_mut)(s).toasts);
        if let Some(action) = self.toast {
            toasts = toasts.on_action(move |s, _, id, tx| action(s, id, tx));
        }
        toasts.mount(p, cx, &mut layers);
        rune_kit::root(window, layers)
    }
}

fn switcher<S: 'static>(p: Paint, lens: Lens<S, WorkspaceState>) -> El {
    let mode = if p.dark() { "Dark" } else { "Light" };
    let swatch = p
        .corner(el().key("swatch").size(22., 22.), 5.)
        .fill(p.spec.bg_card)
        .border(p.hair, p.spec.border_strong)
        .clip_rounded(p.round(5.))
        .child(
            el().key("ink")
                .absolute(0., 11.)
                .size(11., 11.)
                .fill(p.spec.ink),
        )
        .child(
            el().key("accent")
                .absolute(11., 11.)
                .size(11., 11.)
                .fill(p.spec.accent),
        )
        .a11y_hidden();
    p.corner(
        row()
            .key("direction-switcher")
            .w_full()
            .h(44.)
            .px(p.m.sidebar_px)
            .gap(10.)
            .center_y(),
        p.m.radii.md,
    )
    .role("button")
    .label(format!(
        "{}, {} · {mode}, change direction",
        p.theme.label(),
        p.theme.category().short(),
    ))
    .focusable(true)
    .focus_ring(2., 0., p.k.c.border_focus)
    .hover(p.k.c.hover)
    .press(p.k.c.pressed)
    .on_press(move |s: &mut S, tx: &mut Tx| {
        let ws = (lens.get_mut)(s);
        ws.commands.cancel();
        ws.palette.open();
        ws.run_builtin("direction", tx);
        tx.instant();
    })
    .child(swatch)
    .child(
        col()
            .key("names")
            .grow(1.)
            .shrink()
            .min_w(0.)
            .child(
                text(p.theme.label())
                    .key("direction-name")
                    .font(p.strong())
                    .color(p.text())
                    .truncate(),
            )
            .child(
                text(format!("{} · {mode}", p.theme.category().short()))
                    .key("direction-meta")
                    .font(p.meta())
                    .color(p.faint())
                    .truncate(),
            ),
    )
    .child(
        icon(&icons::CHEVRON_UP_DOWN, 14.)
            .color(p.faint())
            .a11y_hidden(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        NavItem, Toast,
        behaviors::{Command, Stroke},
    };
    use rune::{Env, Mods, Runtime};

    fn workspace() -> WorkspaceState {
        let mut ws = WorkspaceState::new(DirectionTheme::VANGUARD[0], false);
        ws.commands
            .register(Command::new(
                "inbox",
                "Inbox",
                [Stroke::plain("G"), Stroke::plain("I")],
            ))
            .unwrap();
        ws
    }

    #[test]
    fn specimen_commands_select_complete_appearances() {
        let mut ws = workspace();
        let mut tx = Tx::default();
        assert!(ws.run_builtin("specimen-palette", &mut tx));
        let choices = ws.palette.active_items(&[]).to_vec();
        assert_eq!(choices.len(), 20);
        ws.palette.close();
        for (choice, &palette) in choices.iter().zip(SpecimenPalette::ALL.iter()) {
            assert!(ws.run_builtin(&choice.id, &mut tx));
            assert_eq!(ws.theme, DirectionTheme::Specimen);
            assert_eq!(ws.specimen_palette, palette);
            assert_eq!(ws.is_dark(), palette.dark());
            let paint = Paint::themed_with_palette(ws.theme, ws.is_dark(), ws.density, 1.25, palette);
            assert_eq!(paint.dark(), palette.dark());
            assert_eq!(paint.k.c.bg_base, paint.spec.bg_panel);
            assert_eq!(paint.k.c.text_base, paint.spec.ink);
            ws.toggle_dark(&mut tx);
            assert_ne!(ws.is_dark(), palette.dark());
            assert_eq!(ws.dark, Some(ws.is_dark()));
            let alternate = Paint::themed_with_palette(ws.theme, ws.is_dark(), ws.density, 1.25, ws.specimen_palette);
            assert_ne!(alternate.dark(), palette.dark());
            ws.toggle_dark(&mut tx);
            assert_eq!(ws.specimen_palette.for_dark(ws.is_dark()), palette);
        }
    }

    #[test]
    fn direction_wrap_resets_chrome_and_marks_current_choice() {
        let mut ws = workspace();
        let mut tx = Tx::default();
        assert!(ws.run_builtin("direction", &mut tx));
        ws.palette.set_query("paper");
        let themes = DirectionTheme::VANGUARD;
        ws.step_theme(-1);
        assert_eq!(ws.palette.query().text, "paper");
        assert_eq!(ws.theme, themes[themes.len() - 1]);
        for &theme in themes {
            ws.step_theme(1);
            assert_eq!(ws.theme, theme);
            assert_eq!(ws.shell, theme.recommended_shell());
            assert_eq!(ws.density, theme.recommended_density());
            let choices = ws.palette.active_items(&[]);
            assert_eq!(choices.len(), themes.len());
            assert_eq!(
                choices.iter().find(|c| !c.keys.is_empty()).unwrap().id,
                format!("theme:{}", theme.id())
            );
        }
        ws.step_theme(isize::MAX);
        ws.step_theme(isize::MIN);
        assert!(ws.run_builtin("density:2", &mut tx));
        assert_eq!(ws.density, Density::Roomy);
        assert!(!ws.run_builtin("density:9", &mut tx));
        assert!(!ws.run_builtin("inbox", &mut tx));
    }

    fn press(ws: &mut WorkspaceState, key: &str, mods: Mods, typing: bool) -> bool {
        let key = if key == "esc" {
            Key::Escape
        } else {
            Key::Text(key.into())
        };
        ws.handle_key::<()>(
            &KeyEvent { key, mods },
            typing,
            &mut Tx::default(),
            || "body".into(),
            |_, _| panic!("unexpected dispatch"),
        )
    }

    #[test]
    fn routing_guards_editors_and_peels_one_layer_at_a_time() {
        let mut ws = workspace();
        let ctrl = Mods {
            ctrl: true,
            ..Mods::NONE
        };
        for key in ["g", "t", "[", "]"] {
            assert!(!press(&mut ws, key, Mods::NONE, true));
        }
        assert!(!ws.is_dark());
        assert!(press(&mut ws, "t", Mods::NONE, false));
        assert!(ws.is_dark());
        assert!(press(&mut ws, "b", ctrl, false));
        assert!(!ws.sidebar.open);
        assert!(press(&mut ws, "k", ctrl, true));
        assert!(ws.palette.is_open());
        ws.run_builtin("density", &mut Tx::default());
        assert!(press(&mut ws, "esc", Mods::NONE, false));
        assert!(ws.palette.is_open());
        assert!(press(&mut ws, "esc", Mods::NONE, false));
        assert!(!ws.palette.is_open());
        assert!(ws.open_modal("first", "button", ModalScope::Window));
        assert!(!ws.open_modal("first", "other", ModalScope::Window));
        assert!(ws.open_modal("second", "inner", ModalScope::ContentInset));
        assert!(!press(&mut ws, "t", Mods::NONE, false));
        assert!(press(&mut ws, "]", Mods { alt: true, ..ctrl }, true));
        assert_eq!(ws.theme, DirectionTheme::VANGUARD[1]);
        assert!(press(&mut ws, "esc", Mods::NONE, false));
        assert!(ws.layers.hit("second").is_none() && ws.layers.hit("first").is_some());
        assert!(press(&mut ws, "esc", Mods::NONE, false));
        assert!(!press(&mut ws, "esc", Mods::NONE, false));
    }

    #[test]
    fn chords_dispatch_once_and_tick_visits_every_controller() {
        let mut ws = workspace();
        assert!(press(&mut ws, "g", Mods::NONE, false));
        let mut ran = None;
        let mut tx = Tx::default();
        assert!(ws.handle_key::<()>(
            &KeyEvent {
                key: Key::Text("i".into()),
                mods: Mods::NONE
            },
            false,
            &mut tx,
            String::new,
            |id, _| ran = Some(id)
        ));
        assert_eq!(ran, Some("inbox"));
        assert!(press(&mut ws, "g", Mods::NONE, false));
        struct Probe(f64);
        impl Tickable for Probe {
            fn advance(&mut self, now: f64) -> bool {
                self.0 = now;
                true
            }
        }
        let (mut a, mut b) = (Probe(0.), Probe(0.));
        assert!(ws.tick(10., &mut tx, &mut [&mut a, &mut b]));
        assert_eq!((ws.now, a.0, b.0), (10., 10., 10.));
        assert!(ws.commands.prefix().is_empty());
        assert!(!ws.tick(11., &mut tx, &mut []));
    }

    struct Host {
        ws: WorkspaceState,
        ran: bool,
    }

    #[test]
    fn focused_workspace_drifts_without_view_or_layout_work() {
        let size = (1120., 700.);
        let spec = rune::AppSpec {
            poll: Some(|s: &mut Host, now, tx| s.ws.tick(now, tx, &mut [])),
            ..rune::AppSpec::new("Drift", size, || Host {
                ws: WorkspaceState::new(DirectionTheme::Dither, true),
                ran: false,
            }, view)
        };
        let mut rt = rune::App::new(spec).headless_runtime(size, Env::new(true, 1.25));
        rt.set_renderer_kind(rune::RendererKind::Gpu);
        let advance = |rt: &mut Runtime<Host>| {
            for _ in 0..120 { rt.frame(1. / 120.); }
        };
        advance(&mut rt);
        assert_eq!(rt.state.ws.dither_phase.get(), 0.);
        rt.window_focus(true);
        advance(&mut rt);
        for (key, rate) in [("compose", 0.6), ("body-control", 0.2)] {
            let [x, y, w, h] = rt.presented(key).unwrap().0;
            rt.pointer_move(x + w / 2., y + h / 2.);
            advance(&mut rt);
            let stats = (rt.stats.rebuilds, rt.stats.relayouts);
            let before = rt.state.ws.dither_phase.get();
            advance(&mut rt);
            let distance = rt.state.ws.dither_phase.get() - before;
            assert!((distance - rate).abs() < 0.015, "{key}: {distance}");
            assert_eq!(stats, (rt.stats.rebuilds, rt.stats.relayouts));
        }
        rt.window_focus(false);
        advance(&mut rt);
        let stopped = rt.state.ws.dither_phase.get();
        rt.set_system_reduced_motion(true);
        rt.window_focus(true);
        advance(&mut rt);
        assert_eq!(rt.state.ws.dither_phase.get(), stopped);
        assert!(rt.next_wake().is_none());
    }

    #[test]
    fn computah_submenu_keeps_the_highlight_across_polarities() {
        let mut ws = workspace();
        let mut tx = Tx::default();
        assert!(ws.run_builtin("computah-highlight", &mut tx));
        let choices = ws.palette.active_items(&[]).to_vec();
        assert_eq!(choices.len(), ComputahAccent::ALL.len());
        ws.palette.close();
        for (item, accent) in choices.iter().zip(ComputahAccent::ALL) {
            assert_eq!(ComputahAccent::parse(accent.label()), Some(accent));
            assert!(ws.run_builtin(&item.id, &mut tx));
            assert_eq!(ws.theme, DirectionTheme::Computah);
            ws.toggle_dark(&mut tx);
            assert_eq!(ws.computah_accent, accent);
        }
    }

    fn view(s: &Host, cx: &mut Cx<Host>) -> El {
        let body = el().key("body-control").size(140., 40.).focusable(true);
        AppFrame::new("Mail", s, crate::lens!(Host=>ws), body)
            .header_idiomatic()
            .fill_body(true)
            .nav_sections([SidebarSection::new("group", "Folders")
                .item(NavItem::new("inbox", &icons::INBOX, "Inbox").count(3))])
            .direction_switcher()
            .primary_action("compose", &icons::PENCIL, "Compose", &["C"], |s, _| {
                s.ws.open_modal("compose-panel", "compose", ModalScope::Window);
            })
            .bottom_dock(el().key("dock").h(32.).w_full())
            .commands(
                vec![PaletteItem::new("send", "Send", "Mail")],
                |s, id, _| s.ran = id == "send",
            )
            .overlays(|p, layers| {
                if s.ws.layers.hit("compose-panel").is_some() {
                    crate::ModalSheet::new(
                        "compose-panel",
                        crate::ShortcutSheet::new("reference", "Keys")
                            .from_registry(&s.ws.commands, "Go to")
                            .build(p),
                    )
                    .mount(p, layers);
                }
            })
            .build(cx)
    }
    fn frame(width: f32) -> Runtime<Host> {
        let mut rt = Runtime::new(
            Host {
                ws: workspace(),
                ran: false,
            },
            view,
            (width, 700.),
            Env::new(false, 1.),
        );
        settle(&mut rt);
        rt
    }
    fn settle(rt: &mut Runtime<Host>) {
        rt.frame(0.01);
        rt.settle_all();
        rt.frame(0.01);
    }

    #[test]
    fn command_key_opens_palette_while_typing() {
        let mut ws = workspace();
        assert!(ws.handle_key::<Host>(
            &KeyEvent {
                key: Key::Command('K'),
                mods: Mods::NONE
            },
            true,
            &mut Tx::default(),
            String::new,
            |_, _| panic!()
        ));
        assert!(ws.palette.is_open());
    }

    #[test]
    fn custom_sidebar_and_top_tabs() {
        for width in [640., 1100.] {
            let mut rt = Runtime::new(
                Host {
                    ws: workspace(),
                    ran: false,
                },
                |s, cx| {
                    let frame =
                        AppFrame::new("Tabs", s, crate::lens!(Host=>ws), el().key("tabs").h(28.))
                            .fill_body(true)
                            .bottom_dock(el().key("transport").h(32.))
                            .sidebar_head(el().key("head-slot").h(24.))
                            .sidebar_content(el().key("tree-slot").h_full())
                            .sidebar_foot(el().key("foot-slot").h(24.));
                    if s.ran { frame.no_sidebar() } else { frame }.build(cx)
                },
                (width, 700.),
                Env::new(false, 1.),
            );
            settle(&mut rt);
            if width > 800. {
                assert!(rt.presented("tree-slot").unwrap().0[3] > 400.);
                assert!(rt.find("head-slot").is_some() && rt.find("foot-slot").is_some());
            }
            rt.update(|s, _| s.ran = true);
            settle(&mut rt);
            assert!(rt.find("tabs").is_some() && rt.find("transport").is_some());
            for key in ["sidebar", "topbar", "tree-slot"] {
                assert!(rt.find(key).is_none(), "{key}");
            }
        }
    }
    #[test]
    fn replaced_opener_uses_live_fallback() {
        let mut rt = Runtime::new(
            Host {
                ws: workspace(),
                ran: false,
            },
            |s, cx| {
                let control = el()
                    .key(if s.ran { "copy-run" } else { "stop-run" })
                    .size(120., 32.)
                    .focusable(true);
                AppFrame::new("Runs", s, crate::lens!(Host=>ws), control)
                    .no_sidebar()
                    .fill_body(true)
                    .overlays(|p, layers| {
                        if s.ws.layers.hit("stop").is_some() {
                            crate::ModalSheet::new(
                                "stop",
                                el().key("confirm").size(100., 32.).focusable(true),
                            )
                            .mount(p, layers);
                        }
                    })
                    .build(cx)
            },
            (400., 300.),
            Env::new(false, 1.),
        );
        settle(&mut rt);
        rt.update(|s, tx| {
            assert!(s.ws.open_modal("stop", "stop-run", ModalScope::Window));
            tx.focus_when_shown("confirm", true);
        });
        settle(&mut rt);
        assert_eq!(rt.presented_focus_key(), Some("confirm"));
        rt.update(|s, tx| {
            s.ran = true;
            s.ws.close_modal("stop", tx, |_: &Host| "copy-run".into());
        });
        settle(&mut rt);
        assert!(
            rt.elements()
                .iter()
                .any(|e| e.focused && e.key.as_deref() == Some("copy-run"))
        );
    }
    #[test]
    fn frame_dispatches_palette_leaves_and_mounts_host_overlays() {
        let mut rt = frame(1100.);
        for key in ["compose", "direction-switcher", "dock", "inbox"] {
            assert!(rt.find(key).is_some(), "{key}");
        }
        rt.click("direction-switcher");
        settle(&mut rt);
        assert_eq!(rt.state.ws.palette.breadcrumbs()[0].id, "directions");
        rt.key(KeyEvent {
            key: Key::Escape,
            mods: Mods::NONE,
        });
        settle(&mut rt);
        rt.click("palette-row-appearance");
        settle(&mut rt);
        rt.click("palette-row-mode:dark");
        settle(&mut rt);
        assert!(rt.state.ws.is_dark() && !rt.state.ws.palette.is_open());
        rt.update(|s, _| s.ws.palette.open());
        settle(&mut rt);
        rt.click("palette-row-send");
        settle(&mut rt);
        assert!(rt.state.ran);
        rt.update(|s, tx| {
            s.ws.toasts.push(Toast::new("Sent"), tx);
            press(&mut s.ws, "g", Mods::NONE, false);
        });
        settle(&mut rt);
        assert!(rt.find("toast-region").is_some());
        assert!(rt.find("chord-bar").is_some());
    }

    #[test]
    fn modal_returns_to_live_trigger_or_compact_fallback() {
        for (width, collapse, target) in [
            (1100., false, "compose"),
            (640., false, "body-control"),
            (1100., true, "body-control"),
        ] {
            let mut rt = frame(width);
            if width > 800. {
                rt.click("compose");
            } else {
                rt.update(|s, _| {
                    s.ws.open_modal("compose-panel", "compose", ModalScope::Window);
                });
            }
            settle(&mut rt);
            assert!(rt.find("reference").is_some());
            if collapse {
                rt.update(|s, _| s.ws.sidebar.toggle());
                settle(&mut rt);
            }
            rt.update(|s, tx| {
                s.ws.close_modal("compose-panel", tx, |_: &Host| "body-control".into())
            });
            settle(&mut rt);
            assert!(
                rt.elements()
                    .iter()
                    .any(|e| e.focused && e.key.as_deref() == Some(target)),
                "{target}"
            );
        }
    }
}
