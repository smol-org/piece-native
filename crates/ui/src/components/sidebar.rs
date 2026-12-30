use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, IntoElement, ParentElement, Pixels, RenderOnce, SharedString,
    Styled, Window, div, prelude::*, px,
};
use smallvec::SmallVec;

use crate::{
    components::{ClickHandler, Tooltip, focusable, tooltip::SHOW_DELAY, use_focus},
    icon::Icon,
    theme::{ActiveTheme, TEXT_BASE, TEXT_XS, radius},
    util::{h_flex, v_flex},
};

const RAIL_WIDTH: Pixels = px(44.);

/// gpui's `.tooltip()` takes one closure type, and the two tooltip builders return different ones.
type TooltipBuilder = Box<dyn Fn(&mut Window, &mut App) -> gpui::AnyView>;

/// The app's navigation column. Put `SidebarSection`s and `SidebarItem`s inside. `collapsed`
/// narrows it to a rail of icons; give its items `collapsed` too.
#[derive(IntoElement)]
pub struct Sidebar {
    width: Pixels,
    collapsed: bool,
    header: Option<AnyElement>,
    footer: Option<AnyElement>,
    children: SmallVec<[AnyElement; 4]>,
}

impl Sidebar {
    pub fn new() -> Self {
        Self {
            width: px(220.),
            collapsed: false,
            header: None,
            footer: None,
            children: SmallVec::new(),
        }
    }

    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }

    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }
}

impl Default for Sidebar {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for Sidebar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Sidebar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let collapsed = self.collapsed;
        let pad = if collapsed { px(6.) } else { px(8.) };
        v_flex()
            .w(if collapsed { RAIL_WIDTH } else { self.width })
            .h_full()
            .flex_none()
            .bg(theme.colors.content1)
            .border_r_1()
            .border_color(theme.colors.border)
            .text_size(TEXT_BASE)
            .text_color(theme.colors.foreground)
            .children(self.header.map(|header| {
                div()
                    .when(collapsed, |this| this.flex().justify_center())
                    .px(if collapsed { pad } else { px(12.) })
                    .py(px(10.))
                    .child(header)
            }))
            .child(
                v_flex()
                    .id("sidebar-scroll")
                    .flex_1()
                    .overflow_y_scroll()
                    .when(collapsed, |this| this.items_center())
                    .px(pad)
                    .py(px(6.))
                    .gap(if collapsed { px(8.) } else { px(14.) })
                    .children(self.children),
            )
            .children(self.footer.map(|footer| {
                div()
                    .when(collapsed, |this| this.flex().justify_center())
                    .px(pad)
                    .py(pad)
                    .when(!collapsed, |this| {
                        this.border_t_1().border_color(theme.colors.border)
                    })
                    .child(footer)
            }))
    }
}

#[derive(IntoElement)]
pub struct SidebarSection {
    title: Option<SharedString>,
    children: SmallVec<[AnyElement; 8]>,
}

impl SidebarSection {
    pub fn new() -> Self {
        Self {
            title: None,
            children: SmallVec::new(),
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }
}

impl Default for SidebarSection {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for SidebarSection {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SidebarSection {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let muted = cx.theme().muted();
        v_flex()
            .gap(px(1.))
            .children(self.title.map(|title| {
                div()
                    .px(px(8.))
                    .pb(px(4.))
                    .text_size(TEXT_XS)
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(muted)
                    .child(title)
            }))
            .children(self.children)
    }
}

#[derive(IntoElement)]
pub struct SidebarItem {
    id: ElementId,
    label: SharedString,
    icon: Option<Icon>,
    end: Option<AnyElement>,
    shortcut: Option<SharedString>,
    collapsed: bool,
    selected: bool,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl SidebarItem {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            end: None,
            shortcut: None,
            collapsed: false,
            selected: false,
            disabled: false,
            on_click: None,
        }
    }

    /// Shows only the icon, with the label in a tooltip. For a collapsed `Sidebar`.
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    /// A key combination shown next to the label in the icon-only tooltip.
    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Something on the right, like a count chip.
    pub fn end(mut self, element: impl IntoElement) -> Self {
        self.end = Some(element.into_any_element());
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SidebarItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = use_focus(&self.id, window, cx);
        let theme = cx.theme();
        let (hover, muted, foreground) = (theme.hover(), theme.muted(), theme.colors.foreground);
        let (selected_bg, accent) = (theme.pressed(), theme.colors.primary);
        let icon_only = self.collapsed && self.icon.is_some();
        let tooltip: Option<TooltipBuilder> = icon_only.then(|| match self.shortcut.clone() {
            Some(shortcut) => Box::new(Tooltip::with_shortcut(self.label.clone(), shortcut)) as _,
            None => Box::new(Tooltip::text(self.label.clone())) as _,
        });
        h_flex()
            .id(self.id)
            .relative()
            .h(px(30.))
            .map(|this| {
                if icon_only {
                    this.w(px(32.)).h(px(32.)).justify_center()
                } else {
                    this.px(px(8.)).gap(px(8.))
                }
            })
            .rounded(radius::MD)
            .text_color(if self.selected {
                foreground
            } else {
                foreground.opacity(0.8)
            })
            .when(self.selected, |this| {
                this.bg(selected_bg).font_weight(gpui::FontWeight::MEDIUM)
            })
            .when(!self.selected && !self.disabled, |this| {
                this.hover(|style| style.bg(hover))
            })
            .when(self.disabled, |this| this.opacity(0.45))
            .when(icon_only && self.selected, |this| {
                // Without a label the selected item needs more than a tint to stand out.
                this.child(
                    div()
                        .absolute()
                        .left(px(-6.))
                        .top(px(8.))
                        .bottom(px(8.))
                        .w(px(2.))
                        .rounded_r(px(1.))
                        .bg(accent),
                )
            })
            .when_some(tooltip, |this, tooltip| {
                this.tooltip(tooltip).tooltip_show_delay(SHOW_DELAY)
            })
            .role(gpui::accesskit::Role::Link)
            .aria_label(self.label.clone())
            .when_some(
                self.on_click.filter(|_| !self.disabled),
                |this, on_click| {
                    focusable(this, &focus, cx)
                        .cursor_pointer()
                        .on_click(move |event, window, cx| on_click(event, window, cx))
                },
            )
            .children(self.icon.map(|icon| {
                icon.size_if_unset(if icon_only { px(17.) } else { px(16.) })
                    .color_if_unset(if self.selected { foreground } else { muted })
            }))
            .when(!icon_only, |this| {
                this.child(div().flex_1().truncate().child(self.label))
                    .children(self.end)
            })
    }
}
