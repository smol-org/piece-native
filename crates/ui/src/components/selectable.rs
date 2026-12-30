use std::{collections::HashMap, ops::Range, rc::Rc};

use gpui::{
    App, Bounds, ClipboardItem, CursorStyle, DispatchPhase, Element, ElementId, EntityId,
    FocusHandle, Global, GlobalElementId, Hitbox, HitboxBehavior, Hsla, InspectorElementId,
    IntoElement, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels,
    Point, SharedString, StyledText, TextLayout, Window, WindowId, accesskit, canvas, fill, point,
    prelude::*,
};
use unicode_segmentation::UnicodeSegmentation;

// A press that moves less than this is still a click, so a link opens under an unsteady hand.
const DRAG_START: f32 = 3.;

/// A place in the text: which piece, then the byte in it.
type Pos = (usize, usize);

/// One run of text in a block, in reading order, and how it joins the others on the clipboard.
#[derive(Clone)]
pub(crate) struct Piece {
    pub text: SharedString,
    pub layout: TextLayout,
    pub links: Vec<(Range<usize>, String)>,
    /// What separates it from the piece before.
    pub gap: &'static str,
    /// What goes in front of it, like a list marker.
    pub lead: String,
    /// What goes in front of its other lines.
    pub indent: String,
}

/// How much one press takes, and what a drag from it grows by.
#[derive(Clone, Copy, PartialEq)]
enum Unit {
    Character,
    Word,
    Piece,
}

struct Selected {
    id: GlobalElementId,
    source: SharedString,
    focus: FocusHandle,
    /// Gets focus back when the selection goes away.
    before: Option<FocusHandle>,
    from: Range<Pos>,
    to: Range<Pos>,
    unit: Unit,
}

impl Selected {
    fn range(&self) -> Range<Pos> {
        self.from.start.min(self.to.start)..self.from.end.max(self.to.end)
    }
}

struct Press {
    id: GlobalElementId,
    at: Point<Pixels>,
    from: Range<Pos>,
    unit: Unit,
    link: Option<(usize, usize)>,
    dragging: bool,
}

#[derive(Default)]
struct Selection {
    selected: Option<Selected>,
    press: Option<Press>,
    /// What had the focus until the press that's being handled right now.
    left: Option<FocusHandle>,
}

/// One selection per window. It isn't element state, because a list drops that once the text
/// scrolls out of view.
#[derive(Default)]
struct Selections(HashMap<WindowId, Selection>);

impl Global for Selections {}

fn selection<'a>(window: &Window, cx: &'a mut App) -> &'a mut Selection {
    let id = window.window_handle().window_id();
    cx.default_global::<Selections>().0.entry(id).or_default()
}

fn owns(id: &GlobalElementId, window: &Window, cx: &mut App) -> bool {
    selection(window, cx)
        .selected
        .as_ref()
        .is_some_and(|s| s.id == *id)
}

/// What's selected in the text with this id. Text that only grew keeps its selection, anything
/// else loses it, and so does losing focus, since Ctrl C goes where the focus is.
pub(crate) fn selected(
    id: &GlobalElementId,
    source: &SharedString,
    window: &Window,
    cx: &mut App,
) -> Option<(Range<Pos>, FocusHandle)> {
    let state = selection(window, cx);
    let selected = state.selected.as_mut().filter(|s| s.id == *id)?;
    if !selected.focus.is_focused(window) || !source.starts_with(&*selected.source) {
        state.selected = None;
        return None;
    }
    selected.source = source.clone();
    Some((selected.range(), selected.focus.clone()))
}

fn clear(window: &mut Window, cx: &mut App) {
    let Some(selected) = selection(window, cx).selected.take() else {
        return;
    };
    if selected.focus.is_focused(window) {
        match selected.before {
            Some(before) => window.focus(&before, cx),
            None => window.blur(cx),
        }
    }
    window.refresh();
}

/// Takes the focus from a field because of a press outside of it. When the press lands on text,
/// that gives it back, or the selection wouldn't know where the focus goes afterwards.
pub(crate) fn blur_for_press(focus: &FocusHandle, window: &mut Window, cx: &mut App) {
    window.blur(cx);
    selection(window, cx).left = Some(focus.clone());
    window.defer(cx, |window, cx| selection(window, cx).left = None);
}

/// Like `clear`, for a press somewhere else. The focus goes back once the press is handled and
/// nothing took it: a field that has it any sooner lets go of it over the same press.
fn clear_for_press(window: &mut Window, cx: &mut App) {
    let Some(selected) = selection(window, cx).selected.take() else {
        return;
    };
    if selected.focus.is_focused(window) {
        match selected.before {
            Some(before) => {
                blur_for_press(&before, window, cx);
                window.defer(cx, move |window, cx| {
                    if window.focused(cx).is_none() {
                        window.focus(&before, cx);
                    }
                });
            }
            None => window.blur(cx),
        }
    }
    window.refresh();
}

/// The part of piece `ix` that's selected.
pub(crate) fn part(selected: &Range<Pos>, ix: usize, text: &str) -> Option<Range<usize>> {
    if ix < selected.start.0 || ix > selected.end.0 {
        return None;
    }
    let start = if ix == selected.start.0 {
        text.floor_char_boundary(selected.start.1)
    } else {
        0
    };
    let end = if ix == selected.end.0 {
        text.floor_char_boundary(selected.end.1)
    } else {
        text.len()
    };
    (start < end).then_some(start..end)
}

/// Whether the marker in front of piece `ix` goes along. It does from its start, once the
/// selection reaches past one piece.
pub(crate) fn takes_lead(selected: &Range<Pos>, ix: usize) -> bool {
    selected.start.0 != selected.end.0 && selected.start <= (ix, 0) && (ix, 0) < selected.end
}

fn plain(pieces: &[Piece], selected: &Range<Pos>) -> String {
    let mut out = String::new();
    for (ix, piece) in pieces.iter().enumerate() {
        // An empty table cell still counts, or the ones after it would move over.
        let empty = piece.text.is_empty() && selected.start < (ix, 0) && (ix, 0) < selected.end;
        let Some(part) = part(selected, ix, &piece.text).or(empty.then_some(0..0)) else {
            continue;
        };
        if !out.is_empty() {
            out.push_str(piece.gap);
        }
        if takes_lead(selected, ix) {
            out.push_str(&piece.lead);
        }
        let text = &piece.text[part];
        if selected.start.0 == selected.end.0 || piece.indent.is_empty() {
            out.push_str(text);
        } else {
            out.push_str(&text.replace('\n', &format!("\n{}", piece.indent)));
        }
    }
    out
}

pub(crate) fn copy(pieces: &[Piece], selected: &Range<Pos>, cx: &mut App) {
    let text = plain(pieces, selected);
    if !text.is_empty() {
        cx.write_to_clipboard(ClipboardItem::new_string(text));
    }
}

/// The boxes around `range`, one per visual line.
fn boxes(layout: &TextLayout, range: &Range<usize>) -> Vec<Bounds<Pixels>> {
    let height = layout.line_height();
    let mut origin = layout.bounds().origin;
    let mut out = Vec::new();
    let mut line_start = 0;
    for line in layout.line_layouts() {
        let shaped = &line.unwrapped_layout;
        let wraps = line
            .wrap_boundaries()
            .iter()
            .map(|wrap| shaped.runs[wrap.run_ix].glyphs[wrap.glyph_ix].index);
        let mut row_start = 0;
        for row_end in wraps.chain([line.len()]) {
            let inside = |ix: usize| ix.saturating_sub(line_start).clamp(row_start, row_end);
            let (start, end) = (inside(range.start), inside(range.end));
            if start < end {
                let x = |ix| origin.x + shaped.x_for_index(ix) - shaped.x_for_index(row_start);
                out.push(Bounds::from_corners(
                    point(x(start), origin.y),
                    point(x(end), origin.y + height),
                ));
            }
            origin.y += height;
            row_start = row_end;
        }
        line_start += line.len() + 1;
    }
    out
}

/// The gap between characters closest to `at`. `TextLayout` only tells which character it's on.
fn closest(layout: &TextLayout, at: Point<Pixels>) -> usize {
    let height = layout.line_height();
    let mut origin = layout.bounds().origin;
    if at.y < origin.y {
        return 0;
    }
    let mut line_start = 0;
    for line in layout.line_layouts() {
        let bottom = origin.y + line.size(height).height;
        if at.y < bottom {
            let (Ok(ix) | Err(ix)) = line.closest_index_for_position(at - origin, height);
            return line_start + ix;
        }
        origin.y = bottom;
        line_start += line.len() + 1;
    }
    line_start.saturating_sub(1)
}

/// The piece at `at`, or the nearest one. Height counts first, so next to a table row is that row.
fn nearest(pieces: &[Piece], at: Point<Pixels>) -> Option<usize> {
    let outside =
        |at: Pixels, from: Pixels, to: Pixels| f32::from((from - at).max(at - to)).max(0.);
    let distance = |piece: &Piece| {
        let bounds = piece.layout.bounds();
        (
            outside(at.y, bounds.top(), bounds.bottom()),
            outside(at.x, bounds.left(), bounds.right()),
        )
    };
    (0..pieces.len()).min_by(|&a, &b| {
        let (a, b) = (distance(&pieces[a]), distance(&pieces[b]));
        a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1))
    })
}

fn word(text: &str, ix: usize) -> Range<usize> {
    text.split_word_bound_indices()
        .map(|(start, word)| start..start + word.len())
        .find(|word| ix < word.end)
        .or_else(|| {
            let (start, _) = text.split_word_bound_indices().next_back()?;
            Some(start..text.len())
        })
        .unwrap_or(0..0)
}

fn taken(pieces: &[Piece], at: Point<Pixels>, unit: Unit) -> Option<Range<Pos>> {
    let ix = nearest(pieces, at)?;
    let piece = &pieces[ix];
    let range = match unit {
        Unit::Character => {
            let at = closest(&piece.layout, at);
            at..at
        }
        Unit::Word => {
            let (Ok(at) | Err(at)) = piece.layout.index_for_position(at);
            word(&piece.text, at)
        }
        Unit::Piece => 0..piece.text.len(),
    };
    Some((ix, range.start)..(ix, range.end))
}

fn link_at(pieces: &[Piece], at: Point<Pixels>) -> Option<(usize, usize)> {
    pieces.iter().enumerate().find_map(|(ix, piece)| {
        let link = piece.links.iter().position(|(range, _)| {
            boxes(&piece.layout, range)
                .iter()
                .any(|bounds| bounds.contains(&at))
        })?;
        Some((ix, link))
    })
}

/// Stretches the selection from the press to `to`, and takes the focus with the first of it.
fn select(source: &SharedString, to: Range<Pos>, window: &mut Window, cx: &mut App) {
    let Some(press) = &selection(window, cx).press else {
        return;
    };
    let (id, from, unit) = (press.id.clone(), press.from.clone(), press.unit);
    if let Some(selected) = &mut selection(window, cx).selected
        && selected.id == id
    {
        (selected.from, selected.to, selected.unit) = (from, to, unit);
        return;
    }
    clear(window, cx);
    let focus = cx.focus_handle();
    let before = window.focused(cx);
    window.focus(&focus, cx);
    selection(window, cx).selected = Some(Selected {
        id,
        source: source.clone(),
        focus,
        before,
        from,
        to,
        unit,
    });
}

/// Listens for the mouse over the text. Goes first in a `relative` parent the size of the text, so
/// what's drawn on top of it hears a press before it does and can stop it.
pub(crate) fn listener(
    id: GlobalElementId,
    source: SharedString,
    pieces: Rc<[Piece]>,
    view: EntityId,
) -> impl IntoElement {
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |_, hitbox, window, cx| listen(id, source, pieces, view, hitbox, window, cx),
    )
    .absolute()
    .inset_0()
}

fn listen(
    id: GlobalElementId,
    source: SharedString,
    pieces: Rc<[Piece]>,
    view: EntityId,
    hitbox: Hitbox,
    window: &mut Window,
    cx: &mut App,
) {
    // A cached view can be drawn again somewhere else, while the layouts keep the old place.
    fn local(at: Point<Pixels>, hitbox: &Hitbox, window: &Window) -> Point<Pixels> {
        at - (window.hitbox_bounds(hitbox).origin - hitbox.origin)
    }

    if owns(&id, window, cx) {
        let (id, hitbox) = (id.clone(), hitbox.clone());
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
            if phase == DispatchPhase::Capture
                && event.button == MouseButton::Left
                && !hitbox.is_hovered(window)
                && owns(&id, window, cx)
            {
                clear_for_press(window, cx);
            }
        });
    }

    window.on_mouse_event({
        let (id, source, pieces, hitbox) =
            (id.clone(), source.clone(), pieces.clone(), hitbox.clone());
        move |event: &MouseDownEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble
                || event.button != MouseButton::Left
                || !hitbox.is_hovered(window)
            {
                return;
            }
            let at = local(event.position, &hitbox, window);
            let owned = owns(&id, window, cx);
            let kept = selection(window, cx)
                .selected
                .as_ref()
                .filter(|_| owned && event.modifiers.shift && event.click_count == 1)
                .map(|s| (s.from.clone(), s.unit));
            let extends = kept.is_some();
            let unit = match (&kept, event.click_count) {
                (Some((_, unit)), _) => *unit,
                (None, 2) => Unit::Word,
                (None, 3..) => Unit::Piece,
                _ => Unit::Character,
            };
            let Some(to) = taken(&pieces, at, unit) else {
                return;
            };
            let left = selection(window, cx).left.take();
            let given_back = left.filter(|_| window.focused(cx).is_none());
            if let Some(left) = &given_back {
                window.focus(left, cx);
            }
            let selects = extends || unit != Unit::Character;
            if !selects {
                clear(window, cx);
            }
            selection(window, cx).press = Some(Press {
                id: id.clone(),
                at,
                from: kept.map_or_else(|| to.clone(), |(from, _)| from),
                unit,
                link: link_at(&pieces, at).filter(|_| !selects),
                dragging: selects,
            });
            if selects {
                select(&source, to, window, cx);
            }
            // Whatever is focusable around the text would take the focus next.
            if selects || owned || given_back.is_some() {
                window.prevent_default();
            }
            cx.notify(view);
        }
    });

    // Both of these also hear about the mouse outside of the text, where a drag may go.
    window.on_mouse_event({
        let (id, pieces, hitbox) = (id.clone(), pieces.clone(), hitbox.clone());
        move |event: &MouseMoveEvent, phase, window, cx| {
            if phase != DispatchPhase::Capture {
                return;
            }
            let Some(press) = selection(window, cx)
                .press
                .as_mut()
                .filter(|press| press.id == id)
            else {
                return;
            };
            if !event.dragging() {
                selection(window, cx).press = None;
                return;
            }
            let (from, unit, dragging) = (press.at, press.unit, press.dragging);
            let at = local(event.position, &hitbox, window);
            if !dragging && (at - from).magnitude() < f64::from(DRAG_START) {
                return;
            }
            press_moved(window, cx);
            if let Some(to) = taken(&pieces, at, unit) {
                select(&source, to, window, cx);
                cx.notify(view);
            }
        }
    });

    window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
        if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
            return;
        }
        let state = selection(window, cx);
        let Some(press) = state.press.take_if(|press| press.id == id) else {
            return;
        };
        let at = local(event.position, &hitbox, window);
        if !press.dragging
            && hitbox.is_hovered(window)
            && let Some((piece, link)) = press.link
            && link_at(&pieces, at) == press.link
        {
            cx.open_url(&pieces[piece].links[link].1);
        }
    });
}

fn press_moved(window: &Window, cx: &mut App) {
    if let Some(press) = &mut selection(window, cx).press {
        press.dragging = true;
    }
}

/// Text that draws its selection between the backgrounds of its runs and the letters.
pub(crate) struct SelectableText {
    id: ElementId,
    piece: Piece,
    text: StyledText,
    selected: Option<Range<usize>>,
    color: Hsla,
}

impl SelectableText {
    pub fn new(
        id: ElementId,
        piece: Piece,
        text: StyledText,
        selected: Option<Range<usize>>,
        color: Hsla,
    ) -> Self {
        Self {
            id,
            piece,
            text,
            selected,
            color,
        }
    }
}

impl Element for SelectableText {
    type RequestLayoutState = ();
    type PrepaintState = (Hitbox, Vec<Hitbox>);

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn a11y_role(&self) -> Option<accesskit::Role> {
        Some(accesskit::Role::Label)
    }

    fn write_a11y_info(&self, node: &mut accesskit::Node) {
        node.set_value(self.piece.text.to_string());
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        self.text.request_layout(None, inspector_id, window, cx)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.text
            .prepaint(None, inspector_id, bounds, layout, window, cx);
        let text = window.insert_hitbox(bounds, HitboxBehavior::Normal);
        let links = self
            .piece
            .links
            .iter()
            .flat_map(|(range, _)| boxes(&self.piece.layout, range))
            .map(|bounds| window.insert_hitbox(bounds, HitboxBehavior::Normal))
            .collect();
        (text, links)
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut (),
        (text, links): &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        window.set_cursor_style(CursorStyle::IBeam, text);
        for link in links {
            window.set_cursor_style(CursorStyle::PointingHand, link);
        }
        let Some(selected) = &self.selected else {
            self.text
                .paint(None, inspector_id, bounds, layout, &mut (), window, cx);
            return;
        };
        let painted = self.piece.layout.paint_background(window, cx);
        for bounds in boxes(&self.piece.layout, selected) {
            window.paint_quad(fill(bounds, self.color));
        }
        if let Err(error) = painted.and_then(|()| self.piece.layout.paint_foreground(window, cx)) {
            log::error!("failed to paint selected text: {error:#}");
        }
    }
}
