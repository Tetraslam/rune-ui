use crate::Result;
use rune::{Env, Key, KeyEvent, Runtime};
use rune_ui_showcase::App;
pub type Rt = Runtime<App>;
#[derive(Clone, Copy, Debug)]
pub struct Appearance {
    pub size: (f32, f32),
    pub scale: f32,
    pub dark: bool,
}
impl Default for Appearance {
    fn default() -> Self {
        Self {
            size: (1280., 800.),
            scale: 2.,
            dark: false,
        }
    }
}
impl Appearance {
    pub fn runtime(self) -> Rt {
        self.mount::<App>(CASES[0], false)
    }
    pub fn mount<S: Demo>(self, c: Case, reduced: bool) -> Runtime<S> {
        self.scene::<S>(c.scene::<S>(), reduced)
    }
    pub fn scene<S: Demo>(self, name: &str, reduced: bool) -> Runtime<S> {
        let env = Env::new(self.dark, self.scale);
        let spec = S::spec();
        let mut rt = S::app(spec).headless_runtime(self.size, env);
        rt.set_system_reduced_motion(reduced);
        if let Some((_, scene)) = S::spec().scenes.iter().find(|(k, _)| *k == name) {
            scene(&mut rt.state)
        }
        rt
    }
}
pub trait Demo: Sized + 'static {
    const ID: &'static str = "fixture";
    const CASES: &'static [Case];
    fn spec() -> rune::AppSpec<Self>;
    fn app(spec: rune::AppSpec<Self>) -> rune::App<Self> {
        rune::App::new(spec)
    }
    fn dismiss(_: &mut Runtime<Self>) {}
    fn state(&self) -> String {
        String::new()
    }
    fn verify(_: &Runtime<Self>, _: Case, _: usize) -> Option<&'static str> {
        None
    }
}
impl Demo for App {
    const ID: &'static str = "showcase";
    const CASES: &'static [Case] = &CASES;
    fn spec() -> rune::AppSpec<Self> {
        rune_ui_showcase::spec()
    }
    fn app(spec: rune::AppSpec<Self>) -> rune::App<Self> {
        rune_ui_showcase::app_with_spec(spec)
    }
    fn dismiss(rt: &mut Rt) {
        rt.update(|s, tx| s.toasts.dismiss(None, tx))
    }
    fn state(&self) -> String {
        format!(
            "{} {:?} {} {} {} {} {} {}",
            self.list.selected,
            self.list.picked,
            self.split.key(),
            self.run,
            self.settings.snippets,
            self.reply_open,
            self.dialog.is_some(),
            self.palette.is_open()
        )
    }
    fn verify(rt: &Rt, c: Case, t: usize) -> Option<&'static str> {
        c.checkpoint(rt, t)
    }
}
impl Demo for kaleidoscope::Library {
    const ID: &'static str = "kaleidoscope";
    const CASES: &'static [Case] = MEDIA;
    fn spec() -> rune::AppSpec<Self> {
        kaleidoscope::spec()
    }
    fn state(&self) -> String {
        format!(
            "{:?} {:?} {} {} {}",
            self.selected(),
            self.visible(),
            self.picked(),
            self.position(),
            self.playing()
        )
    }
    fn verify(rt: &Runtime<Self>, c: Case, t: usize) -> Option<&'static str> {
        match (c.name, t) {
            ("library", 8) if rt.state.selected() == Some(0) => Some("selection stayed at origin"),
            ("filter", 35) if rt.state.visible().len() >= 36 => Some("filter ineffective"),
            ("inspector", 46) if rt.presented("Close inspector").is_none() => {
                Some("inspector missing")
            }
            ("transport-scrub", 55) if rt.state.position() < 3600. => Some("seek did not commit"),
            ("queue", 55) if !matches!((rt.find("next-1"),rt.find("next-3")),(Some(a),Some(b)) if a.1<b.1) => {
                Some("queue reorder failed")
            }
            _ => None,
        }
    }
}
impl Demo for telemetry::App {
    const ID: &'static str = "telemetry";
    const CASES: &'static [Case] = OPS;
    fn spec() -> rune::AppSpec<Self> {
        telemetry::spec()
    }
    fn verify(rt: &Runtime<Self>, c: Case, t: usize) -> Option<&'static str> {
        match (c.name, t) {
            ("waterfall-expand", 25) if rt.presented("track-13").is_some() => {
                Some("collapse failed")
            }
            ("waterfall-expand", 62) if rt.presented("track-13").is_none() => Some("expand failed"),
            ("logs-stick-to-bottom", 7 | 160) if rt.scroll_at_bottom("tail-0") != Some(true) => {
                Some("tail not pinned")
            }
            ("logs-stick-to-bottom", 130) if rt.scroll_at_bottom("tail-0") != Some(false) => {
                Some("tail jumped")
            }
            ("halt-guard", 18) if rt.presented("approve").is_none() => Some("early halt"),
            ("halt-guard", 215)
                if rt.presented("lag-action").is_some() || rt.presented("approve").is_some() =>
            {
                Some("halt did not commit")
            }
            _ => None,
        }
    }
}
impl Demo for rune_ui_folio::Folio {
    const ID: &'static str = "folio";
    const CASES: &'static [Case] = DESK;
    fn spec() -> rune::AppSpec<Self> {
        rune_ui_folio::spec()
    }
    fn app(spec: rune::AppSpec<Self>) -> rune::App<Self> {
        rune::App::new(spec).prewarm_shaders(rune_ui::reactive_field::shaders())
    }
    fn verify(rt: &Runtime<Self>, c: Case, t: usize) -> Option<&'static str> {
        match (c.name, t) {
            ("essay", 23)
                if !rt.elements().iter().any(|e| {
                    e.key.as_deref() == Some("context-loss") && e.visible[3] > e.rect[3] * 0.8
                }) =>
            {
                Some("chart outside reading viewport")
            }
            ("scrub-history", 25 | 57 | 85)
                if !rt.elements().iter().any(|e| {
                    e.key.as_deref() == Some("scrub-2")
                        && e.label.as_deref()
                            == Some(if t == 57 {
                                "Ink progress: 62%"
                            } else {
                                "Ink progress: 77%"
                            })
                }) =>
            {
                Some("unexpected history value")
            }
            ("citation-hover-corridor", 52) if rt.presented("entropy-card").is_none() => {
                Some("nested citation missing")
            }
            ("intake-dropzone-hover-stage", 56) if rt.presented("remove-2").is_none() => {
                Some("staged files missing")
            }
            ("intake-dropzone-hover-stage", 104) if rt.presented("remove-2").is_some() => {
                Some("staged file not removed")
            }
            _ => None,
        }
    }
}
const ATELIER: &[Case] = &[
    Case {
        name: "viewport-marquee-snap",
        roi: "viewport-canvas",
        tape: &[
            (6, Move("viewport-canvas")),
            (12, HoverOnly("viewport-canvas", 32., -15.)),
            (18, Down("gizmo-fillet")),
            (20, DragBy(2., 0., false)),
            // 17pt past the deadband: 4.5 + 17 * 0.08 = 5.86, captured by the 6mm detent.
            (26, DragBy(18., 0., true)),
        ],
    },
    Case {
        name: "fillet-scrub-undo",
        roi: "command-card",
        tape: &[
            (6, Down("cmd-radius-value")),
            (14, DragBy(24., 0., true)),
            (30, Tap("undo")),
            (46, Tap("redo")),
            (62, Escape),
        ],
    },
    Case {
        name: "blueprint-quicklook",
        roi: "blueprint-look-panel",
        tape: &[
            (6, Char(" ")),
            (38, Right),
            (70, Right),
            (102, Left),
            (134, Escape),
        ],
    },
    Case {
        name: "outliner-toggle-context",
        roi: "outliner",
        tape: &[
            (6, Escape),
            (38, Tap("vis-base-flange")),
            (54, Tap("lock-boss-collar")),
        ],
    },
    Case {
        name: "palette-command",
        roi: "palette-panel",
        tape: &[(6, Enter)],
    },
];
impl Demo for ledger::Ledger {
    const ID: &'static str = "ledger";
    const CASES: &'static [Case] = &[
        Case {
            name: "formula-edit-recalc",
            roi: "B12",
            tape: &[
                (6, Tap("B12")),
                (12, Enter),
                (20, Char("=B2+22")),
                (36, Enter),
                (56, Tap("undo")),
                (76, Tap("redo")),
                (88, Leave),
            ],
        },
        Case {
            name: "range-selection-stats",
            roi: "B3",
            tape: &[
                (6, Down("B2")),
                (16, Move("B3")),
                (24, Up("B3")),
                (40, Tap("currency")),
                (64, Tap("undo")),
                (78, Leave),
            ],
        },
        Case {
            name: "sheet-switch-report",
            roi: "summary-panel",
            tape: &[
                (6, Tap("tab-training")),
                (22, Tap("tab-econ")),
                (36, Tap("D6")),
                (44, Char(" ")),
                (98, Escape),
                (158, Tap("tab-fleet")),
                (170, Leave),
            ],
        },
        Case {
            name: "reset-hold-guard",
            roi: "confirm",
            tape: &[
                (6, Tap("B12")),
                (12, Enter),
                (18, Char("36")),
                (24, Enter),
                (32, Tap("reset")),
                (80, Down("confirm")),
                (116, Up("confirm")),
                (144, Down("confirm")),
                (226, DragBy(0., 0., true)),
                (270, Tap("undo")),
                (282, Leave),
            ],
        },
    ];
    fn spec() -> rune::AppSpec<Self> {
        ledger::spec()
    }
    fn app(spec: rune::AppSpec<Self>) -> rune::App<Self> {
        rune::App::new(spec).prewarm_shaders(rune_ui::reactive_field::shaders())
    }
    fn state(&self) -> String {
        let sheet = self.sheet();
        format!(
            "{} {} {:?} {:?} {:?}",
            self.tab, self.active, sheet.raw, sheet.formats, sheet.values
        )
    }
    fn verify(r: &Runtime<Self>, c: Case, t: usize) -> Option<&'static str> {
        let s = &r.state;
        let sheet = s.sheet();
        match (c.name, t) {
            ("formula-edit-recalc", 28) if r.presented_focus_key() != Some("editor") => {
                Some("editor not focused")
            }
            ("formula-edit-recalc", 48 | 84) => {
                let total = (0..8)
                    .map(|i| sheet.values[11 + i * 6].number())
                    .sum::<Option<f64>>();
                (sheet.raw[67] != "=B2+22"
                    || sheet.values[9].number() != Some(378432.)
                    || total.is_none()
                    || sheet.values[59].number() != total)
                    .then_some("B12 did not recalculate compute and period spend")
            }
            ("formula-edit-recalc", 68) | ("reset-hold-guard", 260) => {
                (sheet != &ledger::model::Sheet::new(0)).then_some("original workbook not restored")
            }
            ("range-selection-stats", 32 | 52) => {
                let labels: Vec<_> = r
                    .elements()
                    .into_iter()
                    .filter(|e| !e.exiting)
                    .filter_map(|e| e.text)
                    .collect();
                let (sum, avg) = if t == 32 {
                    ("40", "20")
                } else {
                    ("$40", "$20")
                };
                (s.active != 13
                    || !labels.iter().any(|v| v == "B2:B3")
                    || !labels.ends_with(
                        &[
                            "Sum",
                            sum,
                            "Avg",
                            avg,
                            "Min",
                            &sheet.display(7),
                            "Max",
                            &sheet.display(13),
                            "Count",
                            "2",
                        ]
                        .map(String::from),
                    ))
                .then_some("range or aggregate status mismatch")
            }
            ("range-selection-stats", 74) if sheet != &ledger::model::Sheet::new(0) => {
                Some("undo did not restore range formats")
            }
            ("sheet-switch-report", 16) if s.tab != 1 => Some("training tab not selected"),
            ("sheet-switch-report", 86) if s.tab != 2 || r.presented("report-plot").is_none() => {
                Some("unit economics report missing")
            }
            ("sheet-switch-report", 154)
                if r.presented_focus_key() != Some("D6")
                    || r.presented("summary-panel").is_some() =>
            {
                Some("report did not restore cell focus")
            }
            ("sheet-switch-report", 168) if s.tab != 0 => Some("fleet tab not restored"),
            ("reset-hold-guard", 136 | 204)
                if sheet.raw[67] != "36" || r.presented("confirm").is_none() =>
            {
                Some("premature reset")
            }
            ("reset-hold-guard", 278)
                if sheet.raw[67] != "36" || r.presented("confirm").is_some() =>
            {
                Some("reset undo failed")
            }
            _ => None,
        }
    }
}
impl Demo for synth::Synth {
    const ID: &'static str = "synth";
    const CASES: &'static [Case] = &[
        Case {
            name: "knob-sweep-detent",
            roi: "pan",
            tape: &[
                (6, Down("pan")),
                (12, DragBy(0., 22., false)),
                (18, DragBy(0., 21., true)),
                (34, Down("pan")),
                (40, DragBy(0., -24., false)),
                (46, DragBy(0., -18., true)),
                (64, Tap("undo")),
                (84, Tap("redo")),
                (96, Leave),
            ],
        },
        Case {
            name: "step-matrix-paint",
            roi: "seq",
            tape: &[
                (6, Down("seq-5")),
                (14, Move("seq-7")),
                (20, Up("seq-7")),
                (36, Tap("pattern-1")),
                (56, Tap("pattern-0")),
                (68, Leave),
            ],
        },
        Case {
            name: "patch-sheet-quicklook",
            roi: "routing-panel",
            tape: &[(8, Escape), (72, Tap("patch")), (120, Escape), (132, Leave)],
        },
        Case {
            name: "panic-hold-guard",
            roi: "confirm",
            tape: &[
                (8, Down("confirm")),
                (40, Up("confirm")),
                (68, Down("confirm")),
                (150, DragBy(0., 0., true)),
                (190, Tap("undo")),
                (202, Dismiss),
                (212, Leave),
            ],
        },
    ];
    fn spec() -> rune::AppSpec<Self> {
        synth::spec()
    }
    fn app(spec: rune::AppSpec<Self>) -> rune::App<Self> {
        rune::App::new(spec).prewarm_shaders(rune_ui::reactive_field::shaders())
    }
    fn dismiss(rt: &mut Runtime<Self>) {
        rt.update(|s, tx| s.ws.toasts.dismiss(None, tx))
    }
    fn state(&self) -> String {
        let pads: [Option<u8>; 64] = std::array::from_fn(|i| self.grid().velocity(i / 16, i % 16));
        format!(
            "{} {} {} {pads:?}",
            self.bank,
            self.wave,
            self.knobs[4].value()
        )
    }
    fn verify(r: &Runtime<Self>, c: Case, t: usize) -> Option<&'static str> {
        let s = &r.state;
        let pan = s.knobs[4].value();
        match (c.name, t) {
            ("knob-sweep-detent", 24 | 72) if pan != -50. => Some("sweep/undo did not reach -50"),
            ("knob-sweep-detent", 52 | 90) if pan != 0. || s.knobs[4].is_dragging() => {
                Some("pan did not settle at center detent")
            }
            ("step-matrix-paint", 26 | 44 | 64) => {
                let bank = usize::from(t == 44);
                (s.bank != bank
                    || (5..8).any(|i| s.patterns[0].velocity(0, i) != Some(1))
                    || s.patterns[1].velocity(0, 5) != Some(0))
                .then_some("paint skipped a pad or leaked across banks")
            }
            ("patch-sheet-quicklook", 4 | 110) if r.presented("routing-panel").is_none() => {
                Some("routing panel missing")
            }
            ("patch-sheet-quicklook", 68 | 180)
                if r.presented_focus_key() != Some("patch")
                    || r.presented("routing-panel").is_some() =>
            {
                Some("patch focus not restored")
            }
            ("panic-hold-guard", 62 | 130)
                if s.grid().velocity(0, 0) != Some(2) || r.presented("confirm").is_none() =>
            {
                Some("pattern cleared before hold completed")
            }
            ("panic-hold-guard", 160)
                if (0..64).any(|i| s.grid().velocity(i / 16, i % 16) != Some(0))
                    || s.ws.toasts.is_empty() =>
            {
                Some("hold did not clear pattern")
            }
            ("panic-hold-guard", 200) if s.grid().velocity(0, 0) != Some(2) => {
                Some("undo did not restore pattern")
            }
            _ => None,
        }
    }
}
impl Demo for atelier::Atelier {
    const ID: &'static str = "atelier";
    const CASES: &'static [Case] = ATELIER;
    fn spec() -> rune::AppSpec<Self> {
        atelier::spec()
    }
    fn app(spec: rune::AppSpec<Self>) -> rune::App<Self> {
        rune::App::new(spec).prewarm_shaders(rune_ui::reactive_field::shaders())
    }
    fn state(&self) -> String {
        format!(
            "{:?} {} {} {} {} {} {}",
            self.tool,
            self.params().fillet,
            self.history.len(),
            self.blueprint_open,
            self.blueprint_sheet,
            self.visible("base-flange"),
            self.locked("boss-collar")
        )
    }
    fn verify(r: &Runtime<Self>, c: Case, t: usize) -> Option<&'static str> {
        let s = &r.state;
        let radius = s.params().fillet;
        match (c.name, t) {
            ("viewport-marquee-snap", 12) => {
                let Some(([_, _, w, h], ..)) = r.presented("viewport-canvas") else {
                    return Some("missing viewport canvas");
                };
                let [x, y] = s.cursor_screen.get();
                ((x - (w / 2. + 32.)).abs() > 0.5 || (y - (h / 2. - 15.)).abs() > 0.5)
                    .then_some("pure hover did not move the live crosshair")
            }
            ("viewport-marquee-snap", 26) if (s.hitstop.pulse > 0.) == r.reduced_motion() => {
                Some("snap pulse did not respect motion preference")
            }
            ("viewport-marquee-snap", 22) if radius != 4.5 || !s.history.is_empty() => {
                Some("gizmo moved inside deadband")
            }
            ("viewport-marquee-snap", 36) if radius != 6. || s.history.len() != 1 => {
                Some("expected one 6mm snap edit")
            }
            ("fillet-scrub-undo", 20 | 52) if radius != 7.5 => {
                Some("scrub/redo did not reach 7.5mm")
            }
            ("fillet-scrub-undo", 36) if radius != 4.5 => Some("undo did not restore radius"),
            ("fillet-scrub-undo", 106)
                if radius != 4.5 || r.presented("command-card").is_some() =>
            {
                Some("fillet preview not cancelled")
            }
            ("blueprint-quicklook", 30 | 62 | 94 | 126) => {
                let sheet = match t {
                    30 => 0,
                    94 => 2,
                    _ => 1,
                };
                (!s.blueprint_open
                    || s.blueprint_sheet != sheet
                    || r.presented(&format!("blueprint-sheet-{sheet}")).is_none())
                .then_some("wrong blueprint sheet")
            }
            ("blueprint-quicklook", 178)
                if s.blueprint_open || r.presented_focus_key() != Some("open-blueprint") =>
            {
                Some("blueprint did not return focus")
            }
            ("outliner-toggle-context", 4 | 32) if s.menu.is_open() != (t == 4) => {
                Some("wrong context menu state")
            }
            ("outliner-toggle-context", 44 | 60) if s.visible("base-flange") => {
                Some("flange not hidden")
            }
            ("outliner-toggle-context", 60) if !s.locked("boss-collar") => {
                Some("collar not locked")
            }
            ("palette-command", 36)
                if s.tool != atelier::Tool::Fillet || r.presented("command-card").is_none() =>
            {
                Some("Fillet Edges did not open command card")
            }
            _ => None,
        }
    }
}
impl Demo for deck::Deck {
    const ID: &'static str = "deck";
    const CASES: &'static [Case] = &[
        Case {
            name: "triage-move-undo",
            roi: "RUN-418",
            tape: &[
                (6, Down("RUN-418")),
                (14, Move("lane-2")),
                (30, Up("lane-2")),
                (72, Tap("undo")),
                (110, Leave),
            ],
        },
        Case {
            name: "filter-priority-search",
            roi: "triage-1",
            tape: &[
                (6, Tap("tag-perf")),
                (32, Tap("clear")),
                (60, Tap("triage-2")),
                (82, Char("/")),
                (96, Char("run-419")),
                (126, Escape),
                (150, Tap("clear")),
                (178, Leave),
            ],
        },
        Case {
            name: "cycle-summary-sheet",
            roi: "cycle-panel",
            tape: &[
                (40, Escape),
                (92, Right),
                (116, Char(" ")),
                (166, Tap("cycle-close")),
                (220, Leave),
            ],
        },
        Case {
            name: "archive-hold-guard",
            roi: "confirm",
            tape: &[
                (42, Down("confirm")),
                (62, Up("confirm")),
                (100, Down("confirm")),
                (172, DragBy(0., 0., true)),
                (226, Tap("undo")),
                (254, Leave),
            ],
        },
    ];
    fn spec() -> rune::AppSpec<Self> {
        deck::spec()
    }
    fn state(&self) -> String {
        format!(
            "{:?} {:?} {:?}",
            self.issues(),
            self.selected(),
            self.visible().map(|i| i.id).collect::<Vec<_>>()
        )
    }
    fn verify(rt: &Runtime<Self>, c: Case, t: usize) -> Option<&'static str> {
        let s = &rt.state;
        let selected = s.selected().map(|i| (i.id, i.lane));
        let focus = rt.presented_focus_key();
        let ok = match (c.name, t) {
            ("triage-move-undo", 24) => s.target() == Some(2) && selected == Some((418, 1)),
            ("triage-move-undo", 58) => selected == Some((418, 2)) && s.target().is_none(),
            ("triage-move-undo", 102) => selected == Some((418, 1)) && focus == Some("RUN-418"),
            ("filter-priority-search", 22) => s.visible().map(|i| i.id).eq([418]),
            ("filter-priority-search", 74) => {
                s.visible().count() == 5 && s.visible().all(|i| i.priority == 1)
            }
            ("filter-priority-search", 114) => {
                s.visible().map(|i| i.id).eq([419]) && focus == Some("search-input")
            }
            ("filter-priority-search", 174) => s.visible().count() == 15,
            ("cycle-summary-sheet", 84) => focus == Some("RUN-418"),
            ("cycle-summary-sheet", 152) => {
                selected == Some((414, 2)) && rt.presented("total-rule").is_some()
            }
            ("cycle-summary-sheet", 218) => {
                focus == Some("RUN-414") && rt.presented("cycle-panel").is_none()
            }
            ("archive-hold-guard", 90 | 164) => {
                s.issues().len() == 15 && rt.presented("confirm").is_some()
            }
            ("archive-hold-guard", 220) => {
                s.issues().len() == 11
                    && s.issues().iter().all(|i| i.lane != 3)
                    && rt.presented("confirm").is_none()
            }
            ("archive-hold-guard", 250) => s.issues() == Self::default().issues(),
            _ => return None,
        };
        (!ok).then_some("Deck state or focus diverged")
    }
}
impl Demo for loom::Loom {
    const ID: &'static str = "loom";
    const CASES: &'static [Case] = &[
        Case {
            name: "node-traverse-inspect",
            roi: "inspector",
            tape: &[
                (6, Right),
                (22, Char("j")),
                (38, Tap("downstream")),
                (58, Tap("bypass")),
                (86, Tap("undo")),
                (108, Leave),
            ],
        },
        Case {
            name: "param-scrub-flashattn",
            roi: "batch",
            tape: &[
                (6, Down("batch")),
                (12, DragBy(8., 0., false)),
                (18, DragBy(8., 0., true)),
                (42, Tap("flash")),
                (70, Tap("checkpoint")),
                (90, Leave),
            ],
        },
        Case {
            name: "preset-moe-memory-sheet",
            roi: "tab-moe",
            tape: &[
                (6, Tap("tab-moe")),
                (42, Char(" ")),
                (100, Escape),
                (146, Leave),
            ],
        },
        Case {
            name: "reset-hold-guard",
            roi: "reset",
            tape: &[
                (6, Tap("flash")),
                (28, Tap("reset")),
                (76, Down("confirm")),
                (96, Up("confirm")),
                (132, Down("confirm")),
                (204, Up("confirm")),
                (256, Tap("undo")),
                (272, Leave),
            ],
        },
    ];
    fn spec() -> rune::AppSpec<Self> {
        loom::spec()
    }
    fn state(&self) -> String {
        format!("{} {:?} {:?}", self.selected, self.model().cfg, self.pos)
    }
    fn verify(rt: &Runtime<Self>, c: Case, t: usize) -> Option<&'static str> {
        let s = &rt.state;
        let cfg = || s.model().cfg;
        let ok = match (c.name, t) {
            ("node-traverse-inspect", 12) => {
                s.selected == 4 && rt.presented_focus_key() == Some("out")
            }
            ("node-traverse-inspect", 28) => s.selected == 5,
            ("node-traverse-inspect", 48) => s.selected == 6 && rt.presented("bypass").is_some(),
            ("node-traverse-inspect", 66) => cfg().bypass[6] && s.model().nodes[6].flops == 0,
            ("node-traverse-inspect", 96) => !cfg().bypass[6] && s.model().nodes[6].flops > 0,
            ("param-scrub-flashattn", 30) => cfg().dims[0] > 2 && cfg().flash,
            ("param-scrub-flashattn", 54) => !cfg().flash && s.model().nodes[3].hbm(),
            ("param-scrub-flashattn", 78) => cfg().checkpoint && !cfg().flash,
            ("preset-moe-memory-sheet", 24) => {
                cfg() == loom::graph::Config::preset(1) && s.selected == 6
            }
            ("preset-moe-memory-sheet", 84) => rt.presented("total-rule").is_some(),
            ("preset-moe-memory-sheet", 144) => {
                rt.presented("memory-panel").is_none() && rt.presented_focus_key() == Some("mlp")
            }
            ("reset-hold-guard", 120 | 202) => !cfg().flash && rt.presented("confirm").is_some(),
            ("reset-hold-guard", 250) => {
                cfg() == loom::graph::Config::preset(0) && rt.presented("confirm").is_none()
            }
            ("reset-hold-guard", 264) => !cfg().flash,
            _ => return None,
        };
        (!ok).then_some("Loom state or focus diverged")
    }
}
impl Demo for meridian::Meridian {
    const ID: &'static str = "meridian";
    const CASES: &'static [Case] = &[
        Case {
            name: "unified-hunk-nav",
            roi: "patch",
            tape: &[(6, Char("n")), (54, Char("p"))],
        },
        Case {
            name: "split-toggle",
            roi: "views",
            tape: &[(6, Tap("tab-split")), (52, Char("u")), (58, Leave)],
        },
        Case {
            name: "inline-comment-reply",
            roi: "thread-0",
            tape: &[
                (6, Char("c")),
                (20, Char("Pinned to the tile origin.")),
                (42, Enter),
            ],
        },
        Case {
            name: "merge-hold-guard",
            roi: "confirm",
            tape: &[
                (6, Down("confirm")),
                (30, Up("confirm")),
                (64, Down("confirm")),
                (132, Up("confirm")),
                (196, Tap("toast-region/close")),
                (208, Leave),
            ],
        },
    ];
    fn spec() -> rune::AppSpec<Self> {
        meridian::spec()
    }
    fn verify(rt: &Runtime<Self>, c: Case, t: usize) -> Option<&'static str> {
        let count = |text: &str| {
            rt.elements()
                .iter()
                .filter(|e| !e.exiting && e.text.as_deref() == Some(text))
                .count()
        };
        match (c.name, t) {
            ("unified-hunk-nav", 12 | 60)
                if count(if t == 12 { "Hunk 2 / 2" } else { "Hunk 1 / 2" }) == 0 =>
            {
                Some("hunk navigation failed")
            }
            ("split-toggle", 12 | 56)
                if count("    let ink = p.spec.accent;") != if t == 12 { 2 } else { 1 } =>
            {
                Some("wrong diff columns")
            }
            ("inline-comment-reply", 12) if rt.presented_focus_key() != Some("reply-0") => {
                Some("draft not focused")
            }
            ("inline-comment-reply", 48)
                if !rt.elements().iter().any(|e| {
                    !e.exiting
                        && e.key.as_deref() == Some("message-0-0")
                        && e.text.as_deref() == Some("Pinned to the tile origin.")
                }) =>
            {
                Some("reply not posted")
            }
            ("merge-hold-guard", 50 | 132)
                if rt.presented("confirm").is_none() || rt.presented("merged").is_some() =>
            {
                Some("early merge")
            }
            ("merge-hold-guard", 150) if rt.presented("merged").is_none() => {
                Some("merge not committed")
            }
            _ => None,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub enum Action {
    HoverOnly(&'static str, f32, f32),
    Enter,
    Move(&'static str),
    Leave,
    Down(&'static str),
    Up(&'static str),
    Tap(&'static str),
    Char(&'static str),
    Escape,
    Next,
    Dismiss,
    Wheel(f32),
    Scroll(&'static str, f32),
    Reveal(&'static str, &'static str),
    Left,
    Right,
    Drag(&'static str, f32, f32, bool),
    // Relative to the last pointer sample, independent of a moving handle or pressed bevel.
    DragBy(f32, f32, bool),
}
use Action::*;
#[derive(Clone, Copy)]
pub struct Case {
    pub name: &'static str,
    pub roi: &'static str,
    pub tape: &'static [(usize, Action)],
}
pub const CASES: [Case; 9] = [
    Case {
        name: "hover",
        roi: "row-rack",
        tape: &[(6, Move("row-rack")), (42, Leave)],
    },
    Case {
        name: "button",
        roi: "compose",
        tape: &[
            (6, Move("compose")),
            (15, Down("compose")),
            (32, Up("compose")),
            (78, Escape),
        ],
    },
    Case {
        name: "tab",
        roi: "splits",
        tape: &[(6, Tap("tab-notices")), (54, Tap("tab-people"))],
    },
    Case {
        name: "list",
        roi: "mail-scroll",
        tape: &[
            (6, Next),
            (12, Next),
            (18, Next),
            (24, Next),
            (30, Next),
            (36, Next),
            (42, Next),
            (48, Next),
            (52, Wheel(-10.)),
            (54, Wheel(-22.)),
            (56, Wheel(-36.)),
            (58, Wheel(-23.)),
            (60, Wheel(-10.)),
            (62, Wheel(-3.)),
        ],
    },
    Case {
        name: "reply",
        roi: "reader-foot",
        tape: &[
            (6, Move("row-rack")),
            (18, Char("r")),
            // Leave the focused text editor, then close the reply.
            (72, Escape),
            (80, Escape),
            (84, Leave),
        ],
    },
    Case {
        name: "modal",
        roi: "compose-fields",
        tape: &[(6, Char("c")), (66, Escape)],
    },
    Case {
        name: "toast",
        roi: "toast",
        tape: &[(6, Char("e")), (72, Dismiss)],
    },
    Case {
        name: "runs",
        roi: "runs-scroll",
        tape: &[(6, Next), (24, Next), (45, Char("v"))],
    },
    Case {
        name: "settings",
        roi: "snippets",
        tape: &[(6, Char(",")), (56, Tap("snippets/switch"))],
    },
];
const MEDIA: &[Case] = &[
    Case {
        name: "library",
        roi: "grid",
        tape: &[
            (6, Next),
            (16, Right),
            (32, Move("film-2")),
            (48, HoverOnly("film-2", 6., 4.)),
            (64, Leave),
        ],
    },
    Case {
        name: "filter",
        roi: "grid",
        tape: &[
            (6, Char("/")),
            (20, Char("a")),
            (23, Char("r")),
            (52, Escape),
        ],
    },
    Case {
        name: "inspector",
        roi: "grid",
        tape: &[(6, Char("i")), (52, Tap("Close inspector"))],
    },
    Case {
        name: "queue",
        roi: "next-3",
        tape: &[
            (6, Down("reorder-3")),
            (9, Drag("reorder-3", 0., 60., false)),
            (11, Drag("reorder-3", 0., 60., true)),
            (64, Escape),
            (65, Leave),
        ],
    },
    Case {
        name: "transport-scrub",
        roi: "timeline",
        tape: &[
            (6, Down("timeline")),
            (12, Drag("timeline", 35., 0., false)),
            (24, Drag("timeline", 70., 0., true)),
            (60, Leave),
        ],
    },
];
const OPS: &[Case] = &[
    Case {
        name: "rest",
        roi: "journal",
        tape: &[(6, Move("journal")), (42, Leave)],
    },
    Case {
        name: "alarm",
        roi: "lag-action",
        tape: &[(6, Tap("lag-action")), (64, Escape)],
    },
    Case {
        name: "waterfall-expand",
        roi: "track-12",
        tape: &[
            (6, Tap("track-12")),
            (14, Left),
            (46, Tap("track-12")),
            (68, Leave),
        ],
    },
    Case {
        name: "logs-stick-to-bottom",
        roi: "tail-0",
        tape: &[
            (12, Scroll("tail-0", 260.)),
            (140, Tap("jump")),
            (170, Leave),
        ],
    },
    Case {
        name: "halt-guard",
        roi: "approve",
        tape: &[
            (6, Tap("lag-action")),
            (14, Tap("approve")),
            (142, Down("approve")),
            (210, Up("approve")),
        ],
    },
];
const DESK: &[Case] = &[
    Case {
        name: "essay",
        roi: "context-loss",
        tape: &[
            (6, Reveal("read-essay", "context-loss")),
            (22, Move("context-loss")),
            (43, Leave),
        ],
    },
    Case {
        name: "citation-hover-corridor",
        roi: "shannon-trigger",
        tape: &[
            (6, Move("shannon-trigger")),
            (30, Drag("shannon-trigger", 4., 15., false)),
            (44, Move("entropy-trigger")),
            (72, Escape),
            (84, Escape),
            (88, Leave),
        ],
    },
    Case {
        name: "intake-dropzone-hover-stage",
        roi: "zone",
        tape: &[(6, Move("zone")), (64, Tap("remove-1")), (108, Leave)],
    },
    Case {
        name: "scrub-history",
        roi: "scrub-2",
        tape: &[
            (6, Down("scrub-2")),
            (12, Drag("scrub-2", 25., 0., false)),
            (18, Drag("scrub-2", 60., 0., true)),
            (48, Tap("undo")),
            (74, Tap("redo")),
        ],
    },
    Case {
        name: "optical-hover",
        roi: "light",
        tape: &[
            (6, Move("light")),
            (30, HoverOnly("light", -30., -24.)),
            (31, HoverOnly("light", 30., 24.)),
            (54, Leave),
        ],
    },
];
impl Case {
    pub fn scene<S: Demo>(self) -> &'static str {
        if S::ID == "loom" {
            return "graph";
        }
        match self.name {
            "triage-move-undo" => "board",
            "filter-priority-search" => "triage-filter",
            "cycle-summary-sheet" => "cycle-sheet",
            "archive-hold-guard" => "archive-guard",
            "formula-edit-recalc"
            | "range-selection-stats"
            | "sheet-switch-report"
            | "reset-hold-guard" => "sheet",
            "knob-sweep-detent" | "step-matrix-paint" => "studio",
            "patch-sheet-quicklook" => "patch-sheet",
            "panic-hold-guard" => "panic-guard",
            "viewport-marquee-snap" | "blueprint-quicklook" => "viewport",
            "fillet-scrub-undo" => "fillet-active",
            "outliner-toggle-context" => "outliner-context",
            "palette-command" => "palette",
            "optical-hover" => "optical",
            "merge-hold-guard" => "merge-guard",
            "inline-comment-reply" => "split",
            "unified-hunk-nav" | "split-toggle" => "unified",
            "runs" => "running",
            "library" | "filter" | "inspector" | "transport-scrub" => "library",
            "queue" => "queue",
            "rest" => "rest",
            "alarm" | "halt-guard" => "alarm",
            "waterfall-expand" => "waterfall",
            "logs-stick-to-bottom" => "logs",
            "essay" | "citation-hover-corridor" => "essay",
            "intake-dropzone-hover-stage" => "intake-staged",
            "scrub-history" => "ink",
            _ => "view",
        }
    }
    pub fn end(self) -> usize {
        self.tape[self.tape.len() - 1].0 + 48
    }
    pub fn actions(self, tick: usize, fps: usize) -> impl Iterator<Item = Action> {
        self.tape
            .iter()
            .filter(move |(at, _)| (*at * fps).div_ceil(120) == tick)
            .map(|(_, a)| *a)
    }
}
pub fn key<S: 'static>(rt: &mut Runtime<S>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Default::default(),
    });
}
pub fn center<S: 'static>(rt: &Runtime<S>, k: &str) -> Result<(f32, f32)> {
    if let Some((parent, key)) = k.split_once('/') {
        let node = rt
            .elements()
            .into_iter()
            .find(|e| {
                !e.exiting
                    && e.key.as_deref() == Some(key)
                    && e.path.split('/').any(|s| s == parent)
            })
            .ok_or_else(|| format!("missing target {k}"))?;
        let [x, y, w, h] = node.rect;
        return Ok((x + w / 2., y + h / 2.));
    }
    // A scrolled card's layout center may be outside its viewport.
    rt.core().find_shown(k)
}
pub fn dispatch<S: Demo>(rt: &mut Runtime<S>, a: Action) -> Result {
    match a {
        Move(k) | Down(k) | Up(k) | Tap(k) => {
            let (x, y) = center(rt, k)?;
            rt.pointer_move(x, y);
            if matches!(a, Down(_) | Tap(_)) {
                rt.pointer_down(x, y)
            }
            if matches!(a, Up(_) | Tap(_)) {
                rt.pointer_up(x, y)
            }
        }
        Enter => key(rt, Key::Enter),
        HoverOnly(k, dx, dy) => {
            let (x, y) = center(rt, k)?;
            rt.pointer_move(x + dx, y + dy);
        }
        Leave => rt.pointer_leave(),
        Char(c) => key(rt, Key::Text(c.into())),
        Escape => key(rt, Key::Escape),
        Next => key(rt, Key::Down),
        Wheel(dy) => {
            let (x, y) = center(rt, "mail-scroll")?;
            rt.wheel(x, y, dy)
        }
        Dismiss => S::dismiss(rt),
        Left => key(rt, Key::Left),
        Right => key(rt, Key::Right),
        Reveal(viewport, key) => {
            // Narrow layouts stack the marginalia above the chart. Wheel by
            // the measured distance rather than aiming at an offscreen hit.
            let (x, y) = center(rt, viewport)?;
            let [_, top, _, h] = rt.presented(key).ok_or(key)?.0;
            let dy = y - (top + h / 2.);
            rt.pointer_move(x, y);
            rt.wheel(x, y, dy);
        }
        Scroll(k, d) => {
            let (x, y) = center(rt, k)?;
            rt.pointer_move(x, y);
            rt.wheel(x, y, d)
        }
        Drag(_, dx, dy, release) | DragBy(dx, dy, release) => {
            let (x, y) = if let Drag(k, ..) = a {
                center(rt, k)?
            } else {
                rt.pointer().ok_or("relative drag without a pointer")?
            };
            rt.pointer_move(x + dx, y + dy);
            if release {
                rt.pointer_up(x + dx, y + dy)
            }
        }
    }
    Ok(())
}

// Verify the input actually reached the intended layer, even if layout and ink look fine.
impl Case {
    pub fn checkpoint(self, rt: &Rt, tick: usize) -> Option<&'static str> {
        let s = &rt.state;
        let (ok, msg) = match (self.name, tick) {
            ("settings", 57) => (!s.settings.snippets, "switch did not toggle"),
            ("runs", 26) => (s.run != 0, "run selection did not move"),
            ("reply", 19) => (s.reply_open, "reply did not open"),
            ("reply", 85) => (!s.reply_open, "reply stayed open"),
            ("modal", 7) | ("button", 33) => (s.dialog.is_some(), "compose did not open"),
            ("modal", 67) | ("button", 79) => (s.dialog.is_none(), "compose stayed open"),
            ("toast", 7) => (!s.toasts.is_empty(), "archive produced no toast"),
            ("toast", 105) => (s.toasts.is_empty(), "toast stayed open"),
            ("tab", 7) => (s.split.key() == "notices", "notices tab not selected"),
            ("tab", 55) => (s.split.key() == "people", "people tab not selected"),
            ("list", 49) => (s.list.selected == 8, "list navigation did not reach row 8"),
            ("list", 64) => (
                rt.scroll_offset_f64("mail-scroll")
                    .is_some_and(|(_, y)| y > 0.),
                "list did not scroll",
            ),
            _ => return None,
        };
        (!ok).then_some(msg)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clipped_poster_hover_starts_inside_the_grid() {
        let case = MEDIA[0];
        let mut rt = Appearance {
            scale: 1.25,
            dark: true,
            ..Default::default()
        }
        .mount::<kaleidoscope::Library>(case, false);
        rt.frame(0.);
        for t in 0..32 {
            for a in case.actions(t, 120) {
                dispatch(&mut rt, a).unwrap();
            }
            rt.frame(1. / 120.);
        }
        let [x, y, w, h] = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("film-2"))
            .unwrap()
            .visible;
        let (cx, cy) = center(&rt, "film-2").unwrap();
        assert!((x..x + w).contains(&cx) && (y..y + h).contains(&cy));
    }
    #[test]
    fn tapes_reach_their_targets() {
        exercise::<deck::Deck>();
        exercise::<loom::Loom>();
        exercise::<ledger::Ledger>();
        exercise::<synth::Synth>();
        exercise::<atelier::Atelier>();
        exercise::<meridian::Meridian>();
        exercise::<App>();
        exercise::<kaleidoscope::Library>();
        exercise::<telemetry::App>();
        exercise::<rune_ui_folio::Folio>();
    }
    fn exercise<S: Demo>() {
        for &c in S::CASES {
            assert!(S::spec().scenes.iter().any(|(k, _)| *k == c.scene::<S>()));
            let mut rt = Appearance::default().mount::<S>(c, false);
            rt.frame(0.);
            for t in 0..=c.end() + 48 {
                for a in c.actions(t, 120) {
                    dispatch(&mut rt, a).unwrap()
                }
                rt.frame(if t == 0 { 0. } else { 1. / 120. });
                if let Some(reason) = S::verify(&rt, c, t) {
                    panic!("{} @{t}: {reason}", c.name)
                }
            }
        }
    }
}
