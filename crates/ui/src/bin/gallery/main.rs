mod brand;
mod code;
mod gallery;
mod pages;
mod props;

use gpui::{App, prelude::*, px, size};
use gpui_platform::application;
use piece_native::Assets;

fn main() {
    // gpui reports window and GPU failures through `log`, so without a logger they vanish.
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();

    application().with_assets(Assets).run(|cx: &mut App| {
        piece_native::init(cx);
        gallery::bind_keys(cx);
        let options = piece_native::window_options(brand::NAME, size(px(1320.), px(840.)), cx);
        let opening = cx.open_window(options, |window, cx| {
            cx.new(|cx| gallery::Gallery::new(window, cx))
        });
        // With no window the app would otherwise sit idle forever, so fail loudly instead.
        cx.spawn(async move |cx| {
            if let Err(error) = opening.await {
                log::error!("failed to open the gallery window: {error:#}");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        cx.activate(true);
    });
}
