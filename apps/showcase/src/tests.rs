//! Showcase integration tests: every pane renders across directions & appearances,
//! command palette switches direction themes, and workspace interactions hold.

use rune::{Env, Runtime};
use rune_ui::{Density, DirectionTheme, ShellStyle};

use crate::chrome;
use crate::commands;
use crate::state::{Pane, Studio};

#[test]
fn every_pane_renders_in_light_and_dark_across_surface_styles() {
    let themes = [
        DirectionTheme::BraunFunctionalism,
        DirectionTheme::WarmPaper,
        DirectionTheme::Neobrutalism,
        DirectionTheme::RetroWin95,
        DirectionTheme::RetroClassicMac,
        DirectionTheme::FrutigerAero,
        DirectionTheme::EvangelionNerv,
        DirectionTheme::GameBoyDmg,
        DirectionTheme::UkiyoeWoodblock,
        DirectionTheme::Lens,
    ];
    for theme in themes {
        for dark in [false, true] {
            for pane in Pane::ALL {
                let mut rt = Runtime::new(
                    Studio::default(),
                    chrome::view,
                    (1160.0, 740.0),
                    Env::new(dark, 2.0),
                );
                rt.state.set_theme(theme);
                rt.state.dark = Some(dark);
                rt.state.go(pane);
                rt.frame(0.0);
                assert!(!rt.elements().is_empty(), "{theme:?} dark={dark} pane={pane:?}");
            }
        }
    }
}

#[test]
fn command_palette_switches_every_direction_theme() {
    let mut s = Studio::default();
    let mut tx = rune::Tx::default();
    for theme in DirectionTheme::ALL {
        commands::run(&mut s, &format!("theme:{}", theme.id()), &mut tx);
        assert_eq!(s.theme, theme);
    }
}

#[test]
fn every_shell_style_and_density_renders_cleanly() {
    for shell in ShellStyle::ALL {
        for density in Density::ALL {
            let mut rt = Runtime::new(Studio::default(), chrome::view, (1160.0, 740.0), Env::new(true, 2.0));
            rt.state.shell = shell;
            rt.state.set_density(density);
            rt.frame(0.0);
            assert!(!rt.elements().is_empty());
        }
    }
}
