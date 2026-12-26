//! Inline tags, account/category badges, and removable file attachment chips.

use rune::{Color, El, Icon, IntoPressHandler, TxHandler, icon, row, text};

use crate::color::mix_srgb;
use crate::icons;
use crate::ornament::{self, TagColors, TagSpec};
use crate::theme::{Paint, Tone};

/// A compact inline label or tag with optional accent tint and remove action.
pub struct Badge {
    key: String,
    label: String,
    tone: Tone,
    custom_accent: Option<Color>,
    icon: Option<&'static Icon>,
    on_remove: Option<TxHandler>,
}

impl Badge {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            key: "badge".to_owned(),
            label: label.into(),
            tone: Tone::Muted,
            custom_accent: None,
            icon: None,
            on_remove: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn accent(mut self, color: Color) -> Self {
        self.custom_accent = Some(color);
        self
    }

    pub fn icon(mut self, glyph: &'static Icon) -> Self {
        self.icon = Some(glyph);
        self
    }

    pub fn on_remove<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.on_remove = Some(handler.into_tx_handler());
        self
    }

    pub fn build(self, p: Paint) -> El {
        let (fill, border, ink) = if let Some(accent) = self.custom_accent {
            (
                mix_srgb(p.spec.bg_card, accent, if p.dark() { 0.16 } else { 0.10 }),
                mix_srgb(p.spec.bg_card, accent, 0.34),
                rune_kit::legible_on_all(accent, &[p.spec.bg_card, p.spec.bg_panel], 4.5),
            )
        } else if self.tone == Tone::Accent {
            let accent = p.spec.accent;
            (
                mix_srgb(p.spec.bg_card, accent, if p.dark() { 0.16 } else { 0.10 }),
                mix_srgb(p.spec.bg_card, accent, 0.34),
                p.spec.accent_ink,
            )
        } else if let Some(state) = p.state(self.tone) {
            (state.bg, state.border, state.fg)
        } else {
            (
                mix_srgb(p.spec.bg_card, p.spec.ink, if p.dark() { 0.08 } else { 0.05 }),
                p.spec.border,
                if self.tone == Tone::Neutral { p.text() } else { p.muted() },
            )
        };

        let toned = self.custom_accent.is_some() || self.tone == Tone::Accent || p.state(self.tone).is_some();
        let signal = self
            .custom_accent
            .or_else(|| p.state(self.tone).map(|state| state.icon))
            .unwrap_or(if self.tone == Tone::Accent { p.spec.accent } else { p.spec.border_strong });
        let colors = TagColors { wash: fill, rim: (border, border), ink, signal, toned };
        let on = ornament::tag_ink(p, colors);
        let lead = self.icon.map(|glyph| icon(glyph, 11.5).color(on).a11y_hidden());
        let trail = self.on_remove.map(|remove| {
            p.corner(row().key("remove").size(16.0, 16.0).center(), p.m.radii.xs)
                .hover_fill(p.k.c.hover)
                .on_press(remove)
                .child(icon(&icons::CLOSE, 10.0).color(on).a11y_hidden())
        });
        ornament::tag(
            p,
            colors,
            TagSpec {
                key: self.key,
                label: self.label,
                font: p.tag(),
                height: 22.0,
                px: 7.0,
                radius: p.m.radii.sm,
                dot: false,
                count: false,
                lead,
                trail,
            },
        )
    }
}

/// A compact file/attachment chip (`icon + filename + tabular size + optional remove button`).
pub struct AttachmentChip {
    key: String,
    filename: String,
    size_label: Option<String>,
    on_press: Option<TxHandler>,
    on_remove: Option<TxHandler>,
}

impl AttachmentChip {
    pub fn new(key: impl Into<String>, filename: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            filename: filename.into(),
            size_label: None,
            on_press: None,
            on_remove: None,
        }
    }

    pub fn size_label(mut self, label: impl Into<String>) -> Self {
        self.size_label = Some(label.into());
        self
    }

    pub fn on_press<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.on_press = Some(handler.into_tx_handler());
        self
    }

    pub fn on_remove<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.on_remove = Some(handler.into_tx_handler());
        self
    }

    pub fn build(self, p: Paint) -> El {
        let mut chip = if p.theme == crate::DirectionTheme::TufteDataInk || crate::surface::KeyLook::of(p) == crate::surface::KeyLook::Written {
            // Where the direction writes instead of drawing, a file is a line of the text: its
            // name in the link ink, then its size, with a receipt's leaders between where
            // the direction rules its figures off that way.
            let label = match &self.size_label {
                Some(size) => format!("{} {size}", self.filename),
                None => self.filename.clone(),
            };
            let mut line = row().key(self.key).h(24.0).gap(8.0).center_y().role("link").label(label);
            line = line.hover_group().child(text(self.filename).font(p.row_title()).color(p.spec.accent_ink).nowrap().group_color(p.text()));
            if p.spec.idiom.leaders {
                line = line.w_full().child(crate::ornament::leader(p, p.spec.border_strong));
            }
            if let Some(sz) = self.size_label {
                line = line.child(text(sz).font(p.tabular(p.meta())).color(p.muted()).nowrap());
            }
            line
        } else {
            let shell = row().key(self.key).h(26.0).pl(8.0).pr(8.0).gap(6.0).center_y();
            let shell = if p.theme == crate::DirectionTheme::RetroWin95 {
                crate::surface::bevel(shell.fill(p.spec.bg_panel), p, true)
            } else if p.theme == crate::DirectionTheme::FrutigerAero {
                crate::surface::crystal_rim(p.corner(shell, p.m.radii.sm).fill(p.spec.bg_control).border(1., p.spec.border_strong), p)
            } else if p.spec.sketch {
                shell.fill(p.spec.bg_control).children(crate::sketch::frame(p, p.spec.border_strong))
            } else {
                let rim = if p.theme == crate::DirectionTheme::SwissTypographic && !p.dark() {
                    p.spec.border_strong
                } else {
                    p.spec.border
                };
                p.corner(shell, p.m.radii.sm).fill(p.spec.bg_control).border(p.spec.border_width.max(0.5), rim)
            };
            let mut chip = crate::interact::control(shell, p, p.k.c.hover, p.k.c.pressed)
                .child(icon(&icons::PAPERCLIP, 12.5).color(p.muted()).a11y_hidden())
                // A filename is content, not a label: it keeps the body face and its own case.
                .child(text(self.filename).font(p.k.ty.small_medium).color(p.text()).nowrap());

            if let Some(sz) = self.size_label {
                chip = chip.child(text(sz).key("file-size").font(p.tabular(p.meta())).color(rune_kit::legible_on_all(p.faint(), &[p.spec.bg_control], 4.6)).nowrap());
            }
            chip
        };
        if let Some(press) = self.on_press {
            chip = chip.focusable(true).on_press(press);
        }
        if let Some(remove) = self.on_remove {
            chip = chip.child(
                p.corner(row().key("remove").size(16.0, 16.0).center(), p.m.radii.xs)
                    .role("button").label("Remove attachment").focusable(true)
                    .hover_fill(p.k.c.hover)
                    .on_press(remove)
                    .child(icon(&icons::CLOSE, 10.0).color(p.muted()).a11y_hidden()),
            );
        }
        chip
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{Density, DirectionTheme, Paint};

    #[test]
    fn badge_and_attachment_chip_build() {
        for theme in [DirectionTheme::WarmPaper, DirectionTheme::FrutigerAero, DirectionTheme::GameBoyDmg] {
            let p = Paint::themed(theme, false, Density::Standard, 2.0);
            let _ = Badge::new("Priority").tone(Tone::Warning).build(p);
            let _ = AttachmentChip::new("att-1", "report.pdf").size_label("1.4 MB").build(p);
        }
    }
}
