use gpui::{AnyElement, Context, IntoElement, SharedString, Window, div, prelude::*, px};
use piece_native::{
    Accordion, AccordionItem, AccordionVariant, ActiveTheme, BreadcrumbItem, Breadcrumbs, Button,
    Chip, Color, ControlSize, IconName, Input, Pagination, Sidebar, SidebarItem, SidebarSection,
    Step, Steps, TabItem, Tabs, TabsVariant, TitleBar, Toast, Variant, h_flex, theme, toast,
    v_flex,
};

use crate::gallery::{Gallery, Page};

pub fn render(g: &mut Gallery, _window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let muted = cx.theme().muted();
    let preview: AnyElement = match g.page {
        // The window body under the bar is only there so the bar reads as the top of a window.
        Page::TitleBar => v_flex()
            .rounded(theme::radius::LG)
            .border_1()
            .border_color(cx.theme().colors.border)
            .overflow_hidden()
            .child(
                TitleBar::new()
                    .preview(true)
                    .when(g.props.title, |this| this.title("Notes"))
                    .when(g.props.center, |this| {
                        this.center(
                            div().w(px(220.)).child(
                                Input::new(&g.search_input)
                                    .size(ControlSize::Sm)
                                    .start_icon(IconName::Search),
                            ),
                        )
                    })
                    .child(div().flex_1())
                    .child(
                        Button::icon_only("new-note", IconName::Plus, "New note")
                            .size(ControlSize::Sm)
                            .variant(Variant::Light)
                            .color(Color::Default),
                    ),
            )
            .child(div().h(px(160.)).bg(cx.theme().colors.background))
            .into_any_element(),
        Page::Tabs => v_flex()
            .gap(px(16.))
            .child(
                Tabs::new("tabs")
                    .items([
                        TabItem::new("overview", "Overview"),
                        TabItem::new("activity", "Activity").icon(IconName::Bell),
                        TabItem::new("files", "Files").icon(IconName::Folder),
                        TabItem::new("archived", "Archived").disabled(true),
                        TabItem::icon_only("settings", IconName::Settings, "Settings"),
                    ])
                    .selected(g.tab.clone())
                    .variant(if g.props.underline {
                        TabsVariant::Underline
                    } else {
                        TabsVariant::Solid
                    })
                    .size(g.props.size)
                    .on_change(cx.listener(|this, key: &SharedString, _, cx| {
                        this.tab = key.clone();
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .text_color(muted)
                    .child(format!("Showing the {} panel.", g.tab)),
            )
            .into_any_element(),
        Page::Accordion => v_flex()
            .gap(px(24.))
            .max_w(px(560.))
            .child(accordion("light", AccordionVariant::Light))
            .child(accordion("bordered", AccordionVariant::Bordered))
            .child(accordion("splitted", AccordionVariant::Splitted))
            .into_any_element(),
        Page::Sidebar => {
            let c = g.props.collapsed;
            h_flex()
                .h(px(320.))
                .rounded(piece_native::theme::radius::LG)
                .border_1()
                .border_color(cx.theme().colors.border)
                .overflow_hidden()
                .child(
                    Sidebar::new()
                        .collapsed(c)
                        .when(!c, |this| {
                            this.header(
                                div()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .child("Workspace"),
                            )
                        })
                        .child(
                            SidebarSection::new()
                                .child(
                                    SidebarItem::new("home", "Home")
                                        .icon(IconName::Home)
                                        .collapsed(c)
                                        .shortcut("Ctrl+1")
                                        .selected(true),
                                )
                                .child(
                                    SidebarItem::new("inbox", "Inbox")
                                        .icon(IconName::Inbox)
                                        .collapsed(c)
                                        .shortcut("Ctrl+2")
                                        .end(
                                            Chip::new("count", "12")
                                                .size(piece_native::ControlSize::Sm),
                                        ),
                                )
                                .child(
                                    SidebarItem::new("files", "Files")
                                        .icon(IconName::Folder)
                                        .collapsed(c)
                                        .shortcut("Ctrl+3"),
                                ),
                        )
                        .child(
                            SidebarSection::new()
                                .when(!c, |this| this.title("Settings"))
                                .child(
                                    SidebarItem::new("prefs", "Preferences")
                                        .icon(IconName::Settings)
                                        .collapsed(c),
                                )
                                .child(
                                    SidebarItem::new("old", "Legacy")
                                        .icon(IconName::Layers)
                                        .collapsed(c)
                                        .disabled(true),
                                ),
                        )
                        .footer(
                            SidebarItem::new("profile", "Ada Lovelace")
                                .icon(IconName::User)
                                .collapsed(c),
                        ),
                )
                .child(div().flex_1().p(px(16.)).text_color(muted).child("Content"))
                .into_any_element()
        }
        Page::Breadcrumbs => Breadcrumbs::new("crumbs")
            .items([
                BreadcrumbItem::icon_only("home", IconName::Home, "Home"),
                BreadcrumbItem::new("projects", "Projects").icon(IconName::Folder),
                BreadcrumbItem::new("placeholder", "piece-native"),
                BreadcrumbItem::new("readme", "README.md"),
            ])
            .on_click(|key, _, cx| {
                toast(Toast::new(format!("Go to {key}")), cx);
            })
            .into_any_element(),
        Page::Pagination => v_flex()
            .gap(px(12.))
            .child(
                Pagination::new("pages")
                    .total(24)
                    .page(g.page_number)
                    .size(g.props.size)
                    .disabled(g.props.disabled)
                    .on_change(cx.listener(|this, page: &usize, _, cx| {
                        this.page_number = *page;
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .text_color(muted)
                    .child(format!("Page {} of 24", g.page_number)),
            )
            .into_any_element(),
        Page::Steps => v_flex()
            .gap(px(20.))
            .child(
                Steps::new("setup")
                    .steps([
                        Step::new("Account").description("Name and email"),
                        Step::new("Workspace").description("Pick a folder"),
                        Step::new("Theme").description("Light or dark"),
                        Step::new("Done"),
                    ])
                    .current(g.step)
                    .on_change(cx.listener(|this, step: &usize, _, cx| {
                        this.step = *step;
                        cx.notify();
                    })),
            )
            .child(
                h_flex()
                    .gap(px(8.))
                    .child(
                        Button::new("step-back", "Back")
                            .variant(Variant::Faded)
                            .disabled(g.step == 0)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.step = this.step.saturating_sub(1);
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("step-next", "Next")
                            .disabled(g.step >= 3)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.step = (this.step + 1).min(3);
                                cx.notify();
                            })),
                    ),
            )
            .into_any_element(),
        _ => unreachable!("not a navigation page"),
    };
    preview
}

fn accordion(id: &'static str, variant: AccordionVariant) -> impl IntoElement {
    Accordion::new(id)
        .variant(variant)
        .default_expanded("general")
        .item(
            AccordionItem::new(
                "general",
                "General",
                "Name, language and the default window size.",
            )
            .icon(IconName::Settings),
        )
        .item(
            AccordionItem::new(
                "notifications",
                "Notifications",
                "Which events make a sound or a toast.",
            )
            .subtitle("3 enabled")
            .icon(IconName::Bell),
        )
        .item(AccordionItem::new("advanced", "Advanced", "Nothing here yet.").disabled(true))
}
