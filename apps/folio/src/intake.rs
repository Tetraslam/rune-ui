use super::*;
use rune::{FileDialogOptions, FileHandle, Live, RendererKind, ScrollSpec, el};
use rune_ui::{
    QuickLook, ScrubNumber, SplitPane, SplitState,
    controls_extra::ParamRow,
    prefs::History,
    reactive_field::{DropMotion, ReactiveDropZone},
};
const TYPES: &[&str] = &["csv", "pdf", "txt", "md", "wgsl"];
const NAMES: [&str; 4] = ["Scale", "Contrast", "Ink progress", "Opacity"];
const INITIAL: [f64; 4] = [1., 100., 62., 88.];

pub(super) struct Lab {
    pub motion: DropMotion,
    staged: Vec<FileHandle>,
    archive: Vec<FileHandle>,
    notice: String,
    pane: SplitState,
    pub controls: [ScrubNumber; 4],
    pub preview: Option<usize>,
    history: [History<(usize, f64, f64)>; 3],
    phase: Live<f32>,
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
            pane: SplitState::new(266., 250., 420.),
            controls,
            preview: None,
            history: Default::default(),
            phase: Live::new(0.),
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
    fn busy(&self) -> bool {
        self.controls.iter().any(ScrubNumber::is_busy)
    }
    fn bench(page: &str) -> usize {
        SHADERS
            .iter()
            .position(|entry| entry.1 == page)
            .unwrap_or(0)
    }
    pub fn restore(&mut self, page: &str, redo: bool) -> bool {
        if self.busy() {
            return false;
        }
        let history = &mut self.history[Self::bench(page)];
        let step = if redo { history.redo() } else { history.undo() };
        if let Some(&(i, before, after)) = step.and_then(|e| e.ops.first()) {
            self.controls[i].set(if redo { after } else { before });
        }
        true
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
    let history = &lab.history[Lab::bench(s.page)];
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
            .on_press_tx(move |s: &mut Folio, _| {
                s.lab.restore(s.page, redo);
            })
            .build(p)
    };
    let caption = if s.page == "intake" {
        "Bayer warp"
    } else {
        "Parameters"
    };
    let panel = col()
        .key("inspector")
        .w_full()
        .px(14.)
        .py(32.)
        .gap(13.)
        .child(
            row()
                .center_y()
                .child(text(caption).font(p.strong()).color(p.text()))
                .child(el().grow(1.))
                .child(tool(false))
                .child(tool(true)),
        )
        .child(p.divider());
    fn param<const I: usize>(lab: &Lab, p: Paint) -> El {
        let mut row = ParamRow::new(
            format!("param-{I}"),
            NAMES[I],
            &lab.controls[I],
            |s: &mut Folio| &mut s.lab.controls[I],
        )
        .slider_key(format!("slider-{I}"))
        .scrub_key(format!("scrub-{I}"))
        .on_commit(|s, op, now| {
            s.lab.history[I.saturating_sub(1)].commit(NAMES[I], (I, op.before, op.after), None, now)
        })
        .build(p);
        // Keep the captured scrub origin fixed even on sinking bevel controls.
        if let Some(field) = row
            .children
            .first_mut()
            .and_then(|head| head.children.last_mut())
        {
            *field = std::mem::replace(field, el()).press_offset(0., 0.);
        }
        row
    }
    match s.page {
        "ink" => panel.child(param::<2>(lab, p)),
        "optical" => panel.child(param::<3>(lab, p)),
        _ => panel.child(param::<0>(lab, p)).child(param::<1>(lab, p)),
    }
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
pub(super) fn view(
    s: &Folio,
    p: Paint,
    renderer: RendererKind,
    room: f32,
    layers: &mut Vec<El>,
) -> El {
    let lab = &s.lab;
    let bench = Lab::bench(s.page);
    let heading = if bench == 0 {
        "Asset intake"
    } else {
        SHADERS[bench].2
    };
    let main = col()
        .key(format!("{}-scroll", s.page))
        .w_full()
        .h_full()
        .scroll(ScrollSpec::default())
        .px(if room > 900. { 42. } else { 22. })
        .py(if s.ws.sidebar.open { 38. } else { 60. })
        .gap(24.)
        .child(
            row()
                .center_y()
                .gap(8.)
                .child(title(p, heading, 42.).grow(1.).min_w(0.).shrink())
                .child(
                    Button::new("Expand")
                        .key("expand")
                        .tone(ButtonTone::GhostMuted)
                        .on_press(move |s: &mut Folio| s.lab.preview = Some(bench))
                        .build(p),
                ),
        );
    let specimen = |index, host: El| match index {
        1 => host.child(reactive_field::ink_in(
            p,
            renderer,
            lab.controls[2].value() as f32 / 100.,
        )),
        2 => {
            let surface = reactive_field::optical_surface_in(p, host, renderer, &lab.point);
            // Keep both softbox slots across a live motion preference change. The
            // dormant layer has no pointer binding and never contributes paint.
            let surface = if p.reduced_motion && !renderer.is_cpu() {
                surface.child(reactive_field::light_in(p, renderer, &lab.point).opacity(0.))
            } else {
                surface
            };
            surface.opacity(lab.controls[3].value() as f32 / 100.)
        }
        _ => {
            let phase = lab.phase.clone();
            let host = if p.reduced_motion || renderer.is_cpu() {
                host
            } else {
                host.bind_path(move |_, patch| {
                    let phase = phase.clone();
                    patch.on_pointer_move_any(move |ev, tx| {
                        phase.set(ev.x / ev.w.max(1.) * std::f32::consts::TAU);
                        tx.live_only();
                    });
                })
            };
            host.child(
                reactive_field::warp_in(p, renderer, &lab.phase, &Live::new(1.))
                    .opacity(lab.controls[1].value() as f32 / 100.)
                    .scale(lab.controls[0].value() as f32),
            )
        }
    };
    if let Some(index) = lab.preview {
        let media = specimen(index, el().w_full().h_full().clip_soft(0.));
        QuickLook::new("proof", media, SHADERS[index].2, |s: &mut Folio| {
            s.lab.preview = None
        })
        .gallery(index, SHADERS.len(), |s, i| s.lab.preview = Some(i))
        .focus_return("expand")
        .mount(p, layers);
    }
    let main = if s.page == "intake" {
        intake(s, p, renderer, main)
    } else {
        main.child(specimen(
            bench,
            el().w_full()
                .h(if room < 740. { 256. } else { 486. })
                .clip_rounded(p.m.radii.sm),
        ))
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

#[test]
fn reduced_optics_keep_geometry_but_ignore_pointer_motion() {
    let mut rt = app().headless_runtime((1280., 800.), rune::Env::new(false, 1.5));
    rt.state.go("optical");
    rt.frame(0.);
    let layers = |rt: &rune::Runtime<Folio>| {
        rt.elements()
            .into_iter()
            .filter(|e| e.key.as_deref() == Some("light") && !e.exiting)
            .map(|e| (e.path, e.rect))
            .collect::<Vec<_>>()
    };
    let before = layers(&rt);
    rt.set_system_reduced_motion(true);
    rt.frame(0.02);
    rt.settle_all();
    rt.frame(0.02);
    assert_eq!(before, layers(&rt));
    let [x, y, w, h] = before[0].1;
    let point = rt.state.lab.point.get();
    rt.pointer_move(x + w * 0.8, y + h * 0.8);
    rt.frame(0.02);
    assert_eq!(point, rt.state.lab.point.get());
}
