use std::rc::Rc;

use gpui::{
    App, ElementId, IntoElement, RenderOnce, SharedString, Styled, Window, div, prelude::*, px,
};

use crate::{
    components::{ChangeHandler, focusable, use_focus},
    icon::{Icon, IconName},
    motion::{self, child_id, duration, ease},
    theme::{ActiveTheme, TEXT_SM, TEXT_XS},
    util::{h_flex, mix, v_flex},
};

pub struct Step {
    title: SharedString,
    description: Option<SharedString>,
}

impl Step {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// Progress through a flow like a setup wizard: done steps get a check, the current one is
/// highlighted. With `on_change`, done steps can be clicked to go back to.
#[derive(IntoElement)]
pub struct Steps {
    id: ElementId,
    steps: Vec<Step>,
    current: usize,
    on_change: Option<ChangeHandler<usize>>,
}

impl Steps {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            steps: Vec::new(),
            current: 0,
            on_change: None,
        }
    }

    pub fn step(mut self, step: Step) -> Self {
        self.steps.push(step);
        self
    }

    pub fn steps(mut self, steps: impl IntoIterator<Item = Step>) -> Self {
        self.steps.extend(steps);
        self
    }

    /// The step being worked on, counted from 0. Past the last one means all are done.
    pub fn current(mut self, current: usize) -> Self {
        self.current = current;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Steps {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let count = self.steps.len();
        let current = self.current;
        let progress: Vec<f32> = (0..count)
            .map(|ix| {
                let item_id = ElementId::NamedChild(
                    std::sync::Arc::new(self.id.clone()),
                    SharedString::from(ix.to_string()),
                );
                motion::tween(
                    child_id(&item_id, "done"),
                    if ix < current { 1. } else { 0. },
                    duration::GLIDE,
                    ease::out_cubic,
                    window,
                    cx,
                )
            })
            .collect();
        let focuses: Vec<_> = (0..count)
            .map(|ix| {
                let item_id = ElementId::NamedChild(
                    std::sync::Arc::new(self.id.clone()),
                    SharedString::from(ix.to_string()),
                );
                use_focus(&item_id, window, cx)
            })
            .collect();
        let theme = cx.theme();
        let (primary, on_primary, foreground, muted, track) = (
            theme.colors.primary,
            theme.colors.primary_foreground,
            theme.colors.foreground,
            theme.muted(),
            theme.track(),
        );

        let mut children = Vec::with_capacity(count * 2);
        for (ix, step) in self.steps.into_iter().enumerate() {
            let done = ix < current;
            let active = ix == current;
            if ix > 0 {
                // The line into this step fills as the step before it completes.
                children.push(
                    div()
                        .flex_1()
                        .min_w(px(16.))
                        .h(px(2.))
                        .mt(px(11.))
                        .rounded_full()
                        .bg(mix(track, primary, progress[ix - 1]))
                        .into_any_element(),
                );
            }
            let on_change = self.on_change.clone().filter(|_| done);
            let circle = div()
                .size(px(24.))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .text_size(TEXT_XS)
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .map(|this| {
                    if done {
                        this.bg(primary)
                            .child(Icon::new(IconName::Check).size(px(14.)).color(on_primary))
                    } else if active {
                        this.border_2()
                            .border_color(primary)
                            .text_color(primary)
                            .child((ix + 1).to_string())
                    } else {
                        this.border_2()
                            .border_color(track)
                            .text_color(muted)
                            .child((ix + 1).to_string())
                    }
                });
            children.push(
                v_flex()
                    .id(("step", ix))
                    .flex_none()
                    .items_center()
                    .gap(px(6.))
                    .max_w(px(140.))
                    .rounded(crate::theme::radius::MD)
                    .role(gpui::accesskit::Role::ListItem)
                    .aria_label(step.title.clone())
                    .when_some(on_change, |this, on_change| {
                        focusable(this, &focuses[ix], cx)
                            .cursor_pointer()
                            .on_click(move |_, window, cx| on_change(&ix, window, cx))
                    })
                    .child(circle)
                    .child(
                        v_flex()
                            .items_center()
                            .gap(px(2.))
                            .child(
                                div()
                                    .text_size(TEXT_SM)
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(if done || active { foreground } else { muted })
                                    .child(step.title),
                            )
                            .children(step.description.map(|description| {
                                div()
                                    .text_size(TEXT_XS)
                                    .text_color(muted)
                                    .text_center()
                                    .child(description)
                            })),
                    )
                    .into_any_element(),
            );
        }
        h_flex()
            .id(self.id)
            .w_full()
            .items_start()
            .gap(px(8.))
            .role(gpui::accesskit::Role::List)
            .children(children)
    }
}
