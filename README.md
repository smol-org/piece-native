<h1>
  <img src="docs/logo-dark.svg" width="48" align="center" />
  piece-native
</h1>

A component library for native desktop applications built on [GPUI](https://github.com/sonorahq/gpui).

![The gallery, showing the Button page](docs/gallery.png)

Currently developed and tested on Linux (Wayland and X11). The library is under active development and breaking changes are expected.

## Try the gallery

The gallery shows every component with live props, the code for what you see, and its API.

```sh
git clone https://github.com/smol-org/piece-native
cd piece-native
cargo run -p piece-native --features gallery
```

The Rust version is pinned in `rust-toolchain.toml`, and rustup picks it up by itself. On Linux, GPUI links against a few system libraries. On Debian or Ubuntu:

```sh
sudo apt install pkg-config libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev \
  libx11-xcb-dev libxcb1-dev libfontconfig-dev libfreetype-dev
```

## Add it to an app

piece-native isn't on crates.io, because it depends on a GPUI fork pinned by commit. Depend on it by git (or by path to a local checkout), and pin the same GPUI commit in your app so Cargo only builds one GPUI:

```toml
[dependencies]
piece-native = { git = "https://github.com/smol-org/piece-native" }
gpui = { git = "https://github.com/sonorahq/gpui", rev = "c208660a094818e9c0e9aca8c9611568fc939ad3" }
gpui_platform = { git = "https://github.com/sonorahq/gpui", rev = "c208660a094818e9c0e9aca8c9611568fc939ad3", features = ["font-kit", "wayland", "x11"] }
```

Without the `wayland` or `x11` feature, GPUI runs headless and silently opens no window.

A window with a title bar and a button that shows a toast:

```rust
use gpui::{App, Context, Window, prelude::*, px, size};
use piece_native::{Assets, Button, Color, Root, TitleBar, Toast, toast, v_flex};

struct Hello;

impl Render for Hello {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Root::new(
            v_flex()
                .size_full()
                .child(TitleBar::new().title("Hello"))
                .child(
                    v_flex().flex_1().items_center().justify_center().child(
                        Button::new("greet", "Say hello")
                            .color(Color::Primary)
                            .on_click(|_, _, cx| {
                                toast(Toast::new("Hello from piece-native"), cx);
                            }),
                    ),
                ),
        )
    }
}

fn main() {
    gpui_platform::application()
        .with_assets(Assets)
        .run(|cx: &mut App| {
            piece_native::init(cx);
            let options = piece_native::window_options("Hello", size(px(640.), px(420.)), cx);
            cx.open_window(options, |_, cx| cx.new(|_| Hello)).detach();
        });
}
```

Initialization:

- Pass `piece_native::Assets` to `with_assets`, so the font and icons load.
- Call `piece_native::init(cx)` once, before opening a window. It loads Inter, sets up the theme and binds the keys the components use.
- Open windows with `piece_native::window_options`. It asks for a frameless, transparent window.
- Wrap each window's content in `Root`. It draws the window frame, the resize edges and the toast layer.

## How components work

Components are builders you create in `render`, like GPUI's own elements.

- Component state is managed by the application. A checkbox shows `.checked(value)` and reports clicks through `.on_change(...)`, and you store the value. Only transient UI state, like whether a menu is open, lives inside the component.
- Anything interactive takes an id in its constructor. The id keeps its internal state and focus across frames, so it has to be stable and unique within the window.
- Text fields are the exception: `Input` needs an `InputState` entity, which you create once and keep. Read its value, or subscribe to its `InputEvent`s.
- Icon-only controls take their accessible label in the constructor, like `Button::icon_only(id, icon, "Settings")`, so you can't leave it out. So do the form controls, like `Switch::new(id, "Wi-Fi")`, which draw it only with `.show_label()`. `Input` takes `.label(..)`, or `.aria_label(..)` when the label is already on screen.
- `Field::row("Wi-Fi", |label| Switch::new("wifi", label))` is a settings line: label and description on the left, control on the right.

```rust
// in your view's constructor
let name = cx.new(|cx| InputState::new(window, cx).placeholder("Ada Lovelace"));

// in render
Input::new(&self.name).label("Name");
Switch::new("wifi", "Wi-Fi")
    .show_label()
    .checked(self.wifi)
    .on_change(cx.listener(|this, checked: &bool, _, cx| {
        this.wifi = *checked;
        cx.notify();
    }));
```

## Theme

The theme follows the system's light or dark appearance until the app picks one. Read it anywhere with `cx.theme()`:

```rust
use piece_native::{ActiveTheme, Theme, ThemePreference};

let muted = cx.theme().muted();
Theme::set_preference(ThemePreference::Dark, cx);
```

`Theme::set_accent` switches between the brand color and a neutral accent, and `Theme::set_icon_variant` picks the icon style for the whole app. For readable text, `muted()` is the lightest color to use. `subtle()` is for placeholders and decoration only.

Colors, radii and the type and spacing scales come from [piece-tokens](https://github.com/smol-org/piece-tokens).

## Components

- **Inputs:** Button, Checkbox, ColorPicker, Combobox, DatePicker, Field, Input (also multi-line), NumberInput, RadioGroup, ScrubField, SegmentedControl, Select, Slider, Switch, ToggleGroup
- **Display:** Alert, Avatar, AvatarGroup, Badge, Calendar, Card, Chip, CircularProgress, Divider, EmptyState, Icon, Kbd, ListRow, Progress, Skeleton, Spinner, SplitPane, Table, Tree
- **Navigation:** Accordion, Breadcrumbs, Pagination, Sidebar, Steps, Tabs
- **Overlays and feedback:** CommandPalette, ContextMenu, Drawer, DropdownMenu, Modal, Popover, Toast, Tooltip
- **Window:** Root, TitleBar

The gallery describes when to use each one, and what to use instead when it doesn't fit.

## Custom components

`piece_native::custom` has what the built-in controls are made of, so a component of your own can behave the same way: `focusable` and `use_focus` for tab stops with the focus ring, `floating_surface` for the blurred popover look, the `Dismiss` action Escape sends inside menus and modals, and `STEPPER_CONTEXT` with `StepUp` and `StepDown` for a value the arrow keys move.

## Icons

`IconName` lists the built-in icons. They come from the free [HugeIcons](https://hugeicons.com) set (MIT, see `assets/icons/free/LICENSE.md`), which has one style, so `Theme::set_icon_variant` changes nothing with them. The `pro-icons` feature swaps in the HugeIcons Pro stroke, solid and duotone sets, but those can't be redistributed, so it only builds for the maintainers.

For icons of your own, use `Icon::named("my-icon")`. It loads `icons/<variant>/my-icon.svg`, so give `with_assets` an asset source of your own that serves those files and hands every other path to `piece_native::Assets`.

## Contributing

```sh
cargo run -p piece-native --features gallery   # the gallery
cargo test
cargo clippy --workspace --all-targets --features gallery
cargo fmt
```

Leave out `--all-features`: it turns on `pro-icons`, which needs the maintainers' private icon set. CI runs the same commands and fails on any warning.

A few things that aren't obvious from the code:

- `crates/ui/src/theme/tokens.rs` is generated. Change `tokens.json` in [piece-tokens](https://github.com/smol-org/piece-tokens) instead.
- Animation timings and curves live in `crates/ui/src/motion.rs`.
- Hover feedback changes color only, never size.

## License

MIT, see `LICENSE`. Inter, in `assets/fonts`, is under the SIL Open Font License. The icons in `assets/icons/free` are HugeIcons' free set, also MIT.
