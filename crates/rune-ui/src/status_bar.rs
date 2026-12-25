//! Live status strip (`StatusBar`) and keyboard shortcut hint footer (`KeyHintBar`).

use rune::{El, IntoPressHandler, TxHandler, el, row, text};

use crate::surface;
use crate::theme::{Paint, Tone};

/// A compact status strip showing live freshness ("Live · 12s", "Offline", "2 syncing") with
/// a semantic indicator dot and optional trailing action controls.
pub struct StatusBar {
    key: String,
    status: String,
    tone: Tone,
    live: bool,
    on_status_press: Option<TxHandler>,
    trailing: Vec<El>,
}

impl StatusBar {
    pub fn new(key: impl Into<String>, status: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            status: status.into(),
            tone: Tone::Success,
            live: false,
            on_status_press: None,
            trailing: Vec::new(),
        }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Pulses the indicator dot while active/syncing (honors Reduce Motion).
    pub fn live(mut self, live: bool) -> Self {
        self.live = live;
        self
    }

    pub fn on_status_press<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.on_status_press = Some(handler.into_tx_handler());
        self
    }

    pub fn trailing(mut self, el: El) -> Self {
        self.trailing.push(el);
        self
    }

    pub fn build(self, p: Paint) -> El {
        let dot = if self.live && !p.reduced_motion { p.pulsing_dot(self.tone) } else { p.dot(self.tone) };
        let mut lead = row()
            .key("status-lead")
            .gap(6.0)
            .center_y()
            .grow(1.0)
            .min_w(0.0)
            .child(dot)
            .child(text(self.status).font(p.tabular(p.meta())).color(p.muted()).truncate());
        if let Some(press) = self.on_status_press {
            lead = lead.on_press(press);
        }
        p.corner(
            row()
                .key(self.key)
                .w_full()
                .h(30.0)
                .px(8.0)
                .gap(6.0)
                .center_y(),
            p.m.radii.sm,
        )
        .fill(surface::tint(p, 0.06, 0.045))
        .border(p.spec.border_width.max(0.5), p.spec.border)
        .child(lead)
        .children(self.trailing)
    }
}

/// One keycap + label hint pair in a [`KeyHintBar`].
#[derive(Clone, Debug)]
pub struct KeyHint {
    pub keys: Vec<String>,
    pub label: String,
}

impl KeyHint {
    pub fn new(keys: &[&str], label: impl Into<String>) -> Self {
        Self { keys: keys.iter().map(|s| (*s).to_owned()).collect(), label: label.into() }
    }
}

/// Quiet horizontal bar of keyboard shortcut hints (`↵ open · E archive · J/K next`).
pub struct KeyHintBar {
    key: String,
    left: Vec<KeyHint>,
    right: Vec<KeyHint>,
    top_rule: bool,
}

impl KeyHintBar {
    pub fn new(key: impl Into<String>) -> Self {
        Self { key: key.into(), left: Vec::new(), right: Vec::new(), top_rule: true }
    }

    pub fn hint(mut self, keys: &[&str], label: impl Into<String>) -> Self {
        self.left.push(KeyHint::new(keys, label));
        self
    }

    pub fn right_hint(mut self, keys: &[&str], label: impl Into<String>) -> Self {
        self.right.push(KeyHint::new(keys, label));
        self
    }

    pub fn top_rule(mut self, show: bool) -> Self {
        self.top_rule = show;
        self
    }

    pub fn build(self, p: Paint) -> El {
        let render = |idx: usize, prefix: &str, h: KeyHint| {
            row()
                .key(format!("{prefix}-{idx}"))
                .gap(5.0)
                .center_y()
                .child(surface::mini_caps(p, &format!("{prefix}-cap-{idx}"), &h.keys, 17.0))
                .child(text(h.label).key("hint").font(p.meta()).color(p.muted()).nowrap())
        };
        let mut bar = row()
            .key(self.key)
            .w_full()
            .h(34.0)
            .px(12.0)
            .gap(12.0)
            .center_y()
            .children(self.left.into_iter().enumerate().map(|(i, h)| render(i, "l", h)))
            .child(el().grow(1.0))
            .children(self.right.into_iter().enumerate().map(|(i, h)| render(i, "r", h)));
        if self.top_rule {
            bar = bar.border_sides([p.hair.max(0.5), 0.0, 0.0, 0.0], p.spec.border);
        }
        bar
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{Density, DirectionTheme, Paint};

    #[test]
    fn status_and_key_hint_bars_build() {
        let p = Paint::themed(DirectionTheme::BraunFunctionalism, true, Density::Standard, 2.0);
        let _ = StatusBar::new("sb", "Live · 4s").live(true).build(p);
        let _ = KeyHintBar::new("kh")
            .hint(&["↵"], "open")
            .hint(&["E"], "archive")
            .right_hint(&["J/K"], "move")
            .build(p);
    }
}
