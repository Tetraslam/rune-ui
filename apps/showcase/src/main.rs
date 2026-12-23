//! Rune UI Studio: interactive desktop showcase of every `rune-ui` component,
//! realistic split-pane workspace mini-app, and all 43 design-direction themes (Light & Dark).

#![forbid(unsafe_code)]

mod actions;
mod chrome;
mod commands;
mod panes;
mod state;

use rune::{App, AppSpec, Chrome, Key, KeyEvent, Tx, WindowOptions};
use rune_ui::{DirectionTheme, ListKeyAction, ShellStyle, WINDOW, dispatch_list_key, fonts};

use state::{ModalKind, Pane, Studio};

fn on_key(s: &mut Studio, ev: &KeyEvent, tx: &mut Tx) -> bool {
    let plain = !ev.mods.shift && !ev.mods.alt;
    if ev.is_command('e') && ev.mods.shift && !ev.mods.alt && s.modal.is_none() {
        actions::run(s, actions::EXPORT, tx);
        return true;
    }
    if ev.is_command('k') && plain {
        if s.modal.is_none() {
            s.palette.toggle();
            tx.instant();
        }
        return true;
    }
    if (ev.is_command('\\') || ev.is_command('b')) && plain && s.modal.is_none() && !s.palette.is_open() {
        s.sidebar.toggle();
        return true;
    }
    if s.modal.is_none()
        && !s.palette.is_open()
        && !ev.mods.shift
        && !ev.mods.alt
        && let Key::Command(digit) = ev.key
        && let Some(pane) = Pane::from_digit(digit)
    {
        s.go(pane);
        return true;
    }

    // Two-key `g` chord navigation.
    if s.workspace.chord.active {
        if ev.key == Key::Escape {
            s.workspace.chord.cancel();
            return true;
        }
        if let Some(ch) = s.workspace.chord.consume(ev) {
            match ch {
                'w' => s.go(Pane::Workspace),
                't' => s.go(Pane::Themes),
                'c' => s.go(Pane::Controls),
                's' => s.go(Pane::Settings),
                _ => {}
            }
            return true;
        }
    }

    // Workspace keyboard shortcuts when not typing in search/modal/palette.
    if s.pane == Pane::Workspace && s.modal.is_none() && !s.palette.is_open() {
        let typing = s.workspace.is_typing();
        if !typing
            && !ev.mods.cmd
            && !ev.mods.alt
            && let Key::Text(t) = &ev.key
        {
            match t.as_str() {
                "/" => {
                    s.workspace.search.open_and_focus("ws-search-input", tx);
                    return true;
                }
                "v" => {
                    s.workspace.split.toggle();
                    return true;
                }
                "g" => {
                    s.workspace.chord.arm();
                    return true;
                }
                _ => {}
            }
        }
        if let Some(action) = dispatch_list_key(ev, typing) {
            let vis = s.workspace.visible_indices();
            let ids: Vec<String> = vis.iter().map(|&i| s.workspace.threads[i].id.clone()).collect();
            match action {
                ListKeyAction::Move(d) => s.workspace.list.move_by(d, ids.len()),
                ListKeyAction::Extend(d) => {
                    let next = (s.workspace.list.selected as isize + d).clamp(0, ids.len().saturating_sub(1) as isize) as usize;
                    s.workspace.list.select_range_to(next, &ids);
                }
                ListKeyAction::JumpStart => s.workspace.list.jump(0, ids.len()),
                ListKeyAction::JumpEnd => s.workspace.list.jump(ids.len().saturating_sub(1), ids.len()),
                ListKeyAction::SelectAll => s.workspace.list.select_all(&ids),
                ListKeyAction::ClearSelection => s.workspace.list.clear_picked(),
                ListKeyAction::Open => {
                    s.workspace.split.open = true;
                }
            }
            // The cursor never leaves the viewport: the row it lands on scrolls into view.
            if let Some(id) = ids.get(s.workspace.list.selected) {
                tx.scroll_into_view_in("ws-list-scroll", format!("row-{id}"));
            }
            return true;
        }
    }
    false
}

fn poll(s: &mut Studio, now: f64, tx: &mut Tx) -> bool {
    s.tick(now, tx)
}

fn scene_theme(s: &mut Studio, theme: DirectionTheme, dark: bool, pane: Pane) {
    s.set_theme(theme);
    s.dark = Some(dark);
    s.go(pane);
}

fn spec() -> AppSpec<Studio> {
    AppSpec {
        min_size: Some(WINDOW.min),
        scenes: &[
            // Dynamic default scene (reads RUNE_THEME / RUNE_DARK / RUNE_PANE env vars!)
            ("custom", |_| {}),
            // Broad spread of iconic directions in Light & Dark across Workspace & Controls
            ("braun-light", |s| scene_theme(s, DirectionTheme::BraunFunctionalism, false, Pane::Workspace)),
            ("braun-dark", |s| scene_theme(s, DirectionTheme::BraunFunctionalism, true, Pane::Workspace)),
            ("warm-paper-light", |s| scene_theme(s, DirectionTheme::WarmPaper, false, Pane::Workspace)),
            ("warm-paper-dark", |s| scene_theme(s, DirectionTheme::WarmPaper, true, Pane::Workspace)),
            ("neobrutalism-light", |s| scene_theme(s, DirectionTheme::Neobrutalism, false, Pane::Workspace)),
            ("neobrutalism-dark", |s| scene_theme(s, DirectionTheme::Neobrutalism, true, Pane::Workspace)),
            ("win95-light", |s| scene_theme(s, DirectionTheme::RetroWin95, false, Pane::Workspace)),
            ("win95-dark", |s| scene_theme(s, DirectionTheme::RetroWin95, true, Pane::Workspace)),
            ("classic-mac-light", |s| scene_theme(s, DirectionTheme::RetroClassicMac, false, Pane::Workspace)),
            ("classic-mac-dark", |s| scene_theme(s, DirectionTheme::RetroClassicMac, true, Pane::Workspace)),
            ("frutiger-aero-light", |s| scene_theme(s, DirectionTheme::FrutigerAero, false, Pane::Workspace)),
            ("frutiger-aero-dark", |s| scene_theme(s, DirectionTheme::FrutigerAero, true, Pane::Workspace)),
            ("evangelion-nerv-dark", |s| scene_theme(s, DirectionTheme::EvangelionNerv, true, Pane::Workspace)),
            ("evangelion-nerv-light", |s| scene_theme(s, DirectionTheme::EvangelionNerv, false, Pane::Workspace)),
            ("swiss-light", |s| scene_theme(s, DirectionTheme::SwissTypographic, false, Pane::Workspace)),
            ("swiss-dark", |s| scene_theme(s, DirectionTheme::SwissTypographic, true, Pane::Workspace)),
            ("gameboy-light", |s| scene_theme(s, DirectionTheme::GameBoyDmg, false, Pane::Workspace)),
            ("gameboy-dark", |s| scene_theme(s, DirectionTheme::GameBoyDmg, true, Pane::Workspace)),
            ("pico8-dark", |s| scene_theme(s, DirectionTheme::Pico8, true, Pane::Workspace)),
            ("blueprint-dark", |s| scene_theme(s, DirectionTheme::Blueprint, true, Pane::Workspace)),
            ("ukiyoe-light", |s| scene_theme(s, DirectionTheme::UkiyoeWoodblock, false, Pane::Workspace)),
            ("ukiyoe-dark", |s| scene_theme(s, DirectionTheme::UkiyoeWoodblock, true, Pane::Workspace)),
            ("art-deco-light", |s| scene_theme(s, DirectionTheme::ArtDeco, false, Pane::Workspace)),
            ("art-deco-dark", |s| scene_theme(s, DirectionTheme::ArtDeco, true, Pane::Workspace)),
            ("lens-light", |s| scene_theme(s, DirectionTheme::Lens, false, Pane::Workspace)),
            ("lens-dark", |s| scene_theme(s, DirectionTheme::Lens, true, Pane::Workspace)),
            ("solarpunk-light", |s| scene_theme(s, DirectionTheme::Solarpunk, false, Pane::Workspace)),
            ("raw-text-light", |s| scene_theme(s, DirectionTheme::RawText, false, Pane::Workspace)),
            ("kinetic-menu-dark", |s| scene_theme(s, DirectionTheme::KineticMenu, true, Pane::Workspace)),
            ("editorial-grandeur-light", |s| scene_theme(s, DirectionTheme::EditorialGrandeur, false, Pane::Workspace)),
            // Component & gallery scenes
            ("themes-gallery", |s| scene_theme(s, DirectionTheme::BraunFunctionalism, false, Pane::Themes)),
            ("themes-gallery-dark", |s| scene_theme(s, DirectionTheme::HardwareSpecimen, true, Pane::Themes)),
            ("controls", |s| scene_theme(s, DirectionTheme::WarmPaper, false, Pane::Controls)),
            ("controls-dark", |s| scene_theme(s, DirectionTheme::BentoGrid, true, Pane::Controls)),
            ("settings", |s| scene_theme(s, DirectionTheme::BraunFunctionalism, false, Pane::Settings)),
            ("shortcuts", |s| scene_theme(s, DirectionTheme::HardwareSpecimen, true, Pane::Shortcuts)),
            ("palette-themes", |s| {
                s.palette.open();
                s.palette.push_step(commands::theme_step(s.theme));
            }),
            ("modal-form", |s| s.open_modal(ModalKind::Form)),
            // Designed states of the workspace: nothing matches, several rows picked, list alone.
            ("workspace-empty", |s| {
                s.workspace.search.open = true;
                s.workspace.search.edit = rune::TextEdit::new("no such thread");
            }),
            ("workspace-picked", |s| {
                let ids: Vec<String> = s.workspace.threads.iter().map(|t| t.id.clone()).collect();
                s.workspace.list.handle_click(1, &ids, false, true);
                s.workspace.list.handle_click(3, &ids, true, false);
            }),
            ("workspace-list", |s| s.workspace.split.open = false),
            ("toasts", |s| s.seed_sample_toasts()),
            ("shell-island", |s| {
                s.shell = ShellStyle::FloatingSidebar;
                s.dark = Some(true);
            }),
        ],
        fonts: fonts::FONTS,
        families: fonts::FAMILIES,
        poll: Some(poll),
        on_key: Some(on_key),
        ..AppSpec::new("Rune UI Studio", WINDOW.size, Studio::default, chrome::view)
    }
}

fn app() -> App<Studio> {
    native_gpu(
        App::new(spec())
            .chrome(Chrome { full_size_content: true, traffic_lights: Some((25.0, 25.0)), drag_regions: true })
            .window_options(WindowOptions::default().min_size(WINDOW.min).resizable(true)),
    )
}

#[cfg(target_os = "macos")]
fn native_gpu(app: App<Studio>) -> App<Studio> {
    app.gpu_backend(rune::GpuBackend::Metal)
}

#[cfg(not(target_os = "macos"))]
fn native_gpu(app: App<Studio>) -> App<Studio> {
    app
}

fn main() {
    app().run();
}

#[cfg(test)]
mod tests;
