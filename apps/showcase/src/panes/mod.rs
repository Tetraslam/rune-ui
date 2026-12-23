//! All showcase panes: Workspace mini-app, 43-direction Themes gallery, Controls,
//! Settings, Shortcuts, Modals, and About.

pub mod about;
pub mod controls;
pub mod general;
pub mod modals;
pub mod shortcuts;
pub mod themes;
pub mod workspace;

use rune::El;
use rune_ui::Paint;

use crate::state::{Pane, Studio};

pub fn body(s: &Studio, p: Paint, layer: &mut Vec<El>) -> El {
    match s.pane {
        Pane::Workspace => workspace::view(s, p),
        Pane::Themes => themes::view(s, p),
        Pane::Controls => controls::view(s, p),
        Pane::Settings => general::view(s, p, layer),
        Pane::Shortcuts => shortcuts::view(s, p),
        Pane::Modals => modals::view(s, p),
        Pane::About => about::view(s, p),
    }
}
