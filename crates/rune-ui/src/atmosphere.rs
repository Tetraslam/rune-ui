//! What lies behind a whole window: Dither's field at rest and Drafting's grid. The other
//! directions keep a plain ground.
use crate::{
    DirectionTheme,
    reactive_field::{grid_in, warp_ground},
    theme::Paint,
};
use rune::{El, Live, RendererKind};

/// Renderer-agnostic callers get the CPU art, which needs no shader.
pub fn layer(p: Paint) -> Option<El> {
    layer_for(p, RendererKind::Cpu)
}

/// Use `cx.renderer_kind()` when known. The field stays still; see [`layer_live`].
pub fn layer_for(p: Paint, renderer: RendererKind) -> Option<El> {
    layer_live(p, renderer, &Live::new(0.))
}

/// [`layer_for`] with a phase the host moves, such as [`crate::DropMotion::phase`].
pub fn layer_live(p: Paint, renderer: RendererKind, phase: &Live<f32>) -> Option<El> {
    let art = match p.theme {
        DirectionTheme::Dither => warp_ground(p, renderer, phase),
        DirectionTheme::Drafting => grid_in(p, renderer),
        _ => return None,
    };
    Some(art.key("atmosphere"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Density;

    #[test]
    fn only_dither_and_drafting_have_a_ground() {
        for theme in DirectionTheme::ALL {
            for dark in [false, true] {
                let p = Paint::themed(theme, dark, Density::Standard, 2.);
                let drawn = matches!(theme, DirectionTheme::Dither | DirectionTheme::Drafting);
                assert_eq!(layer(p).is_some(), drawn, "{}", theme.id());
                assert_eq!(layer_for(p, RendererKind::Gpu).is_some(), drawn, "{}", theme.id());
            }
        }
    }
}
