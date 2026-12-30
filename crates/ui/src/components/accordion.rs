use gpui::{
    Animation, AnimationExt, AnyElement, App, ElementId, Entity, IntoElement, RenderOnce,
    SharedString, Styled, Window, div, point, prelude::*, px,
};

use crate::{
    components::{focusable, use_focus},
    icon::{Icon, IconName},
    motion::{self, child_id, duration, ease},
    theme::{ActiveTheme, TEXT_BASE, TEXT_SM, radius},
    util::{h_flex, v_flex},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AccordionVariant {
    #[default]
    Light,
    Bordered,
    Splitted,
}

pub struct AccordionItem {
    key: SharedString,
    title: SharedString,
    subtitle: Option<SharedString>,
    icon: Option<Icon>,
    content: AnyElement,
    disabled: bool,
}

impl AccordionItem {
    pub fn new(
        key: impl Into<SharedString>,
        title: impl Into<SharedString>,
        content: impl IntoElement,
    ) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            subtitle: None,
            icon: None,
            content: content.into_any_element(),
            disabled: false,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Keeps which item is open itself, one at a time. Seed it with `default_expanded`.
#[derive(IntoElement)]
pub struct Accordion {
    id: ElementId,
    items: Vec<AccordionItem>,
    variant: AccordionVariant,
    default_expanded: Option<SharedString>,
}

impl Accordion {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            variant: AccordionVariant::Light,
            default_expanded: None,
        }
    }

    pub fn item(mut self, item: AccordionItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn variant(mut self, variant: AccordionVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn default_expanded(mut self, key: impl Into<SharedString>) -> Self {
        self.default_expanded = Some(key.into());
        self
    }
}

impl RenderOnce for Accordion {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let defaults = self.default_expanded.clone();
        let expanded: Entity<Option<SharedString>> =
            window.use_keyed_state(child_id(&self.id, "expanded"), cx, move |_, _| defaults);
        let open_key = expanded.read(cx).clone();
        let count = self.items.len();
        let variant = self.variant;

        let mut rows = Vec::with_capacity(count);
        for (ix, item) in self.items.into_iter().enumerate() {
            let is_open = open_key.as_ref() == Some(&item.key);
            let item_id =
                ElementId::NamedChild(std::sync::Arc::new(self.id.clone()), item.key.clone());
            let chevron = motion::tween(
                child_id(&item_id, "chevron"),
                if is_open { 1. } else { 0. },
                duration::GLIDE,
                ease::out_quint,
                window,
                cx,
            );
            let focus = use_focus(&item_id, window, cx);
            let theme = cx.theme();
            let (muted, hover, border, card) = (
                theme.muted(),
                theme.hover(),
                theme.colors.border,
                theme.colors.content1,
            );
            let toggle_state = expanded.clone();
            let key = item.key.clone();

            let header = h_flex()
                .id(("accordion-header", ix))
                .gap(px(10.))
                .px(px(if variant == AccordionVariant::Light {
                    4.
                } else {
                    14.
                }))
                .py(px(10.))
                .map(|this| match variant {
                    AccordionVariant::Light => this,
                    // Square against the dividers, rounded only where it meets the card's
                    // corners. The card's overflow_hidden clips square, not round.
                    AccordionVariant::Bordered => {
                        let inner = radius::LG - px(1.);
                        this.when(ix == 0, |this| this.rounded_t(inner))
                            .when(ix + 1 == count && !is_open, |this| this.rounded_b(inner))
                    }
                    AccordionVariant::Splitted => this.rounded(radius::MD),
                })
                .when(item.disabled, |this| this.opacity(0.45))
                .when(!item.disabled && !is_open, |this| {
                    this.hover(|style| style.bg(hover))
                })
                .when(!item.disabled, |this| focusable(this, &focus, cx))
                .when(!item.disabled, |this| {
                    this.cursor_pointer().on_click(move |_, _, cx| {
                        toggle_state.update(cx, |open, cx| {
                            *open = if open.as_ref() == Some(&key) {
                                None
                            } else {
                                Some(key.clone())
                            };
                            cx.notify();
                        })
                    })
                })
                .role(gpui::accesskit::Role::Button)
                .aria_label(item.title.clone())
                .aria_expanded(is_open)
                .children(
                    item.icon
                        .map(|icon| icon.size_if_unset(px(18.)).color_if_unset(muted)),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .child(
                            div()
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .child(item.title),
                        )
                        .children(item.subtitle.map(|subtitle| {
                            div().text_size(TEXT_SM).text_color(muted).child(subtitle)
                        })),
                )
                .child(
                    Icon::new(IconName::ChevronDown)
                        .size(px(16.))
                        .color(muted)
                        .rotation(0.5 * chevron),
                );

            let body = is_open.then(|| {
                div()
                    .px(px(if variant == AccordionVariant::Light {
                        4.
                    } else {
                        14.
                    }))
                    .pb(px(12.))
                    .text_color(muted)
                    .child(item.content)
                    .with_animation(
                        child_id(&item_id, "reveal"),
                        Animation::new(duration::ENTER).with_easing(ease::out_cubic),
                        |this, t| {
                            this.opacity(t)
                                .layer_translate(point(px(0.), px(-8. * (1. - t))))
                        },
                    )
            });

            let row = v_flex().child(header).children(body);
            rows.push(match variant {
                AccordionVariant::Splitted => row
                    .rounded(radius::LG)
                    .bg(card)
                    .border_1()
                    .border_color(border)
                    .into_any_element(),
                _ => row
                    .when(ix + 1 < count, |this| {
                        this.border_b_1().border_color(border)
                    })
                    .into_any_element(),
            });
        }

        let theme = cx.theme();
        v_flex()
            .id(self.id)
            .w_full()
            .text_size(TEXT_BASE)
            .text_color(theme.colors.foreground)
            .map(|this| match variant {
                AccordionVariant::Light => this,
                AccordionVariant::Bordered => this
                    .rounded(radius::LG)
                    .border_1()
                    .border_color(theme.colors.border)
                    .bg(theme.colors.content1)
                    .overflow_hidden(),
                AccordionVariant::Splitted => this.gap(px(8.)),
            })
            .children(rows)
    }
}
