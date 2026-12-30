use gpui::{App, IntoElement, RenderOnce, SharedString, Styled, Window, div, prelude::*, px};

use crate::{
    theme::{ActiveTheme, TEXT_XS, radius},
    util::h_flex,
};

/// A keyboard shortcut as keycaps. Takes gpui's keystroke spelling, like `ctrl-shift-p` or
/// `secondary-k`, and shows it the way the platform writes it.
#[derive(IntoElement)]
pub struct Kbd {
    keys: Vec<SharedString>,
}

impl Kbd {
    pub fn new(keystroke: &str) -> Self {
        Self {
            keys: keystroke
                .split('-')
                .filter(|key| !key.is_empty())
                .map(key_label)
                .collect(),
        }
    }
}

fn key_label(key: &str) -> SharedString {
    let mac = cfg!(target_os = "macos");
    let label = match key {
        "secondary" if mac => "\u{2318}",
        "secondary" => "Ctrl",
        "cmd" | "platform" if mac => "\u{2318}",
        "cmd" | "platform" => "Super",
        "ctrl" if mac => "\u{2303}",
        "ctrl" => "Ctrl",
        "alt" if mac => "\u{2325}",
        "alt" => "Alt",
        "shift" if mac => "\u{21e7}",
        "shift" => "Shift",
        "enter" => "\u{21b5}",
        "escape" => "Esc",
        "backspace" => "\u{232b}",
        "delete" => "Del",
        "tab" => "Tab",
        "space" => "Space",
        "up" => "\u{2191}",
        "down" => "\u{2193}",
        "left" => "\u{2190}",
        "right" => "\u{2192}",
        other => return SharedString::from(other.to_uppercase()),
    };
    SharedString::new_static(label)
}

impl RenderOnce for Kbd {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (bg, border, muted) = (theme.colors.content2, theme.colors.border, theme.muted());
        h_flex()
            .flex_none()
            .gap(px(3.))
            .children(self.keys.into_iter().map(move |key| {
                div()
                    .min_w(px(18.))
                    .h(px(18.))
                    .px(px(4.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(radius::SM)
                    .bg(bg)
                    .border_1()
                    .border_color(border)
                    .border_b_2()
                    .text_size(TEXT_XS)
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(muted)
                    .child(key)
            }))
    }
}
