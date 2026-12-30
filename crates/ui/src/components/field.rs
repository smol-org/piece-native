use gpui::{
    AnyElement, App, IntoElement, RenderOnce, SharedString, Styled, Window, div, prelude::*, px,
};

use crate::{
    theme::{ActiveTheme, TEXT_SM},
    util::{h_flex, v_flex},
};

/// The label above a control and the description or error below it. Input, Select, Combobox
/// and DatePicker wrap themselves in one; wrap a custom control in it to match them. For a
/// settings line with the control on the right, use `Field::row`.
#[derive(IntoElement)]
pub struct Field {
    control: AnyElement,
    label: Option<SharedString>,
    description: Option<SharedString>,
    error: Option<SharedString>,
    counter: Option<SharedString>,
    full_width: bool,
    row: bool,
}

impl Field {
    pub fn new(control: impl IntoElement) -> Self {
        Self {
            control: control.into_any_element(),
            label: None,
            description: None,
            error: None,
            counter: None,
            full_width: true,
            row: false,
        }
    }

    /// The label and description on the left, the control at the right edge. `control` gets the
    /// label to pass on, so screen readers hear it too:
    /// `Field::row("Wi-Fi", |label| Switch::new("wifi", label))`. A control that fills its width,
    /// like Input, needs a wrapper with a width here.
    pub fn row<E: IntoElement>(
        label: impl Into<SharedString>,
        control: impl FnOnce(SharedString) -> E,
    ) -> Self {
        let label = label.into();
        Self {
            label: Some(label.clone()),
            row: true,
            ..Self::new(control(label))
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Replaces the description while set.
    pub fn error(mut self, error: Option<impl Into<SharedString>>) -> Self {
        self.error = error.map(Into::into);
        self
    }

    /// Small text at the end of the helper row, like "120 / 500".
    pub fn counter(mut self, counter: impl Into<SharedString>) -> Self {
        self.counter = Some(counter.into());
        self
    }

    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }

    pub(crate) fn label_opt(mut self, label: Option<SharedString>) -> Self {
        self.label = label;
        self
    }

    pub(crate) fn description_opt(mut self, description: Option<SharedString>) -> Self {
        self.description = description;
        self
    }

    pub(crate) fn error_opt(mut self, error: Option<SharedString>) -> Self {
        self.error = error;
        self
    }
}

impl RenderOnce for Field {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (foreground, muted, danger) =
            (theme.colors.foreground, theme.muted(), theme.colors.danger);
        let helper = match self.error {
            Some(error) => Some(div().text_color(danger).child(error)),
            None => self
                .description
                .map(|description| div().text_color(muted).child(description)),
        };
        let helper = (helper.is_some() || self.counter.is_some()).then(|| {
            h_flex()
                .items_start()
                .gap(px(8.))
                .text_size(TEXT_SM)
                .child(div().flex_1().min_w(px(0.)).children(helper))
                .children(
                    self.counter
                        .map(|counter| div().flex_none().text_color(muted).child(counter)),
                )
        });
        if self.row {
            return h_flex()
                .when(self.full_width, |this| this.w_full())
                .gap(px(16.))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w(px(0.))
                        .gap(px(2.))
                        .text_color(foreground)
                        .children(self.label)
                        .children(helper),
                )
                .child(div().flex_none().child(self.control));
        }
        v_flex()
            .gap(px(4.))
            .when(self.full_width, |this| this.w_full())
            .children(self.label.map(|label| {
                div()
                    .text_size(TEXT_SM)
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(foreground)
                    .child(label)
            }))
            .child(self.control)
            .children(helper)
    }
}
