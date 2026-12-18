use gpui::{
    App, ImageSource, IntoElement, ObjectFit, RenderOnce, SharedString, Styled, StyledImage,
    Window, div, img, prelude::*, px,
};

use crate::{
    icon::{Icon, IconName},
    theme::{ActiveTheme, Color, Size},
};

#[derive(IntoElement)]
pub struct Avatar {
    name: Option<SharedString>,
    source: Option<ImageSource>,
    color: Color,
    size: Size,
    square: bool,
}

impl Avatar {
    pub fn new() -> Self {
        Self {
            name: None,
            source: None,
            color: Color::Default,
            size: Size::Md,
            square: false,
        }
    }

    /// Initials from the name show when there's no image, or while it loads.
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn image(mut self, source: impl Into<ImageSource>) -> Self {
        self.source = Some(source.into());
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn square(mut self, square: bool) -> Self {
        self.square = square;
        self
    }
}

impl Default for Avatar {
    fn default() -> Self {
        Self::new()
    }
}

fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|word| word.chars().next())
        .take(2)
        .flat_map(char::to_uppercase)
        .collect()
}

impl RenderOnce for Avatar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (bg, fg) = match self.color {
            Color::Default => (theme.colors.content3, theme.colors.foreground),
            color => (theme.color(color), theme.on_color(color)),
        };
        let (diameter, text) = match self.size {
            Size::Sm => (px(24.), px(10.)),
            Size::Md => (px(32.), px(12.)),
            Size::Lg => (px(40.), px(14.)),
        };
        let fallback = match self.name.as_deref().map(initials).filter(|s| !s.is_empty()) {
            Some(initials) => div().child(initials).into_any_element(),
            None => Icon::new(IconName::User)
                .size(diameter * 0.55)
                .into_any_element(),
        };
        div()
            .id("avatar")
            .when_some(self.name.clone(), |this, name| {
                this.role(gpui::accesskit::Role::Image).aria_label(name)
            })
            .size(diameter)
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .map(|this| {
                if self.square {
                    this.rounded(crate::theme::radius::MD)
                } else {
                    this.rounded_full()
                }
            })
            .bg(bg)
            .text_color(fg)
            .text_size(text)
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .map(|this| match self.source {
                Some(source) => this.child(
                    img(source)
                        .size_full()
                        .object_fit(ObjectFit::Cover)
                        .with_fallback(move || fallback_box(diameter)),
                ),
                None => this.child(fallback),
            })
    }
}

fn fallback_box(diameter: gpui::Pixels) -> gpui::AnyElement {
    Icon::new(IconName::User)
        .size(diameter * 0.55)
        .into_any_element()
}

/// Overlapping avatars, cut off at `max` with a "+3" for the rest.
#[derive(IntoElement)]
pub struct AvatarGroup {
    avatars: Vec<Avatar>,
    max: Option<usize>,
    size: Size,
}

impl AvatarGroup {
    pub fn new() -> Self {
        Self {
            avatars: Vec::new(),
            max: None,
            size: Size::Md,
        }
    }

    pub fn avatar(mut self, avatar: Avatar) -> Self {
        self.avatars.push(avatar);
        self
    }

    pub fn avatars(mut self, avatars: impl IntoIterator<Item = Avatar>) -> Self {
        self.avatars.extend(avatars);
        self
    }

    /// How many avatars show before the rest collapse into a count.
    pub fn max(mut self, max: usize) -> Self {
        self.max = Some(max);
        self
    }

    /// Overrides each avatar's own size, so the overlap stays even.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }
}

impl Default for AvatarGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for AvatarGroup {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (ring, count_bg, count_fg) = (
            theme.colors.background,
            theme.colors.content3,
            theme.colors.foreground,
        );
        let (diameter, text) = match self.size {
            Size::Sm => (px(24.), px(10.)),
            Size::Md => (px(32.), px(12.)),
            Size::Lg => (px(40.), px(14.)),
        };
        let total = self.avatars.len();
        let shown = self.max.map_or(total, |max| max.min(total));
        let hidden = total - shown;
        let size = self.size;
        // Each avatar sits in a ring the color of the background, so the overlap reads as a cut.
        let ringed = |ix: usize, child: gpui::AnyElement| {
            div()
                .flex_none()
                .p(px(2.))
                .rounded_full()
                .bg(ring)
                .when(ix > 0, |this| this.ml(-diameter / 4.))
                .child(child)
        };
        let mut children: Vec<gpui::AnyElement> = self
            .avatars
            .into_iter()
            .take(shown)
            .enumerate()
            .map(|(ix, avatar)| ringed(ix, avatar.size(size).into_any_element()).into_any_element())
            .collect();
        if hidden > 0 {
            children.push(
                ringed(
                    shown,
                    div()
                        .size(diameter)
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .bg(count_bg)
                        .text_color(count_fg)
                        .text_size(text)
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child(format!("+{hidden}"))
                        .into_any_element(),
                )
                .into_any_element(),
            );
        }
        div().flex().items_center().children(children)
    }
}
