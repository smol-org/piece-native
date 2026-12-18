use gpui::{
    App, Hsla, IntoElement, Pixels, RenderOnce, SharedString, Styled, Transformation, Window,
    percentage, prelude::*, px, svg,
};

use crate::theme::ActiveTheme;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IconVariant {
    #[default]
    Stroke,
    Solid,
    Duotone,
}

impl IconVariant {
    fn folder(self) -> &'static str {
        match self {
            IconVariant::Stroke => "stroke",
            IconVariant::Solid => "solid",
            IconVariant::Duotone => "duotone",
        }
    }
}

// One list makes the enum, its file names and `IconName::ALL`, so they can't drift apart.
macro_rules! icon_names {
    ($($variant:ident => $file:literal,)*) => {
        /// Every built-in icon, named after its file in `assets/icons/free/` (or the private Pro
        /// set). `Icon::named` takes any other file name.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum IconName {
            $($variant,)*
        }

        impl IconName {
            /// Every variant, in the order they're declared.
            pub const ALL: &[IconName] = &[$(IconName::$variant,)*];

            pub fn file_name(self) -> &'static str {
                match self {
                    $(IconName::$variant => $file,)*
                }
            }
        }
    };
}

icon_names! {
    Alert => "alert",
    ArrowDown => "arrow-down",
    ArrowUp => "arrow-up",
    Bell => "bell",
    Calendar => "calendar",
    Check => "check",
    ChevronDown => "chevron-down",
    ChevronLeft => "chevron-left",
    ChevronRight => "chevron-right",
    ChevronUp => "chevron-up",
    Chip => "chip",
    Close => "close",
    Copy => "copy",
    Diamond => "diamond",
    Edit => "edit",
    Eye => "eye",
    EyeOff => "eye-off",
    Fan => "fan",
    File => "file",
    Fire => "fire",
    Flash => "flash",
    Folder => "folder",
    Fullscreen => "fullscreen",
    Grid => "grid",
    Home => "home",
    Inbox => "inbox",
    Info => "info",
    Keyboard => "keyboard",
    Layers => "layers",
    Lightbulb => "lightbulb",
    Linux => "linux",
    List => "list",
    MagicWand => "magic-wand",
    Minus => "minus",
    Moon => "moon",
    MoreHorizontal => "more-horizontal",
    MoreVertical => "more-vertical",
    Motherboard => "motherboard",
    Move => "move",
    MusicNote => "music-note",
    Plus => "plus",
    Ram => "ram",
    Refresh => "refresh",
    Search => "search",
    Settings => "settings",
    Sparkles => "sparkles",
    Success => "success",
    Sun => "sun",
    Trash => "trash",
    User => "user",
    Warning => "warning",
    Waves => "waves",
    WindowMaximize => "window-maximize",
    WindowMinimize => "window-minimize",
    Windows => "windows",
}

#[derive(IntoElement, Clone)]
pub struct Icon {
    name: SharedString,
    variant: Option<IconVariant>,
    size: Option<Pixels>,
    color: Option<Hsla>,
    rotation: f32,
}

impl Icon {
    pub fn new(name: IconName) -> Self {
        Self::named(name.file_name())
    }

    pub fn named(name: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            variant: None,
            size: None,
            color: None,
            rotation: 0.,
        }
    }

    /// Turns the icon, in whole turns: 0.5 flips a chevron, -0.25 turns it a quarter left.
    pub fn rotation(mut self, turns: f32) -> Self {
        // gpui's `percentage` panics outside 0..1, so negative and full turns are wrapped.
        self.rotation = turns.rem_euclid(1.);
        self
    }

    pub fn variant(mut self, variant: IconVariant) -> Self {
        self.variant = Some(variant);
        self
    }

    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = Some(size.into());
        self
    }

    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub(crate) fn size_if_unset(mut self, size: Pixels) -> Self {
        self.size.get_or_insert(size);
        self
    }

    pub(crate) fn color_if_unset(mut self, color: Hsla) -> Self {
        self.color.get_or_insert(color);
        self
    }
}

impl From<IconName> for Icon {
    fn from(name: IconName) -> Self {
        Icon::new(name)
    }
}

impl RenderOnce for Icon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // gpui's svg only paints with its own text color, it doesn't inherit one.
        let color = self.color.unwrap_or_else(|| window.text_style().color);
        let variant = self.variant.unwrap_or(cx.theme().icon_variant);
        svg()
            .path(format!("icons/{}/{}.svg", variant.folder(), self.name))
            .size(self.size.unwrap_or(px(16.)))
            .flex_none()
            .text_color(color)
            .when(self.rotation != 0., |this| {
                this.with_transformation(Transformation::rotate(percentage(self.rotation)))
            })
    }
}

#[cfg(test)]
mod tests {
    use std::{collections::HashSet, path::Path};

    use super::*;

    #[test]
    fn every_icon_has_a_public_file() {
        let icons = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/icons");
        for name in IconName::ALL {
            let file = format!("{}.svg", name.file_name());
            assert!(
                icons.join("free").join(&file).exists()
                    || icons.join("brands").join(&file).exists(),
                "{name:?} has no {file} in free/ or brands/"
            );
        }
    }

    #[test]
    fn file_names_are_unique() {
        let names: HashSet<_> = IconName::ALL.iter().map(|name| name.file_name()).collect();
        assert_eq!(names.len(), IconName::ALL.len());
    }
}
