use gpui::{
    App, AvailableSpace, Bounds, ContentMask, ElementId, ElementInputHandler, Entity,
    GlobalElementId, Hsla, LayoutId, PaintQuad, Pixels, Point, Size, Style, TextRun,
    UnderlineStyle, Window, WrappedLine, fill, point, px, relative, size,
};

use super::state::InputState;

pub(super) struct LineInfo {
    pub(super) line: WrappedLine,
    // Byte offset of this hard line in the displayed text.
    pub(super) start: usize,
    pub(super) y: Pixels,
}

pub(super) struct TextLayout {
    pub(super) lines: Vec<LineInfo>,
    pub(super) line_height: Pixels,
}

impl TextLayout {
    pub(super) fn position_for_display(&self, index: usize) -> Point<Pixels> {
        for info in &self.lines {
            if index <= info.start + info.line.len() {
                let local = index.saturating_sub(info.start);
                let p = info
                    .line
                    .position_for_index(local, self.line_height)
                    .unwrap_or_default();
                return point(p.x, p.y + info.y);
            }
        }
        point(px(0.), px(0.))
    }

    pub(super) fn display_index_for(&self, position: Point<Pixels>) -> usize {
        let Some(first) = self.lines.first() else {
            return 0;
        };
        if position.y < px(0.) {
            return first.start;
        }
        let mut chosen = first;
        for info in &self.lines {
            if position.y >= info.y {
                chosen = info;
            }
        }
        let local = point(position.x, position.y - chosen.y);
        let ix = match chosen
            .line
            .closest_index_for_position(local, self.line_height)
        {
            Ok(ix) | Err(ix) => ix,
        };
        chosen.start + ix.min(chosen.line.len())
    }
}

pub(super) struct TextElement {
    pub(super) state: Entity<InputState>,
    pub(super) disabled: bool,
    pub(super) text_color: Hsla,
    pub(super) placeholder_color: Hsla,
    pub(super) cursor_color: Hsla,
    pub(super) selection_color: Hsla,
}

pub(super) struct Prepaint {
    pub(super) quads: Vec<PaintQuad>,
    pub(super) cursor: Option<PaintQuad>,
}

impl gpui::Element for TextElement {
    type RequestLayoutState = ();
    type PrepaintState = Prepaint;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let state = self.state.read(cx);
        let line_height = window.line_height();
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        if !state.multiline {
            style.size.height = line_height.into();
            return (window.request_layout(style, [], cx), ());
        }
        // Measured with the width layout gives it. Going by the last frame's rows left the field a
        // row short after a new line, with the text above scrolled out of it.
        let text = if state.content.is_empty() {
            state.placeholder.clone()
        } else {
            state.display_text()
        };
        let (min_rows, max_rows) = (state.min_rows, state.max_rows);
        let text_style = window.text_style();
        let font_size = text_style.font_size.to_pixels(window.rem_size());
        let run = TextRun {
            len: text.len(),
            font: text_style.font(),
            color: self.text_color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let measure = move |known: Size<Option<Pixels>>,
                            available: Size<AvailableSpace>,
                            window: &mut Window,
                            _: &mut App| {
            let width = known.width.or(match available.width {
                AvailableSpace::Definite(width) => Some(width),
                _ => None,
            });
            let lines = window
                .text_system()
                .shape_text(
                    text.clone(),
                    font_size,
                    std::slice::from_ref(&run),
                    width,
                    None,
                )
                .unwrap_or_default();
            let rows: usize = lines
                .iter()
                .map(|line| line.wrap_boundaries().len() + 1)
                .sum();
            size(
                width.unwrap_or_default(),
                line_height * rows.clamp(min_rows, max_rows) as f32,
            )
        };
        (window.request_measured_layout(style, measure), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.state.update(cx, |state, cx| state.keep_caret(cx));
        let line_height = window.line_height();
        let style = window.text_style();
        let font_size = style.font_size.to_pixels(window.rem_size());
        let state = self.state.read(cx);
        let showing_placeholder = state.content.is_empty();
        let (text, color) = if showing_placeholder {
            (state.placeholder.clone(), self.placeholder_color)
        } else {
            (state.display_text(), self.text_color)
        };
        let base_run = TextRun {
            len: text.len(),
            font: style.font(),
            color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let runs = match state.marked_range.as_ref().filter(|_| !showing_placeholder) {
            Some(marked) => {
                let marked = state.display_offset(marked.start)..state.display_offset(marked.end);
                vec![
                    TextRun {
                        len: marked.start,
                        ..base_run.clone()
                    },
                    TextRun {
                        len: marked.end - marked.start,
                        underline: Some(UnderlineStyle {
                            color: Some(color),
                            thickness: px(1.),
                            wavy: false,
                        }),
                        ..base_run.clone()
                    },
                    TextRun {
                        len: text.len() - marked.end,
                        ..base_run
                    },
                ]
            }
            None => vec![base_run],
        };
        let wrap_width = state.multiline.then_some(bounds.size.width);
        let shaped = window
            .text_system()
            .shape_text(text.clone(), font_size, &runs, wrap_width, None)
            .unwrap_or_default();

        let mut lines = Vec::with_capacity(shaped.len());
        let mut start = 0;
        let mut y = px(0.);
        let mut visual_rows = 0;
        for line in shaped {
            let rows = line.wrap_boundaries().len() + 1;
            let len = line.len();
            lines.push(LineInfo { line, start, y });
            start += len + 1;
            y += line_height * rows as f32;
            visual_rows += rows;
        }
        let layout = TextLayout { lines, line_height };

        let (cursor_display, selection) = if showing_placeholder {
            (0, 0..0)
        } else {
            (
                state.display_offset(state.cursor_offset()),
                state.display_offset(state.selected_range.start)
                    ..state.display_offset(state.selected_range.end),
            )
        };
        let cursor_pos = layout.position_for_display(cursor_display);

        // Keep the cursor in view: sideways for a single line, up and down for a textarea.
        let mut scroll = state.scroll;
        if state.multiline {
            let content_height = line_height * visual_rows as f32;
            if cursor_pos.y < scroll.y {
                scroll.y = cursor_pos.y;
            } else if cursor_pos.y + line_height > scroll.y + bounds.size.height {
                scroll.y = cursor_pos.y + line_height - bounds.size.height;
            }
            scroll.y = scroll
                .y
                .min((content_height - bounds.size.height).max(px(0.)))
                .max(px(0.));
            scroll.x = px(0.);
        } else {
            let width = layout
                .lines
                .first()
                .map_or(px(0.), |info| info.line.width());
            let room = bounds.size.width - px(2.);
            if cursor_pos.x < scroll.x {
                scroll.x = cursor_pos.x;
            } else if cursor_pos.x > scroll.x + room {
                scroll.x = cursor_pos.x - room;
            }
            scroll.x = scroll.x.min((width - room).max(px(0.))).max(px(0.));
            scroll.y = px(0.);
        }
        let origin = bounds.origin - scroll;

        let mut quads = Vec::new();
        if !selection.is_empty() {
            let a = layout.position_for_display(selection.start);
            let b = layout.position_for_display(selection.end);
            if a.y == b.y {
                quads.push(fill(
                    Bounds::from_corners(origin + a, origin + point(b.x, b.y + line_height)),
                    self.selection_color,
                ));
            } else {
                let right = bounds.size.width + scroll.x;
                quads.push(fill(
                    Bounds::from_corners(origin + a, origin + point(right, a.y + line_height)),
                    self.selection_color,
                ));
                if b.y > a.y + line_height {
                    quads.push(fill(
                        Bounds::from_corners(
                            origin + point(px(0.), a.y + line_height),
                            origin + point(right, b.y),
                        ),
                        self.selection_color,
                    ));
                }
                quads.push(fill(
                    Bounds::from_corners(
                        origin + point(px(0.), b.y),
                        origin + point(b.x, b.y + line_height),
                    ),
                    self.selection_color,
                ));
            }
        }
        let cursor = (selection.is_empty() && state.caret_shown).then(|| {
            fill(
                Bounds::new(
                    origin + point(cursor_pos.x, cursor_pos.y + px(2.)),
                    size(px(1.5), line_height - px(4.)),
                ),
                self.cursor_color,
            )
        });

        self.state.update(cx, |state, _| {
            state.scroll = scroll;
            state.layout = Some(layout);
            state.bounds = Some(bounds);
        });

        Prepaint { quads, cursor }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = self.state.read(cx).focus_handle.clone();
        if !self.disabled {
            window.handle_input(
                &focus_handle,
                ElementInputHandler::new(bounds, self.state.clone()),
                cx,
            );
        }
        let line_height = window.line_height();
        let scroll = self.state.read(cx).scroll;
        let origin = bounds.origin - scroll;

        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            for quad in prepaint.quads.drain(..) {
                window.paint_quad(quad);
            }
            let layout = self.state.update(cx, |state, _| state.layout.take());
            if let Some(layout) = layout.as_ref() {
                for info in &layout.lines {
                    info.line
                        .paint(
                            origin + point(px(0.), info.y),
                            line_height,
                            gpui::TextAlign::Left,
                            None,
                            window,
                            cx,
                        )
                        .ok();
                }
            }
            self.state.update(cx, |state, _| state.layout = layout);
            if focus_handle.is_focused(window)
                && let Some(cursor) = prepaint.cursor.take()
            {
                window.paint_quad(cursor);
            }
        });
    }
}
