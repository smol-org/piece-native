use gpui::{AnyElement, Context, IntoElement, Window, div, prelude::*, px};
use std::time::Duration;

use gpui::WeakEntity;
use piece_native::{
    ActiveTheme, AnchoredTooltip, Button, Color, ContextMenu, Drawer, DrawerPlacement, DrawerSize,
    DropdownMenu, IconName, Kbd, MenuItem, Modal, ModalSize, Placement, Popover, Select,
    SelectOption, Toast, Tooltip, TooltipPlacement, Variant, h_flex, theme, toast, toast_promise,
    v_flex,
};

use crate::gallery::{Gallery, Page};

pub fn render(g: &mut Gallery, _window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let muted = cx.theme().muted();
    let preview: AnyElement = match g.page {
        Page::Tooltip => v_flex()
            .gap(px(20.))
            .child(
                h_flex()
                    .gap(px(10.))
                    .child(Button::icon("tt-copy", IconName::Copy, "Copy"))
                    .child(Button::icon("tt-trash", IconName::Trash, "Delete").color(Color::Danger))
                    .child(
                        div()
                            .id("tt-custom")
                            .px(px(10.))
                            .py(px(4.))
                            .rounded(theme::radius::MD)
                            .bg(cx.theme().colors.content2)
                            .child("Shortcut")
                            .tooltip(Tooltip::with_shortcut("Open the command palette", "Ctrl+K")),
                    )
                    .child(
                        div()
                            .id("tt-rich")
                            .px(px(10.))
                            .py(px(4.))
                            .rounded(theme::radius::MD)
                            .bg(cx.theme().colors.content2)
                            .child("Rich")
                            .tooltip(Tooltip::rich(|_, cx| {
                                v_flex()
                                    .w(px(220.))
                                    .gap(px(2.))
                                    .child(
                                        div()
                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                            .child("Storage"),
                                    )
                                    .child(
                                        div().text_color(cx.theme().muted()).child(
                                            "42 GB of 128 GB used. Old builds take most of it.",
                                        ),
                                    )
                            })),
                    ),
            )
            .child(
                h_flex().gap(px(10.)).children(
                    [
                        (TooltipPlacement::Top, "Top"),
                        (TooltipPlacement::Bottom, "Bottom"),
                        (TooltipPlacement::Left, "Left"),
                        (TooltipPlacement::Right, "Right"),
                    ]
                    .into_iter()
                    .map(|(placement, name)| {
                        AnchoredTooltip::new(
                            ("tt-side", placement as usize),
                            Button::new(("tt-side-button", placement as usize), name)
                                .variant(Variant::Faded),
                            format!("On the {}", name.to_lowercase()),
                        )
                        .placement(placement)
                    }),
                ),
            )
            .into_any_element(),
        Page::Popover => h_flex()
            .gap(px(10.))
            .child(
                Popover::new("pop-start")
                    .trigger(
                        Button::new("pop-start-trigger", "Open popover").variant(Variant::Faded),
                    )
                    .content(|_, cx| {
                        v_flex()
                            .w(px(240.))
                            .gap(px(4.))
                            .child(
                                div()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .child("Popover"),
                            )
                            .child(div().text_color(cx.theme().muted()).child(
                                "Any content goes here. The surface blurs what's behind it.",
                            ))
                    }),
            )
            .child(
                Popover::new("pop-end")
                    .placement(Placement::BottomEnd)
                    .trigger(
                        Button::new("pop-end-trigger", "Aligned to the end")
                            .variant(Variant::Faded),
                    )
                    .content(|_, _| div().w(px(200.)).child("Opens from the right edge.")),
            )
            .child({
                let gallery = cx.weak_entity();
                let density = g.popover_density.clone();
                Popover::new("pop-form")
                    .trigger(
                        Button::new("pop-form-trigger", "With a select").variant(Variant::Faded),
                    )
                    .content(move |_, _| {
                        let gallery = gallery.clone();
                        v_flex().w(px(240.)).child(
                            Select::new("pop-density")
                                .label("Density")
                                .full_width(true)
                                .options([
                                    SelectOption::new("compact", "Compact"),
                                    SelectOption::new("comfortable", "Comfortable"),
                                    SelectOption::new("spacious", "Spacious"),
                                ])
                                .selected(Some(density.clone()))
                                .on_change(move |value, _, cx| {
                                    let value = value.clone();
                                    gallery
                                        .update(cx, |this, cx| {
                                            this.popover_density = value;
                                            cx.notify();
                                        })
                                        .ok();
                                }),
                        )
                    })
            })
            .into_any_element(),
        Page::Dropdown => h_flex()
            .gap(px(10.))
            .child(
                DropdownMenu::new("file-menu")
                    .trigger(
                        Button::new("file-trigger", "File")
                            .variant(Variant::Faded)
                            .end_icon(IconName::ChevronDown),
                    )
                    .items(menu_items(g, cx)),
            )
            .child(
                DropdownMenu::new("more-menu")
                    .placement(Placement::BottomEnd)
                    .trigger(Button::icon(
                        "more-trigger",
                        IconName::MoreHorizontal,
                        "More actions",
                    ))
                    .items(menu_items(g, cx)),
            )
            .into_any_element(),
        Page::ContextMenu => ContextMenu::new(
            "area-menu",
            div()
                .h(px(160.))
                .w_full()
                .rounded(theme::radius::LG)
                .border_1()
                .border_dashed()
                .border_color(cx.theme().colors.border)
                .flex()
                .items_center()
                .justify_center()
                .text_color(muted)
                .child("Right click anywhere here"),
        )
        .items(menu_items(g, cx))
        .into_any_element(),
        Page::Modal => v_flex()
            .child(
                Button::new("open-modal", "Delete project")
                    .color(Color::Danger)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.modal_open = true;
                        cx.notify();
                    })),
            )
            .child(
                Modal::new("confirm-delete")
                    .open(g.modal_open)
                    .size(ModalSize::Sm)
                    .title("Delete this project?")
                    .description("Its files and history go with it.")
                    .child(div().text_color(muted).child("This can't be undone."))
                    .footer(
                        h_flex()
                            .gap(px(8.))
                            .child(
                                Button::new("modal-cancel", "Cancel")
                                    .variant(Variant::Ghost)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.modal_open = false;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("modal-delete", "Delete")
                                    .color(Color::Danger)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.modal_open = false;
                                        toast(Toast::success("Project deleted"), cx);
                                        cx.notify();
                                    })),
                            ),
                    )
                    .on_close(close(cx.entity().downgrade(), |this| {
                        this.modal_open = false
                    })),
            )
            .into_any_element(),
        Page::Toast => h_flex()
            .gap(px(10.))
            .flex_wrap()
            .child(
                Button::new("toast-default", "Default")
                    .variant(Variant::Faded)
                    .on_click(|_, _, cx| {
                        toast(Toast::new("Copied to clipboard"), cx);
                    }),
            )
            .child(
                Button::new("toast-success", "Success")
                    .color(Color::Success)
                    .on_click(|_, _, cx| {
                        toast(
                            Toast::success("Settings saved")
                                .description("They apply to every window."),
                            cx,
                        );
                    }),
            )
            .child(
                Button::new("toast-warning", "Warning")
                    .color(Color::Warning)
                    .on_click(|_, _, cx| {
                        toast(Toast::warning("Running low on space"), cx);
                    }),
            )
            .child(
                Button::new("toast-danger", "Sticky error")
                    .color(Color::Danger)
                    .on_click(|_, _, cx| {
                        toast(
                            Toast::danger("Sync failed")
                                .description("Stays until you close it.")
                                .duration(None),
                            cx,
                        );
                    }),
            )
            .child(
                Button::new("toast-action", "With action")
                    .variant(Variant::Faded)
                    .on_click(|_, _, cx| {
                        toast(
                            Toast::new("Message archived").action("Undo", |_, cx| {
                                toast(Toast::new("Moved back to the inbox"), cx);
                            }),
                            cx,
                        );
                    }),
            )
            .child(
                Button::new("toast-promise", "Promise")
                    .variant(Variant::Faded)
                    .on_click(|_, _, cx| {
                        let timer = cx.background_executor().timer(Duration::from_secs(2));
                        let task = cx.background_executor().spawn(async move {
                            timer.await;
                            Ok::<u32, String>(128)
                        });
                        toast_promise(
                            Toast::loading("Uploading files"),
                            task,
                            |count| Toast::success(format!("Uploaded {count} files")),
                            |error| Toast::danger("Upload failed").description(error.clone()),
                            cx,
                        );
                    }),
            )
            .into_any_element(),
        Page::Drawer => v_flex()
            .child(
                h_flex().gap(px(10.)).children(
                    [
                        (DrawerPlacement::Left, "Left"),
                        (DrawerPlacement::Right, "Right"),
                        (DrawerPlacement::Top, "Top"),
                        (DrawerPlacement::Bottom, "Bottom"),
                    ]
                    .into_iter()
                    .map(|(placement, name)| {
                        Button::new(("open-drawer", placement as usize), name)
                            .variant(Variant::Faded)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.drawer_placement = placement;
                                this.drawer_open = true;
                                cx.notify();
                            }))
                    }),
                ),
            )
            .child(
                Drawer::new("settings-drawer")
                    .open(g.drawer_open)
                    .placement(g.drawer_placement)
                    .size(DrawerSize::Sm)
                    .title("Filters")
                    .description("Narrow down what the list shows.")
                    .child(div().text_color(muted).child("Any content goes here."))
                    .footer(
                        h_flex()
                            .gap(px(8.))
                            .child(
                                Button::new("drawer-cancel", "Cancel")
                                    .variant(Variant::Ghost)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.drawer_open = false;
                                        cx.notify();
                                    })),
                            )
                            .child(Button::new("drawer-apply", "Apply").on_click(cx.listener(
                                |this, _, _, cx| {
                                    this.drawer_open = false;
                                    toast(Toast::success("Filters applied"), cx);
                                    cx.notify();
                                },
                            ))),
                    )
                    .on_close(close(cx.entity().downgrade(), |this| {
                        this.drawer_open = false
                    })),
            )
            .into_any_element(),
        Page::CommandPalette => h_flex()
            .gap(px(12.))
            .child(
                Button::new("open-palette", "Open palette")
                    .start_icon(IconName::Search)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.palette_open = true;
                        cx.notify();
                    })),
            )
            .child(Kbd::new("secondary-k"))
            .into_any_element(),
        _ => unreachable!("not an overlay page"),
    };
    preview
}

fn close(
    gallery: WeakEntity<Gallery>,
    set: fn(&mut Gallery),
) -> impl Fn(&mut Window, &mut gpui::App) + 'static {
    move |_, cx| {
        gallery
            .update(cx, |this, cx| {
                set(this);
                cx.notify();
            })
            .ok();
    }
}

fn menu_items(g: &Gallery, cx: &mut Context<Gallery>) -> Vec<MenuItem> {
    let gallery = cx.entity().downgrade();
    let show_grid = g.show_grid;
    let sort_item = |value: &'static str, label: &'static str| {
        let gallery = gallery.clone();
        MenuItem::radio(label, g.menu_sort == value, move |_, cx| {
            gallery
                .update(cx, |this, cx| {
                    this.menu_sort = value.into();
                    cx.notify();
                })
                .ok();
        })
    };
    vec![
        MenuItem::label("File"),
        MenuItem::new("New file", |_, cx| {
            toast(Toast::new("New file"), cx);
        })
        .icon(IconName::Plus)
        .shortcut("Ctrl+N"),
        MenuItem::new("Duplicate", |_, cx| {
            toast(Toast::new("Duplicated"), cx);
        })
        .icon(IconName::Copy)
        .shortcut("Ctrl+D"),
        MenuItem::new("Rename", |_, cx| {
            toast(Toast::new("Rename"), cx);
        })
        .icon(IconName::Edit)
        .disabled(true),
        MenuItem::separator(),
        MenuItem::checkbox("Show grid", show_grid, {
            let gallery = gallery.clone();
            move |_, cx| {
                gallery
                    .update(cx, |this, cx| {
                        this.show_grid = !this.show_grid;
                        cx.notify();
                    })
                    .ok();
            }
        }),
        MenuItem::submenu(
            "Sort by",
            [
                sort_item("name", "Name"),
                sort_item("date", "Date modified"),
                sort_item("size", "Size"),
            ],
        ),
        MenuItem::separator(),
        MenuItem::new("Delete", |_, cx| {
            toast(Toast::danger("Deleted"), cx);
        })
        .icon(IconName::Trash)
        .danger(true),
    ]
}
