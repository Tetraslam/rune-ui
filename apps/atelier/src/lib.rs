//! BRKT-04, a session-local parametric modelling desk.
#![forbid(unsafe_code)]
mod blueprint;
pub mod geometry;
mod hud;
mod icons;
mod inspector;
mod viewport;
use geometry::{Camera, Params, VIEWS};
use rune::{AppSpec, Cx, El, Key, KeyEvent, Live, LiveText, Tx, col, el, row, text};
use rune_ui::{
    Button, ButtonSize, ButtonTone, CommandPalette, ContextMenu, DirectionTheme, Paint,
    PaletteItem, ScrubNumber, WorkspaceState,
    behaviors::{Command, Selection, Stroke},
    fonts,
    physics::Hitstop,
    popover::TooltipGroup,
    prefs::History,
    tree::TreeModel,
};
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    #[default]
    Select,
    Sketch,
    Fillet,
    Chamfer,
    Array,
    Measure,
}
impl Tool {
    fn command(self) -> bool {
        matches!(self, Self::Fillet | Self::Chamfer)
    }
}
const TOOLS: [(Tool, &str, &str, &str, &rune::Icon); 6] = [
    (Tool::Select, "select", "Select", "V", &icons::SELECT),
    (
        Tool::Sketch,
        "sketch",
        "Sketch Profile",
        "S",
        &icons::SKETCH,
    ),
    (Tool::Fillet, "fillet", "Fillet Edges", "F", &icons::FILLET),
    (
        Tool::Chamfer,
        "chamfer",
        "Chamfer Edges",
        "C",
        &icons::CHAMFER,
    ),
    (Tool::Array, "array", "Polar Array", "A", &icons::ARRAY),
    (Tool::Measure, "measure", "Measure", "M", &icons::MEASURE),
];
const GROUPS: [&str; 4] = ["Bodies", "Sketches", "Datums", "Modifiers"];
const BASE: &str = "base-flange";
const DAG: [&str; 4] = ["sketch-profile", "extrude", "fillet", "polar-array"];
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub id: String,
    pub name: String,
    kind: &'static str,
    group: usize,
    pub visible: bool,
    pub locked: bool,
    offset: f32,
}
fn initial() -> Vec<Node> {
    [
        (BASE, "Base Flange", 0),
        ("clevis-rib", "Clevis Rib", 0),
        ("boss-collar", "Boss Collar", 0),
        ("sketch-profile", "Profile 01", 1),
        ("bolt-circle", "Bolt Circle", 1),
        ("datum-xy", "XY Plane", 2),
        ("datum-axis-z", "Axis Z", 2),
        ("extrude", "Extrude", 3),
        ("fillet", "Fillet", 3),
        ("polar-array", "Polar Array", 3),
    ]
    .into_iter()
    .map(|(kind, name, group)| Node {
        id: kind.into(),
        name: name.into(),
        kind,
        group,
        visible: true,
        locked: false,
        offset: 0.,
    })
    .collect()
}
#[derive(Clone, Debug)]
pub enum AtelierOp {
    SetParam(Params, Params),
    SetVisible(Vec<Node>, Vec<Node>),
    EditNodes(Vec<Node>, Vec<Node>),
}
#[derive(Default)]
struct Preview {
    history: History<AtelierOp>,
}
pub struct Atelier {
    pub ws: WorkspaceState,
    pub tool: Tool,
    pub camera: Camera,
    pub history: History<AtelierOp>,
    pub nodes: Vec<Node>,
    tree: TreeModel<String>,
    pub menu: ContextMenu,
    pub blueprint_open: bool,
    pub blueprint_sheet: usize,
    pub inspector_open: bool,
    pub snap: bool,
    controls: [ScrubNumber; 4],
    g2: bool,
    preview: Option<Preview>,
    tips: TooltipGroup,
    pub cursor_screen: Live<[f32; 2]>,
    pub cursor_world: Live<[f32; 2]>,
    coords: LiveText,
    gesture: viewport::Gesture,
    pub hitstop: Hitstop,
    hovered_node: Option<String>,
    resize: f32,
}
impl Default for Atelier {
    fn default() -> Self {
        let mut ws = WorkspaceState::from_env(DirectionTheme::BraunFunctionalism, true);
        ws.sidebar.width = 236.;
        for (_, id, name, k, _) in TOOLS {
            assert!(
                ws.commands
                    .register(Command::new(id, name, [Stroke::plain(k)]))
                    .is_ok()
            );
        }
        let mut s = Self {
            ws,
            nodes: initial(),
            tree: TreeModel::new(),
            menu: Default::default(),
            tool: Tool::Select,
            camera: Camera::default(),
            history: Default::default(),
            blueprint_open: false,
            blueprint_sheet: 0,
            inspector_open: true,
            snap: true,
            controls: [
                (4.5, 0., 14., 0.5, " mm", 1),
                (45., 15., 75., 1., "°", 1),
                (22., 6., 48., 1., " mm", 1),
                (6., 1., 12., 1., "×", 0),
            ]
            .map(|(v, min, max, step, u, d)| {
                ScrubNumber::new(v, min, max, step)
                    .unwrap_or_else(|| unreachable!("invalid static range"))
                    .unit(u)
                    .decimals(d)
            }),
            g2: false,
            preview: None,
            tips: Default::default(),
            cursor_screen: Live::new([-200., -200.]),
            cursor_world: Live::new([0., 0.]),
            coords: LiveText::new("X +0.00  Y +0.00  Z +0.00 mm"),
            gesture: Default::default(),
            hitstop: Default::default(),
            hovered_node: None,
            resize: 236.,
        };
        s.refresh();
        s.select(BASE);
        s
    }
}
impl Atelier {
    pub fn params(&self) -> Params {
        let [fillet, bevel, extrude, instances] = self.controls.each_ref().map(ScrubNumber::value);
        Params {
            fillet,
            bevel,
            extrude,
            instances: instances.round(),
            g2: self.g2,
        }
    }
    fn effective(&self) -> Params {
        let mut p = self.params();
        if !self.visible("fillet") {
            p.fillet = 0.
        }
        if !self.visible("extrude") {
            p.extrude = 0.
        }
        if !self.visible("polar-array") {
            p.instances = 0.
        }
        p
    }
    fn restore(&mut self, p: Params) {
        for (n, v) in self
            .controls
            .iter_mut()
            .zip([p.fillet, p.bevel, p.extrude, p.instances])
        {
            n.set(v)
        }
        self.g2 = p.g2;
    }
    pub fn visible(&self, id: &str) -> bool {
        self.nodes.iter().any(|n| n.id == id && n.visible)
    }
    pub fn locked(&self, id: &str) -> bool {
        self.nodes.iter().any(|n| n.id == id && n.locked)
    }
    pub fn selected(&self) -> impl Iterator<Item = &str> {
        self.tree.selected().filter(|id| !GROUPS.contains(id))
    }
    fn select(&mut self, id: &str) {
        self.tree.expand_to(id);
        self.tree.select(id)
    }
    fn refresh(&mut self) {
        let mut tree = TreeModel::new().key("outliner").multi_select(true);
        for (i, g) in GROUPS.iter().enumerate() {
            tree.insert_branch(None, *g, (*g).into());
            for n in self.nodes.iter().filter(|n| n.group == i) {
                tree.insert(Some(g), &n.id, n.name.clone());
                tree.set_selected(&n.id, self.tree.is_selected(&n.id));
            }
            tree.set_expanded(g, !self.tree.contains(g) || self.tree.is_expanded(g));
        }
        self.tree = tree;
    }
    fn outliner_menu(&mut self, id: &str, mut pt: rune::PointerPress) {
        self.select(id);
        pt.x = pt.x.clamp(6., (self.ws.sidebar.width - 182.).max(6.));
        self.menu.open_for(id, pt);
    }
    fn activate(&mut self, t: Tool) {
        if t == self.tool {
            return;
        }
        self.finish(false);
        self.tool = t;
        if t.command() {
            if self.selected().next().is_none() {
                self.select(BASE)
            }
            self.preview = Some(Preview::default());
        }
    }
    fn finish(&mut self, apply: bool) {
        if let Some(mut preview) = self.preview.take() {
            let final_params = self.params();
            while let Some(e) = preview.history.undo() {
                if let AtelierOp::SetParam(before, after) = e.ops[0] {
                    let current = self.params();
                    let mut target = current;
                    // Only unwind fields touched by this command. Other viewport edits stay committed.
                    if before.fillet != after.fillet {
                        target.fillet = before.fillet
                    }
                    if before.bevel != after.bevel {
                        target.bevel = before.bevel
                    }
                    if before.g2 != after.g2 {
                        target.g2 = before.g2
                    }
                    self.restore(target);
                }
            }
            let original = self.params();
            if apply {
                self.restore(final_params);
                self.record(original, "Apply edges");
            }
            self.tool = Tool::Select;
        }
    }
    fn record(&mut self, before: Params, label: &str) {
        let after = self.params();
        if before == after {
            return;
        }
        let command = self.tool == Tool::Fillet && before.fillet != after.fillet
            || self.tool == Tool::Chamfer && before.bevel != after.bevel
            || before.g2 != after.g2;
        let hist = if let Some(preview) = self.preview.as_mut().filter(|_| command) {
            &mut preview.history
        } else {
            &mut self.history
        };
        hist.commit(label, AtelierOp::SetParam(before, after), None, self.ws.now);
    }
    fn active_history(&self) -> &History<AtelierOp> {
        self.preview
            .as_ref()
            .filter(|p| !p.history.is_empty())
            .map_or(&self.history, |p| &p.history)
    }
    fn undo(&mut self, redo: bool) {
        if self.controls.iter().any(ScrubNumber::is_busy)
            || !matches!(self.gesture, viewport::Gesture::Idle)
        {
            return;
        }
        let h = self
            .preview
            .as_mut()
            .filter(|p| !p.history.is_empty())
            .map_or(&mut self.history, |p| &mut p.history);
        let Some(e) = (if redo { h.redo() } else { h.undo() }) else {
            return;
        };
        match e.ops[0].clone() {
            AtelierOp::SetParam(a, b) => {
                let mut p = self.params();
                let t = if redo { b } else { a };
                if a.fillet != b.fillet {
                    p.fillet = t.fillet
                }
                if a.bevel != b.bevel {
                    p.bevel = t.bevel
                }
                if a.extrude != b.extrude {
                    p.extrude = t.extrude
                }
                if a.instances != b.instances {
                    p.instances = t.instances
                }
                if a.g2 != b.g2 {
                    p.g2 = t.g2
                }
                self.restore(p)
            }
            AtelierOp::SetVisible(a, b) | AtelierOp::EditNodes(a, b) => {
                self.nodes = if redo { b } else { a };
                self.refresh();
            }
        }
    }
    fn edit(&mut self, action: &str, ids: &[String]) {
        if ids.is_empty() {
            return;
        }
        let before = self.nodes.clone();
        let mut pick = None;
        for n in &mut self.nodes {
            let hit = ids.contains(&n.id);
            match action {
                "isolate" if n.group != 3 => n.visible = hit,
                "isolate" if n.kind == "polar-array" => n.visible = hit,
                "hide" if hit => n.visible = !n.visible,
                "lock" if hit => n.locked = !n.locked,
                "focus" if hit => {
                    self.camera = Camera::default();
                    self.camera.pan[0] = -n.offset;
                }
                _ => (),
            }
        }
        if action == "delete" {
            self.nodes.retain(|n| n.locked || !ids.contains(&n.id));
        }
        if action == "duplicate" {
            for n in before
                .iter()
                .filter(|n| ids.contains(&n.id) && !n.locked && n.group == 0)
            {
                let mut copy = n.clone();
                let mut i = 1;
                while self.nodes.iter().any(|m| m.id == format!("{}-{i}", n.kind)) {
                    i += 1
                }
                copy.id = format!("{}-{i}", n.kind);
                copy.name = format!("{} {i}", n.name);
                copy.offset = i as f32 * 56.;
                pick = Some(copy.id.clone());
                self.nodes.push(copy);
            }
        }
        if before != self.nodes {
            let op = if action == "hide" || action == "isolate" {
                AtelierOp::SetVisible(before, self.nodes.clone())
            } else {
                AtelierOp::EditNodes(before, self.nodes.clone())
            };
            self.history.commit(action, op, None, self.ws.now);
            self.refresh();
            if let Some(id) = pick {
                self.select(&id)
            }
        }
    }
    fn action(&mut self, action: &str) {
        let ids = self.selected().map(String::from).collect::<Vec<_>>();
        self.edit(action, &ids)
    }
    fn sheet(&mut self) {
        self.blueprint_open = true;
        self.blueprint_sheet = 0;
    }
}
fn view(s: &Atelier, cx: &mut Cx<Atelier>) -> El {
    cx.keyboard_focus_only();
    let mut p = s.ws.paint(cx);
    p.m.row_h_compact = p.m.row_h_compact.max(28.);
    let (w, h) = cx.window_size();
    let mut layers = vec![];
    let sidebar = if s.ws.sidebar.open {
        s.ws.sidebar.width
    } else {
        0.
    };
    let size = [w - sidebar, h];
    let mut root = row().size(w, h).fill(p.spec.bg_panel);
    if sidebar > 0. {
        root = root.child(inspector::sidebar(s, p, h, cx, &mut layers));
    }
    let stage = viewport::build(s, p, size).children(hud::overlays(s, p, size, &mut layers));
    root = root.child(stage);
    blueprint::mount(s, p, &mut layers);
    if s.ws.palette.is_open() {
        let mut items: Vec<_> = TOOLS
            .into_iter()
            .map(|(tool, id, label, key, glyph)| {
                PaletteItem::new(id, label, "Modelling")
                    .keys(&[key])
                    .icon(glyph)
                    .subtitle(match tool {
                        Tool::Select => "Pick bodies or drag a selection box",
                        Tool::Sketch => "Draw a constrained 2D profile",
                        Tool::Fillet => "Round selected solid edges",
                        Tool::Chamfer => "Bevel edges at a set angle",
                        Tool::Array => "Repeat features around an axis",
                        Tool::Measure => "Inspect dimensions and distances",
                    })
            })
            .collect();
        items.extend(s.ws.appearance_items());
        CommandPalette::new(
            &s.ws.palette,
            items,
            |s: &mut Atelier| &mut s.ws.palette,
            |s, id, tx| {
                if let Some(t) = TOOLS.iter().find(|t| t.1 == id) {
                    s.activate(t.0)
                } else {
                    s.ws.run_builtin(id, tx);
                }
            },
        )
        .focus_return("search")
        .mount(p, &mut layers);
    }
    rune_kit::root(root, layers)
}
fn on_key(s: &mut Atelier, e: &KeyEvent, tx: &mut Tx) -> bool {
    if e.key == Key::Escape && s.cancel_drag() {
        return true;
    }
    if !matches!(s.gesture, viewport::Gesture::Idle) {
        return false;
    }
    if s.blueprint_open || s.menu.is_open() {
        return false;
    }
    let typing = tx.text_focused();
    let mut cmd = None;
    if s.ws
        .handle_key::<Atelier>(e, typing, tx, || "search".into(), |id, _| cmd = Some(id))
    {
        if let Some(t) = TOOLS.iter().find(|t| Some(t.1) == cmd) {
            s.activate(t.0)
        }
        return true;
    }
    if typing || s.ws.palette.is_open() {
        return false;
    }
    if e.is_command('z')
        || (e.mods.ctrl && matches!(&e.key,Key::Text(k) if k.eq_ignore_ascii_case("z")))
    {
        s.undo(e.mods.shift);
        return true;
    }
    let mut all = Selection::default();
    let ids: Vec<_> = s
        .nodes
        .iter()
        .filter(|n| n.group == 0 && n.visible && !n.locked)
        .map(|n| &n.id)
        .collect();
    if all.select_all_key(&ids, e, Default::default()) {
        s.tree.clear_selection();
        for id in all.picked {
            s.tree.set_selected(id, true)
        }
        return true;
    }
    match &e.key {
        Key::Escape if s.tool.command() => s.finish(false),
        Key::Escape => {
            s.tree.clear_selection();
            s.tool = Tool::Select
        }
        Key::Enter if s.tool.command() => s.finish(true),
        Key::Tab => s.ws.sidebar.toggle(),
        Key::Text(k) if !e.mods.ctrl && !e.mods.cmd && !e.mods.alt => {
            match k.to_ascii_lowercase().as_str() {
                " " => s.sheet(),
                "g" => s.snap = !s.snap,
                "i" => s.inspector_open = !s.inspector_open,
                "h" => s.action("hide"),
                "l" => s.action("lock"),
                "d" => s.action("duplicate"),
                "x" => s.action("delete"),
                "." => s.action("focus"),
                "0" => s.camera = Default::default(),
                "1" | "2" | "3" | "4" => s.camera.proj = VIEWS[(k.as_bytes()[0] - b'1') as usize],
                _ => return false,
            }
        }
        _ => return false,
    }
    true
}
fn poll(s: &mut Atelier, now: f64, tx: &mut Tx) -> bool {
    let [a, b, c, d] = &mut s.controls;
    s.ws.tick(now, tx, &mut [a, b, c, d, &mut s.hitstop, &mut s.tips])
}
pub fn spec() -> AppSpec<Atelier> {
    AppSpec {
        fonts: fonts::FONTS,
        families: fonts::FAMILIES,
        min_size: Some((1024., 720.)),
        on_key: Some(on_key),
        poll: Some(poll),
        scenes: &[
            ("viewport", |_| {}),
            ("fillet-active", |s| s.activate(Tool::Fillet)),
            ("blueprint-sheet", Atelier::sheet),
            ("outliner-context", |s| {
                for n in &mut s.nodes {
                    n.locked = n.kind == "clevis-rib";
                    n.visible = n.kind != "bolt-circle";
                }
                s.outliner_menu("boss-collar", rune::PointerPress { x: 238., y: 248. });
            }),
            ("palette", |s| {
                s.ws.palette.open();
                s.ws.palette.set_query("fil");
            }),
        ],
        ..AppSpec::new("Atelier", (1280., 800.), Atelier::default, view)
    }
}
pub fn app() -> rune::App<Atelier> {
    rune::App::new(spec()).prewarm_shaders(rune_ui::reactive_field::shaders())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hover_follows_the_row_across_its_trailing_controls() {
        let mut rt = app().headless_runtime((1280., 800.), rune::Env::new(true, 2.));
        rt.frame(0.);
        for key in ["boss-collar", "lock-boss-collar", "vis-boss-collar"] {
            let [x, y, w, h] = rt.presented(key).unwrap().0;
            rt.pointer_move(x + w / 2., y + h / 2.);
            rt.frame(0.02);
            assert_eq!(
                rt.state.hovered_node.as_deref(),
                Some("boss-collar"),
                "{key}"
            );
        }
        rt.pointer_move(620., 400.);
        rt.frame(0.02);
        assert!(rt.state.hovered_node.is_none());
    }

    #[test]
    fn edge_menu_stays_inside_the_narrowest_sidebar() {
        for &theme in DirectionTheme::VANGUARD {
            let mut s = Atelier::default();
            s.ws.set_theme(theme);
            s.ws.sidebar.width = 200.;
            s.outliner_menu(BASE, rune::PointerPress { x: 199., y: 220. });
            let mut rt = rune::Runtime::new(s, view, (1280., 800.), rune::Env::new(true, 2.));
            rt.frame(0.);
            rt.frame(1.);
            let [x, _, w, _] = rt.presented("delete").unwrap().0;
            assert!(x + w <= 200., "{theme:?} Delete ends at {}", x + w);
        }
    }
}
