use std::{
    cell::Cell,
    rc::Rc,
    sync::{Arc, LazyLock},
};

use gpui::{Bounds, Div, FontFeatures, Hsla, Pixels, Rgba, Styled, canvas, div, prelude::*};

pub fn h_flex() -> Div {
    div().flex().flex_row().items_center()
}

pub fn v_flex() -> Div {
    div().flex().flex_col()
}

/// Digits of equal width, for numbers that change in place.
pub fn tabular_figures() -> FontFeatures {
    static TNUM: LazyLock<Arc<Vec<(String, u32)>>> =
        LazyLock::new(|| Arc::new(vec![("tnum".into(), 1)]));
    FontFeatures(TNUM.clone())
}

/// Blends two colors in RGB, `t` of the way from `a` to `b`.
pub fn mix(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let t = t.clamp(0., 1.);
    let (a, b) = (Rgba::from(a), Rgba::from(b));
    let lerp = |x: f32, y: f32| x + (y - x) * t;
    Hsla::from(Rgba {
        r: lerp(a.r, b.r),
        g: lerp(a.g, b.g),
        b: lerp(a.b, b.b),
        a: lerp(a.a, b.a),
    })
}

/// Remembers where an element was painted last frame, for anchoring popups and measuring tracks.
pub(crate) type BoundsCell = Rc<Cell<Option<Bounds<Pixels>>>>;

pub(crate) fn measure(cell: BoundsCell) -> impl IntoElement {
    canvas(move |bounds, _, _| cell.set(Some(bounds)), |_, _, _, _| {})
        .absolute()
        .inset_0()
}
