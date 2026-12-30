use std::rc::Rc;

use gpui::{
    AnyElement, App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div,
    prelude::*, px,
};
use smallvec::SmallVec;

use crate::{
    components::{Button, ClickHandler},
    icon::{Icon, IconName},
    theme::{ActiveTheme, Color, Size, TEXT_BASE, TEXT_SM, Variant, radius},
    util::{h_flex, v_flex},
};

/// An inline banner. Not an overlay, see `toast` for that.
#[derive(IntoElement)]
pub struct Alert {
    title: SharedString,
    description: Option<SharedString>,
    color: Color,
    variant: Variant,
    icon: Option<Icon>,
    hide_icon: bool,
    on_close: Option<ClickHandler>,
    children: SmallVec<[AnyElement; 2]>,
}

impl Alert {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            color: Color::Primary,
            variant: Variant::Faded,
            icon: None,
            hide_icon: false,
            on_close: None,
            children: SmallVec::new(),
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// Solid, faded or outline. Ghost and light read as plain text, so they fall back to faded.
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = match variant {
            Variant::Ghost | Variant::Light => Variant::Faded,
            other => other,
        };
        self
    }

    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn hide_icon(mut self, hide: bool) -> Self {
        self.hide_icon = hide;
        self
    }

    pub fn on_close(
        mut self,
        handler: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }
}

impl ParentElement for Alert {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

pub(crate) fn status_icon(color: Color) -> IconName {
    match color {
        Color::Success => IconName::Success,
        Color::Warning => IconName::Warning,
        Color::Danger => IconName::Alert,
        _ => IconName::Info,
    }
}

impl RenderOnce for Alert {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let fill = theme.fill(self.variant, self.color);
        let description_color = if self.variant == Variant::Solid {
            fill.fg.opacity(0.85)
        } else {
            theme.colors.foreground.opacity(0.75)
        };
        let close_variant = if self.variant == Variant::Solid {
            Variant::Light
        } else {
            Variant::Ghost
        };
        let close_color = if self.variant == Variant::Solid {
            Color::Default
        } else {
            self.color
        };
        h_flex()
            .id("alert")
            .role(gpui::accesskit::Role::Alert)
            .items_start()
            .gap(px(10.))
            .px(px(12.))
            .py(px(10.))
            .rounded(radius::LG)
            .bg(fill.bg)
            .text_color(fill.fg)
            .text_size(TEXT_BASE)
            .when_some(fill.border, |this, border| {
                this.border_1().border_color(border)
            })
            .when(!self.hide_icon, |this| {
                this.child(
                    div().pt(px(1.)).child(
                        self.icon
                            .unwrap_or_else(|| Icon::new(status_icon(self.color)))
                            .size_if_unset(px(18.)),
                    ),
                )
            })
            .child(
                v_flex()
                    .flex_1()
                    .gap(px(2.))
                    .child(
                        div()
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .child(self.title),
                    )
                    .children(self.description.map(|description| {
                        div()
                            .text_size(TEXT_SM)
                            .text_color(description_color)
                            .child(description)
                    }))
                    .when(!self.children.is_empty(), |this| {
                        this.child(h_flex().gap(px(8.)).pt(px(6.)).children(self.children))
                    }),
            )
            .when_some(self.on_close, |this, on_close| {
                this.child(
                    Button::icon_only("alert-close", IconName::Close, "Dismiss")
                        .size(Size::Sm)
                        .variant(close_variant)
                        .color(close_color)
                        .on_click(move |event, window, cx| on_close(event, window, cx)),
                )
            })
    }
}
