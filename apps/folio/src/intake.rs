use super::*;
use rune::{FileDialogOptions, FileHandle, Live, RendererKind, ScrollSpec, el};
use rune_ui::{
    ScrubNumber, Slider, SplitPane, SplitState,
    prefs::History,
    reactive_field::{DropMotion, ReactiveDropZone},
};
const TYPES: &[&str] = &["csv", "pdf", "txt", "md", "wgsl"];
const NAMES: [&str; 4] = ["Scale", "Contrast", "Ink progress", "Opacity"];
const INITIAL: [f64; 4] = [1., 100., 62., 88.];
type Values = [f64; 4];
pub(super) struct Lab {
    pub motion: DropMotion,
    staged: Vec<FileHandle>,
    archive: Vec<FileHandle>,
    notice: String,
    pane: SplitState,
    controls: [ScrubNumber; 4],
    previous: Values,
    sliding: bool,
    history: [History<(usize, f64, f64)>; 3],
    point: Live<[f32; 2]>,
}
impl Default for Lab {
    fn default() -> Self {
        let controls = std::array::from_fn(|i| {
            let Some(n) = (if i == 0 {
                ScrubNumber::new(1., 1., 4., 0.05)
            } else {
                ScrubNumber::new(INITIAL[i], 0., 100., 1.)
            }) else {
                unreachable!("valid constant scrub ranges")
            };
            n.unit(if i == 0 { "×" } else { "%" })
                .default_value(INITIAL[i])
        });
        Self {
            motion: Default::default(),
            staged: vec![],
            archive: vec![],
            notice: String::new(),
            pane: SplitState::new(304., 274., 420.),
            controls,
            previous: INITIAL,
            sliding: false,
            history: Default::default(),
            point: Live::new([0.42, 0.34]),
        }
    }
}
impl Lab {
    pub fn stage_scene(&mut self) {
        self.stage(&[
            FileHandle::from_bytes(
                "context-length.csv",
                b"letters,bits\n1,4.76\n4,3.61\n16,2.75\n64,2.34\n256,2.19\n",
            ),
            FileHandle::from_bytes(
                "Shannon — reading notes.md",
                b"How many letters did a reader need to guess?",
            ),
            FileHandle::from_bytes(
                "warp.wgsl",
                include_bytes!("../../../crates/rune-ui/src/reactive_field/warp.wgsl").to_vec(),
            ),
        ]);
    }
    fn stage(&mut self, files: &[FileHandle]) {
        let mut skipped = 0;
        for f in files {
            if !f
                .extension()
                .is_some_and(|ext| TYPES.iter().any(|t| t.eq_ignore_ascii_case(ext)))
                || f.path().is_some_and(|path| {
                    self.staged
                        .iter()
                        .chain(&self.archive)
                        .any(|prev| prev.path() == Some(path))
                })
            {
                skipped += 1;
            } else {
                self.staged.push(f.clone());
            }
        }
        self.notice = if skipped > 0 {
            format!("Skipped {skipped} duplicate or unsupported files.")
        } else {
            String::new()
        };
    }
    fn record(&mut self, now: f64) {
        let next = self.controls.each_ref().map(ScrubNumber::value);
        for (i, value) in next.into_iter().enumerate() {
            if self.previous[i] != value {
                self.history[i.saturating_sub(1)].commit(
                    NAMES[i],
                    (i, self.previous[i], value),
                    None,
                    now,
                );
                self.previous[i] = value;
            }
        }
    }
    fn busy(&self) -> bool {
        self.sliding || self.controls.iter().any(ScrubNumber::is_busy)
    }
    fn history_index(page: &str) -> usize {
        match page {
            "ink" => 1,
            "optical" => 2,
            _ => 0,
        }
    }
    pub fn restore(&mut self, page: &str, redo: bool, now: f64) -> bool {
        if self.busy() {
            return false;
        }
        self.record(now);
        let history = &mut self.history[Self::history_index(page)];
        let step = if redo {
            history
                .redo()
                .and_then(|e| e.ops.last())
                .map(|op| (op.0, op.2))
        } else {
            history
                .undo()
                .and_then(|e| e.ops.first())
                .map(|op| (op.0, op.1))
        };
        if let Some((i, value)) = step {
            self.previous[i] = value;
            self.controls[i].set(value);
        }
        true
    }
    pub fn tick(&mut self, now: f64, tx: &mut Tx) -> bool {
        let busy = self.busy();
        for (i, n) in self.controls.iter_mut().enumerate() {
            n.tick(&format!("scrub-{i}"), tx);
        }
        let changed = !self.busy()
            && self
                .controls
                .iter()
                .zip(self.previous)
                .any(|(n, v)| n.value() != v);
        if changed {
            self.record(now);
        }
        self.motion.tick(now, tx) || changed || busy != self.busy()
    }
}
fn file_row(p: Paint, i: usize, file: &FileHandle, staged: bool) -> El {
    let ext = file.extension().unwrap_or_default().to_uppercase();
    let mut item = row()
        .w_full()
        .center_y()
        .gap(12.)
        .py(8.)
        .child(text(ext).w(44.).font(p.tag()).color(p.muted()))
        .child(
            text(file.name())
                .font(p.row_title())
                .color(p.text())
                .grow(1.)
                .min_w(0.)
                .shrink()
                .truncate(),
        );
    if let Some(bytes) = file.size() {
        item = item.child(
            text(if bytes < 1024 {
                format!("{bytes} B")
            } else {
                format!("{:.1} KB", bytes as f64 / 1024.)
            })
            .font(p.meta())
            .color(p.muted()),
        );
    }
    if staged {
        item = item.child(
            Button::new("Remove")
                .tone(ButtonTone::GhostMuted)
                .key(format!("remove-{i}"))
                .label(format!("Remove {}", file.name()))
                .on_press_tx(move |s: &mut Folio, tx| {
                    s.lab.staged.remove(i);
                    if tx.by_keys() {
                        tx.focus("zone", true);
                    }
                })
                .build(p),
        );
    }
    item
}
fn inspector(s: &Folio, p: Paint) -> El {
    let lab = &s.lab;
    let history = &lab.history[Lab::history_index(&s.page)];
    let tool = |redo: bool| {
        let (key, name, enabled) = if redo {
            ("redo", "Redo", history.can_redo())
        } else {
            ("undo", "Undo", history.can_undo())
        };
        Button::new(name)
            .key(key)
            .size(ButtonSize::Small)
            .tone(ButtonTone::GhostMuted)
            .disabled(!enabled || lab.busy())
            .on_press_tx(move |s: &mut Folio, tx| {
                s.lab.restore(&s.page, redo, tx.clock());
            })
            .build(p)
    };
    let mut panel = col()
        .key("inspector")
        .w_full()
        .px(14.)
        .py(32.)
        .gap(13.)
        .child(
            row()
                .center_y()
                .child(
                    text(if s.page == "intake" {
                        "Bayer warp"
                    } else {
                        "Parameters"
                    })
                    .font(p.strong())
                    .color(p.text()),
                )
                .child(el().grow(1.))
                .child(tool(false))
                .child(tool(true)),
        )
        .child(p.divider());
    let access: [fn(&mut Folio) -> &mut ScrubNumber; 4] = [
        |s| &mut s.lab.controls[0],
        |s| &mut s.lab.controls[1],
        |s| &mut s.lab.controls[2],
        |s| &mut s.lab.controls[3],
    ];
    for i in match s.page.as_str() {
        "ink" => 2..3,
        "optical" => 3..4,
        _ => 0..2,
    } {
        let n = &lab.controls[i];
        let scrub = n.build(p, &format!("scrub-{i}"), NAMES[i], access[i]);
        let slider = Slider::new(format!("slider-{i}"), n.value() as f32)
            .label(NAMES[i])
            .hide_label()
            .fill()
            .range(if i == 0 { 1.0..=4.0 } else { 0.0..=100.0 })
            .step(if i == 0 { 0.01 } else { 0.1 })
            .on_change_tx(move |s: &mut Folio, v, done, tx| {
                s.lab.sliding = !done;
                s.lab.controls[i].set((f64::from(v) * 1000.).round() / 1000.);
                if done {
                    s.lab.record(tx.clock());
                }
            })
            .on_cancel(move |s: &mut Folio| {
                s.lab.sliding = false;
                s.lab.controls[i].set(s.lab.previous[i]);
            })
            .build_themed(p);
        panel = panel.child(
            row()
                .w_full()
                .center_y()
                .gap(10.)
                .child(
                    text(if i == 2 { "Progress" } else { NAMES[i] })
                        .font(p.row_title())
                        .color(p.text())
                        .w(68.),
                )
                .child(el().grow(1.).min_w(0.).child(slider))
                .child(scrub.w(72.)),
        );
    }
    panel
}
fn intake(s: &Folio, p: Paint, renderer: RendererKind, mut main: El) -> El {
    let lab = &s.lab;
    let zone = ReactiveDropZone::new("zone", &lab.motion, |s: &mut Folio| &mut s.lab.motion)
        .field(
            lab.controls[0].value() as f32,
            lab.controls[1].value() as f32 / 100.,
        )
        .extensions(TYPES)
        .staged(lab.staged.len())
        .rows(
            col().children(
                lab.staged
                    .iter()
                    .enumerate()
                    .map(|(i, f)| file_row(p, i, f, true)),
            ),
        )
        .build(
            p,
            renderer,
            |_, tx| {
                tx.pick_files(
                    FileDialogOptions::new().filter("Research files", TYPES),
                    |s: &mut Folio, result, _| match result {
                        Ok(Some(files)) => s.lab.stage(&files),
                        Ok(None) => {}
                        Err(_) => {
                            s.lab.notice = "Unable to open picker. Drop files instead.".into()
                        }
                    },
                )
            },
            |s, files, _| s.lab.stage(files),
            |s, _| {
                let n = s.lab.staged.len();
                s.lab.archive.append(&mut s.lab.staged);
                s.lab.notice = format!("Added {n} to this session.");
            },
        );
    main = main.child(zone);
    if !lab.notice.is_empty() {
        main = main.child(text(&lab.notice).font(p.strong()).color(p.text()).wrap());
    }
    if !lab.archive.is_empty() {
        main = main
            .child(p.divider().key("files-rule"))
            .child(label(p, "Session files"))
            .children(
                lab.archive
                    .iter()
                    .enumerate()
                    .map(|(i, f)| file_row(p, i, f, false)),
            );
    }
    main
}
pub(super) fn view(s: &Folio, p: Paint, renderer: RendererKind, room: f32) -> El {
    let lab = &s.lab;
    let heading = match s.page.as_str() {
        "ink" => "Ink reveal",
        "optical" => "Optical specular",
        _ => "Asset intake",
    };
    let main = col()
        .key(format!("{}-scroll", s.page))
        .w_full()
        .h_full()
        .scroll(ScrollSpec::default())
        .px(if room > 900. { 42. } else { 22. })
        .py(if s.sidebar.open { 38. } else { 60. })
        .gap(24.)
        .child(title(p, heading, 42.));
    let specimen = el()
        .w_full()
        .h(if room < 740. { 256. } else { 486. })
        .clip_rounded(p.m.radii.sm);
    let main = match s.page.as_str() {
        "ink" => main.child(specimen.child(reactive_field::ink_in(
            p,
            renderer,
            lab.controls[2].value() as f32 / 100.,
        ))),
        "optical" => main.child(
            reactive_field::optical_surface_in(p, specimen, renderer, &lab.point)
                .opacity(lab.controls[3].value() as f32 / 100.),
        ),
        _ => intake(s, p, renderer, main),
    };
    let panel = inspector(s, p);
    if room < 740. {
        return main.child(panel);
    }
    SplitPane::new(
        "material-split",
        main,
        panel.h_full(),
        &lab.pane,
        |s: &mut Folio| &mut s.lab.pane,
    )
    .build(p)
}

#[test]
fn optical_pointer_updates_the_light_without_layout() {
    let mut rt = app().headless_runtime((1280., 800.), rune::Env::new(false, 1.25));
    rt.state.go("optical");
    rt.frame(0.);
    let [x, y, w, h] = rt
        .presented("light")
        .unwrap_or_else(|| panic!("missing surface"))
        .0;
    rt.pointer_move(x + w * 0.2, y + h * 0.2);
    rt.frame(0.02);
    rt.settle_all();
    rt.frame(0.02);
    let before = (rt.stats.rebuilds, rt.stats.relayouts);
    rt.pointer_move(x + w * 0.8, y + h * 0.8);
    rt.frame(0.02);
    assert!(
        rt.state
            .lab
            .point
            .get()
            .iter()
            .all(|v| (*v - 0.8).abs() < 0.01)
    );
    assert_eq!((rt.stats.rebuilds, rt.stats.relayouts), before);
}
