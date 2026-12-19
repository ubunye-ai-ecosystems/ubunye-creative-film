//! The few colours and fonts the Share & Collaborate window uses, read from the interface's
//! current egui visuals (upstream's own theme tokens moved into the framework). This file is
//! Ubunye's own, so upstream merges never touch it.

use egui::{Color32, Context, FontId};

/// Colours of the window, taken from the visuals the framework has set for the current theme.
#[derive(Clone, Copy)]
pub struct Tokens {
    pub text: Color32,
    pub text_dim: Color32,
    pub text_faint: Color32,
    pub accent: Color32,
    pub hover: Color32,
}

impl Tokens {
    /// The tokens of the interface as it is drawn now.
    pub fn of(ctx: &Context) -> Self {
        ctx.global_style().visuals.clone().into_tokens()
    }

    /// The window's heading and emphasis font at `size` points.
    pub fn semibold(size: f32) -> FontId {
        FontId::proportional(size)
    }
}

trait IntoTokens {
    fn into_tokens(self) -> Tokens;
}

impl IntoTokens for egui::Visuals {
    fn into_tokens(self) -> Tokens {
        let text = self.text_color();
        let dim = self.weak_text_color();
        Tokens { text, text_dim: dim, text_faint: dim.gamma_multiply(0.7), accent: self.selection.bg_fill, hover: self.widgets.hovered.weak_bg_fill }
    }
}
