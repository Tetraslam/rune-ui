use super::*;
use rune::{FileDialogOptions, FileHandle, Live, RendererKind, ScrollSpec, el};
use rune_ui::{
    FactRow, ScrubNumber, Slider, SplitPane, SplitState,
    prefs::History,
    reactive_field::{DropMotion, ReactiveDropZone},
};
const TYPES: &[&str] = &["csv", "pdf", "txt", "md", "wgsl"];
const NAMES: [&str; 4] = ["Scale", "Contrast", "Ink progress", "Wash intensity"];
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
    history: History<(Values, Values)>,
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
            n
        });
        Self {
            motion: Default::default(),
            staged: vec![],
            archive: vec![],
            notice: String::new(),
            pane: SplitState::new(306., 260., 420.),
            controls,
            previous: INITIAL,
            sliding: false,
            history: History::default(),
            point: Live::new([0.42, 0.34]),
        }
    }
}
impl Lab {
    pub fn examples(&mut self) {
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
        if let Some(i) = (0..4).find(|&i| self.previous[i] != next[i]) {
            self.history
                .commit(NAMES[i], (self.previous, next), None, now);
            self.previous = next;
        }
    }
    fn busy(&self) -> bool {
        self.sliding || self.controls.iter().any(ScrubNumber::is_busy)
    }
    pub fn restore(&mut self, redo: bool, now: f64) -> bool {
        if self.busy() {
            return false;
        }
        self.record(now);
        let step = if redo {
            self.history
                .redo()
                .and_then(|e| e.ops.last())
                .map(|op| op.1)
        } else {
            self.history
                .undo()
                .and_then(|e| e.ops.first())
                .map(|op| op.0)
        };
        if let Some(values) = step {
            self.previous = values;
            for (n, v) in self.controls.iter_mut().zip(values) {
                n.set(v);
            }
        }
        true
    }
    pub fn tick(&mut self, now: f64, tx: &mut Tx) -> bool {
        let busy = self.busy();
        for (i, n) in self.controls.iter_mut().enumerate() {
            n.tick(&format!("scrub-{i}"), tx);
        }
        if !self.busy() {
            self.record(now);
        }
        self.motion.tick(now, tx) || busy != self.busy()
    }
}
fn file_row(p: Paint, i: usize, file: &FileHandle, staged: bool) -> El {
    let ext = file.extension().unwrap_or_default().to_uppercase();
    let c = match ext.as_str() {
        "CSV" => p.success(),
        "WGSL" => p.accent(),
        _ => p.warning(),
    };
    let mut item = row()
        .w_full()
        .center_y()
        .gap(12.)
        .py(8.)
        .child(
            el().size(44., 36.)
                .center()
                .fill(c.alpha(0.13))
                .radius(5.)
                .child(text(ext).font(p.tag()).color(c)),
        )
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
fn inspector(s: &Folio, p: Paint, renderer: RendererKind) -> El {
    let lab = &s.lab;
    let mut panel = col()
        .key("inspector")
        .scroll(ScrollSpec::default())
        .w_full()
        .h_full()
        .px(22.)
        .py(28.)
        .gap(13.)
        .child(
            row()
                .center_y()
                .child(label(p, "Inspector"))
                .child(el().grow(1.))
                .child(action(p, "undo", "Undo", |s, tx| {
                    s.lab.restore(false, tx.clock());
                }))
                .child(action(p, "redo", "Redo", |s, tx| {
                    s.lab.restore(true, tx.clock());
                })),
        )
        .child(p.divider());
    let access: [fn(&mut Folio) -> &mut ScrubNumber; 4] = [
        |s| &mut s.lab.controls[0],
        |s| &mut s.lab.controls[1],
        |s| &mut s.lab.controls[2],
        |s| &mut s.lab.controls[3],
    ];
    for (i, n) in lab.controls.iter().enumerate() {
        let specimen = el().w_full().h(98.).clip_rounded(p.m.radii.sm);
        if i == 0 {
            panel = panel.child(title(p, "Bayer warp", 22.));
        }
        if i == 2 {
            panel = panel
                .child(p.divider().key("ink-rule"))
                .child(label(p, "Ink reveal"))
                .child(specimen.child(reactive_field::ink(renderer, n.value() as f32 / 100.)));
        } else if i == 3 {
            panel = panel
                .child(p.divider().key("light-rule"))
                .child(label(p, "Optical specular"))
                .child(
                    reactive_field::optical_surface(
                        specimen,
                        renderer,
                        &lab.point,
                        p.reduced_motion,
                    )
                    .opacity(n.value() as f32 / 100.),
                );
        }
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
            .build(p.k);
        panel = panel.child(
            col()
                .gap(2.)
                .child(
                    row()
                        .center_y()
                        .child(text(NAMES[i]).font(p.row_title()).color(p.text()).grow(1.))
                        .child(scrub.w(74.)),
                )
                .child(slider),
        );
    }
    panel.child(
        text("Shift-drag a value for fine control. Double-click to reset.")
            .font(p.description())
            .color(p.muted())
            .wrap(),
    )
}
pub(super) fn view(s: &Folio, p: Paint, renderer: RendererKind, room: f32) -> El {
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
    let mut main = col()
        .key("intake-scroll")
        .w_full()
        .h_full()
        .scroll(ScrollSpec::default())
        .px(if room > 900. { 42. } else { 22. })
        .py(38.)
        .gap(20.)
        .child(
            row()
                .center_y()
                .child(label(p, "Vault    /    Local session"))
                .child(el().grow(1.))
                .child(action(p, "read", "Back to essay", |s, _| s.go("essay"))),
        )
        .child(p.divider())
        .child(title(p, "Asset intake", 48.))
        .child(
            text("Review sources for The price of a bit before adding them to this session.")
                .font(p.reading())
                .wrap()
                .color(p.muted()),
        )
        .child(zone);
    if !lab.notice.is_empty() {
        main = main.child(text(&lab.notice).font(p.strong()).color(p.text()).wrap());
    }
    if lab.staged.is_empty() || !lab.archive.is_empty() {
        let mut files = FactRow::new(
            "count",
            "Session files",
            if lab.archive.is_empty() {
                "No files yet".into()
            } else {
                lab.archive.len().to_string()
            },
        );
        if lab.archive.is_empty() {
            files = files.trailing(action(p, "examples", "Stage sample files", |s, _| {
                s.lab.examples()
            }));
        }
        main = main
            .child(p.divider().key("files-rule"))
            .child(files.build(p))
            .children(
                lab.archive
                    .iter()
                    .enumerate()
                    .map(|(i, f)| file_row(p, i, f, false)),
            );
    }
    let panel = inspector(s, p, renderer);
    if room < 740. {
        return main.child(panel.h(800.));
    }
    SplitPane::new("material-split", main, panel, &lab.pane, |s: &mut Folio| {
        &mut s.lab.pane
    })
    .build(p)
}
