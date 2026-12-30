use std::{ops::Range, rc::Rc};

use gpui::{
    AnyElement, App, ClipboardItem, Div, ElementId, FontStyle, FontWeight, HighlightStyle,
    IntoElement, MouseButton, RenderOnce, SharedString, StrikethroughStyle, Styled, StyledText,
    UnderlineStyle, Window, div, prelude::*, px,
};
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};

use crate::{
    components::{
        Button,
        input::Copy,
        selectable::{self, Piece, SelectableText},
    },
    icon::IconName,
    names::TEXT_CONTEXT,
    theme::{ActiveTheme, TEXT_BASE, TEXT_LG, TEXT_SM, TEXT_XL, font_family, radius},
    util::{h_flex, v_flex},
};

/// Rendered markdown: headings, lists, tables, quotes, links and code blocks with a copy button.
/// Text that's still arriving works too, a block that isn't closed yet draws as far as it goes.
/// Its text can be selected and copied, and keeps its selection while more arrives.
/// Images show their alt text, and HTML shows as it's written.
#[derive(IntoElement)]
pub struct Markdown {
    id: ElementId,
    text: SharedString,
}

impl Markdown {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Marks {
    strong: bool,
    emphasis: bool,
    strikethrough: bool,
    code: bool,
    link: bool,
}

/// A run of text with its marks laid out as ranges that don't overlap, which is what gpui takes.
#[derive(Debug, Default, PartialEq)]
struct Inline {
    text: String,
    marks: Vec<(Range<usize>, Marks)>,
    links: Vec<(Range<usize>, String)>,
}

impl Inline {
    fn push(&mut self, text: &str, marks: Marks) {
        let start = self.text.len();
        self.text.push_str(text);
        if marks != Marks::default() && !text.is_empty() {
            self.marks.push((start..self.text.len(), marks));
        }
    }
}

#[derive(Debug, PartialEq)]
enum Block {
    Text(Inline),
    Heading(HeadingLevel, Inline),
    Code(String),
    Quote(Vec<Block>),
    List {
        /// The first number, or none for bullets.
        start: Option<u64>,
        items: Vec<Vec<Block>>,
    },
    Table {
        head: Vec<Inline>,
        rows: Vec<Vec<Inline>>,
    },
    Rule,
}

fn parse(text: &str) -> Vec<Block> {
    let options =
        Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    blocks(&mut Parser::new_ext(text, options))
}

/// Reads blocks until the one around them ends. Text directly in a list item has no paragraph
/// around it, so loose inline events collect into one.
fn blocks<'a>(events: &mut impl Iterator<Item = Event<'a>>) -> Vec<Block> {
    let mut out = Vec::new();
    let mut loose = Inline::default();
    let flush = |loose: &mut Inline, out: &mut Vec<Block>| {
        if !loose.text.is_empty() {
            out.push(Block::Text(std::mem::take(loose)));
        }
    };
    while let Some(event) = events.next() {
        let block = match event {
            Event::Start(Tag::Paragraph | Tag::HtmlBlock) => Block::Text(inline(events)),
            Event::Start(Tag::Heading { level, .. }) => Block::Heading(level, inline(events)),
            Event::Start(Tag::BlockQuote(_)) => Block::Quote(blocks(events)),
            Event::Start(Tag::CodeBlock(kind)) => {
                let mut code = inline(events).text;
                if matches!(kind, CodeBlockKind::Fenced(_)) || code.ends_with('\n') {
                    code.truncate(code.trim_end_matches('\n').len());
                }
                Block::Code(code)
            }
            Event::Start(Tag::List(start)) => {
                let mut items = Vec::new();
                while let Some(Event::Start(Tag::Item)) = events.next() {
                    items.push(blocks(events));
                }
                Block::List { start, items }
            }
            Event::Start(Tag::Table(_)) => table(events),
            Event::Rule => Block::Rule,
            Event::End(_) => break,
            other => {
                inline_event(other, events, &mut loose, Marks::default());
                continue;
            }
        };
        flush(&mut loose, &mut out);
        out.push(block);
    }
    flush(&mut loose, &mut out);
    out
}

fn table<'a>(events: &mut impl Iterator<Item = Event<'a>>) -> Block {
    let mut head = Vec::new();
    let mut rows = Vec::new();
    let mut row = Vec::new();
    while let Some(event) = events.next() {
        match event {
            Event::Start(Tag::TableCell) => row.push(inline(events)),
            Event::End(TagEnd::TableHead) => head = std::mem::take(&mut row),
            Event::End(TagEnd::TableRow) => rows.push(std::mem::take(&mut row)),
            Event::End(TagEnd::Table) => break,
            _ => {}
        }
    }
    Block::Table { head, rows }
}

fn inline<'a>(events: &mut impl Iterator<Item = Event<'a>>) -> Inline {
    let mut out = Inline::default();
    inline_into(events, &mut out, Marks::default());
    out
}

fn inline_into<'a>(events: &mut impl Iterator<Item = Event<'a>>, out: &mut Inline, marks: Marks) {
    while let Some(event) = events.next() {
        if matches!(event, Event::End(_)) {
            break;
        }
        inline_event(event, events, out, marks);
    }
}

fn inline_event<'a>(
    event: Event<'a>,
    events: &mut impl Iterator<Item = Event<'a>>,
    out: &mut Inline,
    marks: Marks,
) {
    match event {
        Event::Text(text) | Event::Html(text) | Event::InlineHtml(text) => out.push(&text, marks),
        Event::Code(text) => out.push(
            &text,
            Marks {
                code: true,
                ..marks
            },
        ),
        Event::SoftBreak => out.push(" ", marks),
        Event::HardBreak => out.push("\n", marks),
        Event::TaskListMarker(done) => out.push(if done { "[x] " } else { "[ ] " }, marks),
        Event::Start(Tag::Strong) => inline_into(
            events,
            out,
            Marks {
                strong: true,
                ..marks
            },
        ),
        Event::Start(Tag::Emphasis) => inline_into(
            events,
            out,
            Marks {
                emphasis: true,
                ..marks
            },
        ),
        Event::Start(Tag::Strikethrough) => {
            let marks = Marks {
                strikethrough: true,
                ..marks
            };
            inline_into(events, out, marks);
        }
        Event::Start(Tag::Link { dest_url, .. }) => {
            let start = out.text.len();
            // Relative links point at files the app may know, not at something a browser opens.
            let link = dest_url.starts_with("https://") || dest_url.starts_with("http://");
            inline_into(events, out, Marks { link, ..marks });
            if link {
                out.links
                    .push((start..out.text.len(), dest_url.to_string()));
            }
        }
        Event::Start(_) => inline_into(events, out, marks),
        _ => {}
    }
}

/// Draws the blocks in reading order, and keeps every text it draws for selecting and copying.
struct Drawing {
    selected: Option<Range<(usize, usize)>>,
    pieces: Vec<Piece>,
    /// How the next text joins the one before on the clipboard.
    gap: &'static str,
    /// The markers in front of the next text. Empty when it doesn't start a list item.
    lead: String,
    /// Lines up what's inside a list item, other than its first line.
    indent: String,
}

impl Drawing {
    fn new(selected: Option<Range<(usize, usize)>>) -> Self {
        Self {
            selected,
            pieces: Vec::new(),
            gap: BLOCK_GAP,
            lead: String::new(),
            indent: String::new(),
        }
    }

    fn text(
        &mut self,
        id: ElementId,
        text: SharedString,
        links: Vec<(Range<usize>, String)>,
        styled: StyledText,
        cx: &App,
    ) -> AnyElement {
        let ix = self.pieces.len();
        let lead = std::mem::take(&mut self.lead);
        let piece = Piece {
            layout: styled.layout().clone(),
            links,
            gap: std::mem::replace(&mut self.gap, BLOCK_GAP),
            lead: if lead.is_empty() {
                self.indent.clone()
            } else {
                lead
            },
            indent: self.indent.clone(),
            text,
        };
        let selected = self
            .selected
            .as_ref()
            .and_then(|selected| selectable::part(selected, ix, &piece.text));
        self.pieces.push(piece.clone());
        SelectableText::new(id, piece, styled, selected, cx.theme().selection()).into_any_element()
    }

    /// Whether the marker of an item that starts with the next text is selected.
    fn marker_selected(&self) -> bool {
        self.selected
            .as_ref()
            .is_some_and(|selected| selectable::takes_lead(selected, self.pieces.len()))
    }
}

const BLOCK_GAP: &str = "\n\n";

fn draw_inline(drawing: &mut Drawing, id: ElementId, inline: Inline, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let (accent, code_bg) = (theme.colors.focus, theme.colors.content2);
    let code: Vec<_> = inline
        .marks
        .iter()
        .filter(|(_, marks)| marks.code)
        .map(|(range, _)| (range.clone(), SharedString::from(font_family::MONO)))
        .collect();
    let highlights: Vec<_> = inline
        .marks
        .into_iter()
        .map(|(range, marks)| {
            let style = HighlightStyle {
                font_weight: marks.strong.then_some(FontWeight::SEMIBOLD),
                font_style: marks.emphasis.then_some(FontStyle::Italic),
                strikethrough: marks.strikethrough.then(|| StrikethroughStyle {
                    thickness: px(1.),
                    color: None,
                }),
                background_color: marks.code.then_some(code_bg),
                color: marks.link.then_some(accent),
                underline: marks.link.then(|| UnderlineStyle {
                    thickness: px(1.),
                    color: Some(accent.opacity(0.4)),
                    wavy: false,
                }),
                ..Default::default()
            };
            (range, style)
        })
        .collect();
    let text = SharedString::from(inline.text);
    let styled = StyledText::new(text.clone())
        .with_highlights(highlights)
        .with_font_family_overrides(code);
    drawing.text(id, text, inline.links, styled, cx)
}

/// Ids by position. Text that grows only adds blocks at the end, so the ones before keep theirs.
fn nth(id: &ElementId, ix: usize) -> ElementId {
    ElementId::NamedChild(std::sync::Arc::new(id.clone()), ix.to_string().into())
}

fn draw_blocks(drawing: &mut Drawing, id: &ElementId, blocks: Vec<Block>, cx: &App) -> Div {
    v_flex().gap(px(10.)).children(
        blocks
            .into_iter()
            .enumerate()
            .map(|(ix, block)| draw_block(drawing, nth(id, ix), block, cx)),
    )
}

fn draw_block(drawing: &mut Drawing, id: ElementId, block: Block, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let (border, muted) = (theme.colors.border, theme.muted());
    match block {
        Block::Text(text) => div()
            .child(draw_inline(drawing, id, text, cx))
            .into_any_element(),
        Block::Heading(level, text) => div()
            .text_size(match level {
                HeadingLevel::H1 => TEXT_XL,
                HeadingLevel::H2 => TEXT_LG,
                _ => TEXT_BASE,
            })
            .font_weight(FontWeight::SEMIBOLD)
            .child(draw_inline(drawing, id, text, cx))
            .into_any_element(),
        Block::Quote(blocks) => div()
            .pl(px(12.))
            .border_l_2()
            .border_color(border)
            .text_color(muted)
            .child(draw_blocks(drawing, &id, blocks, cx))
            .into_any_element(),
        Block::List { start, items } => v_flex()
            .gap(px(4.))
            .children(items.into_iter().enumerate().map(|(ix, item)| {
                let marker = match start {
                    Some(start) => format!("{}.", start + ix as u64),
                    None => "\u{2022}".into(),
                };
                let copied = match start {
                    Some(_) => format!("{marker} "),
                    None => "- ".into(),
                };
                if drawing.lead.is_empty() {
                    if ix > 0 || !drawing.indent.is_empty() {
                        drawing.gap = "\n";
                    }
                    drawing.lead = drawing.indent.clone();
                }
                drawing.lead.push_str(&copied);
                let outer = drawing.indent.len();
                drawing.indent.push_str(&" ".repeat(copied.len()));
                let marker_selected = drawing.marker_selected();
                let content = draw_blocks(drawing, &nth(&id, ix), item, cx);
                // An item without text must not leave its marker to the next one.
                drawing.lead.clear();
                drawing.indent.truncate(outer);
                h_flex()
                    .items_start()
                    .gap(px(8.))
                    .child(
                        div().flex_none().min_w(px(12.)).text_color(muted).child(
                            h_flex().child(
                                div()
                                    .when(marker_selected, |this| this.bg(theme.selection()))
                                    .child(marker),
                            ),
                        ),
                    )
                    .child(content.gap(px(4.)).flex_1().min_w_0())
            }))
            .into_any_element(),
        Block::Code(code) => draw_code(drawing, id, code, cx),
        Block::Table { head, rows } => draw_table(drawing, id, head, rows, cx),
        Block::Rule => div().h(px(1.)).w_full().bg(border).into_any_element(),
    }
}

fn draw_code(drawing: &mut Drawing, id: ElementId, code: String, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let group: SharedString = id.to_string().into();
    let code = SharedString::from(code);
    let copied = code.clone();
    let text = StyledText::new(code.clone());
    let text = drawing.text(nth(&id, 2), code, Vec::new(), text, cx);
    div()
        .id(id.clone())
        .group(group.clone())
        .relative()
        .rounded(radius::MD)
        .border_1()
        .border_color(theme.colors.border)
        .bg(theme.colors.content1)
        .child(
            div()
                .id(nth(&id, 0))
                .overflow_x_scroll()
                .px(px(12.))
                .py(px(9.))
                .font_family(font_family::MONO)
                .text_size(TEXT_SM)
                .line_height(px(18.))
                .whitespace_nowrap()
                .child(text),
        )
        .child(
            div()
                .absolute()
                .top(px(5.))
                .right(px(5.))
                .invisible()
                .group_hover(group, |style| style.visible())
                // A press on the button isn't one on the text behind it.
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    Button::icon_only(nth(&id, 1), IconName::Copy, "Copy")
                        .size(crate::theme::Size::Sm)
                        .on_click(move |_, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(copied.to_string()));
                        }),
                ),
        )
        .into_any_element()
}

fn draw_table(
    drawing: &mut Drawing,
    id: ElementId,
    head: Vec<Inline>,
    rows: Vec<Vec<Inline>>,
    cx: &App,
) -> AnyElement {
    let theme = cx.theme();
    let border = theme.colors.border;
    let columns = head.len();
    let mut row = |id: ElementId, cells: Vec<Inline>, first: bool| {
        h_flex().items_start().children(
            (0..columns)
                .zip(
                    cells
                        .into_iter()
                        .chain(std::iter::repeat_with(Inline::default)),
                )
                .map(|(ix, cell)| {
                    if ix > 0 {
                        drawing.gap = "\t";
                    } else if !first {
                        drawing.gap = "\n";
                    }
                    div()
                        .flex_1()
                        .min_w_0()
                        .px(px(10.))
                        .py(px(6.))
                        .child(draw_inline(drawing, nth(&id, ix), cell, cx))
                }),
        )
    };
    v_flex()
        .rounded(radius::MD)
        .border_1()
        .border_color(border)
        .child(row(nth(&id, 0), head, true).font_weight(FontWeight::SEMIBOLD))
        .children(rows.into_iter().enumerate().map(|(ix, cells)| {
            row(nth(&id, ix + 1), cells, false)
                .border_t_1()
                .border_color(border)
        }))
        .into_any_element()
}

impl RenderOnce for Markdown {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = window.with_global_id(self.id.clone(), |id, _| id.clone());
        let selected = selectable::selected(&id, &self.text, window, cx);
        let mut drawing = Drawing::new(selected.as_ref().map(|(range, _)| range.clone()));
        let blocks = draw_blocks(&mut drawing, &self.id, parse(&self.text), cx);
        let pieces: Rc<[Piece]> = drawing.pieces.into();
        div()
            .relative()
            .text_size(TEXT_BASE)
            .line_height(px(20.))
            .child(selectable::listener(
                id,
                self.text,
                pieces.clone(),
                window.current_view(),
            ))
            .child(blocks)
            .when_some(selected, |this, (range, focus)| {
                this.key_context(TEXT_CONTEXT)
                    .track_focus(&focus)
                    .on_action(move |_: &Copy, _, cx| selectable::copy(&pieces, &range, cx))
            })
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        Context, Entity, FocusHandle, Modifiers, MouseDownEvent, Pixels, Point, Render,
        TestAppContext, VisualTestContext, point,
    };

    use super::*;
    use crate::{Input, InputState};

    fn plain(text: &str) -> Block {
        Block::Text(Inline {
            text: text.into(),
            ..Default::default()
        })
    }

    #[test]
    fn marks_dont_overlap() {
        let blocks = parse("a **b `c` d** [e](https://x.y) [f](todo.md)");
        let [Block::Text(inline)] = &blocks[..] else {
            panic!("{blocks:?}");
        };
        assert_eq!(inline.text, "a b c d e f");
        assert!(inline.marks.windows(2).all(|w| w[0].0.end <= w[1].0.start));
        assert_eq!(inline.links, [(8..9, "https://x.y".to_string())]);
    }

    #[test]
    fn tight_and_nested_lists() {
        assert_eq!(
            parse("1. one\n   - in\n2. two"),
            [Block::List {
                start: Some(1),
                items: vec![
                    vec![
                        plain("one"),
                        Block::List {
                            start: None,
                            items: vec![vec![plain("in")]]
                        }
                    ],
                    vec![plain("two")],
                ]
            }]
        );
    }

    #[test]
    fn code_that_is_still_arriving() {
        assert_eq!(
            parse("Look:\n\n```rust\nfn main() {"),
            [plain("Look:"), Block::Code("fn main() {".into())]
        );
    }

    #[test]
    fn tables() {
        assert_eq!(
            parse("| a | b |\n|---|---|\n| 1 | 2 |\n\nafter"),
            [
                Block::Table {
                    head: vec![cell("a"), cell("b")],
                    rows: vec![vec![cell("1"), cell("2")]]
                },
                plain("after")
            ]
        );
    }

    fn cell(text: &str) -> Inline {
        Inline {
            text: text.into(),
            ..Default::default()
        }
    }

    // In tests a character is 0.6 of the font size wide, and a line of text 20px high.
    const CHAR: f32 = 13. * 0.6;

    struct Page {
        text: SharedString,
        input: FocusHandle,
        shown: bool,
    }

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            v_flex()
                .size_full()
                .child(div().h(px(20.)).w_full().track_focus(&self.input))
                .children(self.shown.then(|| Markdown::new("text", self.text.clone())))
        }
    }

    fn page<'a>(
        cx: &'a mut TestAppContext,
        text: &'static str,
    ) -> (Entity<Page>, &'a mut VisualTestContext) {
        cx.update(crate::init);
        let (page, cx) = cx.add_window_view(|window, cx| {
            let input = cx.focus_handle();
            window.focus(&input, cx);
            Page {
                text: text.into(),
                input,
                shown: true,
            }
        });
        cx.run_until_parked();
        (page, cx)
    }

    /// Between two characters of the first text in a line, which starts below the input.
    fn at(y: f32, column: f32) -> Point<Pixels> {
        point(px(column * CHAR), px(20. + y))
    }

    fn press(cx: &mut VisualTestContext, at: Point<Pixels>, count: usize, modifiers: Modifiers) {
        cx.simulate_event(MouseDownEvent {
            position: at,
            modifiers,
            button: MouseButton::Left,
            click_count: count,
            first_mouse: false,
        });
    }

    fn release(cx: &mut VisualTestContext, at: Point<Pixels>) {
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    }

    fn drag(cx: &mut VisualTestContext, from: Point<Pixels>, to: Point<Pixels>) {
        press(cx, from, 1, Modifiers::default());
        cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
        release(cx, to);
    }

    fn click(cx: &mut VisualTestContext, at: Point<Pixels>, count: usize) {
        for count in 1..=count {
            press(cx, at, count, Modifiers::default());
            release(cx, at);
        }
    }

    fn copied(cx: &mut VisualTestContext) -> Option<String> {
        cx.write_to_clipboard(ClipboardItem::new_string("nothing".into()));
        cx.simulate_keystrokes(if cfg!(target_os = "macos") {
            "cmd-c"
        } else {
            "ctrl-c"
        });
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .filter(|text| text != "nothing")
    }

    #[gpui::test]
    fn drags_across_paragraphs_and_lists(cx: &mut TestAppContext) {
        let (_, cx) = page(
            cx,
            "one **two** three\n\n- first\n- second\n  1. in\n- last",
        );
        // Paragraph at 0, items at 30, 54, 78 and 102.
        drag(cx, at(10., 4.), at(112., 100.));
        assert_eq!(
            copied(cx).as_deref(),
            Some("two three\n\n- first\n- second\n  1. in\n- last")
        );
        // Backwards, from inside an item.
        drag(cx, at(64., 5.5), at(10., 4.));
        assert_eq!(copied(cx).as_deref(), Some("two three\n\n- first\n- sec"));
    }

    #[gpui::test]
    fn clicks_take_words_and_paragraphs(cx: &mut TestAppContext) {
        let (_, cx) = page(cx, "one two three\n\nfour");
        click(cx, at(10., 5.5), 2);
        assert_eq!(copied(cx).as_deref(), Some("two"));
        click(cx, at(10., 5.5), 3);
        assert_eq!(copied(cx).as_deref(), Some("one two three"));

        // A drag from a double click goes on by the word.
        press(cx, at(10., 5.5), 2, Modifiers::default());
        cx.simulate_mouse_move(at(10., 9.), MouseButton::Left, Modifiers::default());
        release(cx, at(10., 9.));
        assert_eq!(copied(cx).as_deref(), Some("two three"));

        drag(cx, at(10., 0.), at(10., 3.));
        press(cx, at(10., 7.), 1, Modifiers::shift());
        release(cx, at(10., 7.));
        assert_eq!(copied(cx).as_deref(), Some("one two"));
    }

    #[gpui::test]
    fn a_click_lets_go_and_gives_the_focus_back(cx: &mut TestAppContext) {
        let (page, cx) = page(cx, "one two");
        let input = page.read_with(cx, |page, _| page.input.clone());
        let focused = |cx: &mut VisualTestContext| cx.update(|window, _| input.is_focused(window));
        click(cx, at(10., 1.), 1);
        assert!(focused(cx));
        click(cx, at(10., 1.), 2);
        assert!(!focused(cx));
        click(cx, at(10., 1.), 1);
        assert!(focused(cx));
        assert_eq!(copied(cx), None);

        click(cx, at(10., 1.), 2);
        click(cx, at(200., 1.), 1);
        assert!(focused(cx));
        assert_eq!(copied(cx), None);
    }

    #[gpui::test]
    fn links_open_with_a_click_but_not_a_drag(cx: &mut TestAppContext) {
        let (_, cx) = page(cx, "see [the notes](https://x.y) now");
        drag(cx, at(10., 5.), at(10., 9.));
        assert_eq!(cx.opened_url(), None);
        assert_eq!(copied(cx).as_deref(), Some("he n"));
        click(cx, at(10., 1.), 1);
        assert_eq!(cx.opened_url(), None);
        click(cx, at(10., 5.), 1);
        assert_eq!(cx.opened_url().as_deref(), Some("https://x.y"));
    }

    #[gpui::test]
    fn text_that_arrives_keeps_the_selection(cx: &mut TestAppContext) {
        let (page, cx) = page(cx, "one two\n\nthr");
        let show = |cx: &mut VisualTestContext, text: &'static str, shown: bool| {
            page.update(cx, |page, cx| {
                page.text = text.into();
                page.shown = shown;
                cx.notify();
            });
            cx.run_until_parked();
        };
        drag(cx, at(10., 4.), at(40., 2.));
        show(cx, "one two\n\nthree\n\n- four", true);
        assert_eq!(copied(cx).as_deref(), Some("two\n\nth"));
        // A list doesn't draw what's scrolled out of view.
        show(cx, "one two\n\nthree\n\n- four", false);
        show(cx, "one two\n\nthree\n\n- four and five", true);
        assert_eq!(copied(cx).as_deref(), Some("two\n\nth"));
        show(cx, "something else", true);
        assert_eq!(copied(cx), None);
    }

    #[gpui::test]
    fn copies_tables_and_code(cx: &mut TestAppContext) {
        let (_, cx) = page(
            cx,
            "| a | b |\n|---|---|\n| | 2 |\n\n```\nlet a;\n\nlet b;\n```",
        );
        drag(cx, at(0., 0.), at(400., 900.));
        assert_eq!(copied(cx).as_deref(), Some("a\tb\n\t2\n\nlet a;\n\nlet b;"));
    }

    struct Chat {
        input: Entity<InputState>,
        input_first: bool,
        /// Around everything, like a pane that takes the focus.
        pane: Option<FocusHandle>,
        other: FocusHandle,
    }

    impl Render for Chat {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let input = || div().h(px(40.)).child(Input::new(&self.input));
            v_flex()
                .size_full()
                .when_some(self.pane.clone(), |this, pane| this.track_focus(&pane))
                .when(self.input_first, |this| this.child(input()))
                .child(div().h(px(40.)).child(Markdown::new("first", "one two")))
                .child(div().h(px(40.)).child(Markdown::new("second", "three")))
                .child(div().h(px(40.)).w_full().track_focus(&self.other))
                .when(!self.input_first, |this| this.child(input()))
        }
    }

    /// Runs with the field on both sides of the text, since the one drawn first hears a press first.
    fn chats(
        cx: &mut TestAppContext,
        pane: bool,
        test: impl Fn(&Entity<Chat>, f32, &mut VisualTestContext),
    ) {
        cx.update(crate::init);
        for input_first in [false, true] {
            let (chat, cx) = cx.add_window_view(|window, cx| {
                let input = cx.new(|cx| InputState::new(window, cx));
                input.update(cx, |input, cx| input.focus(window, cx));
                Chat {
                    input,
                    input_first,
                    pane: pane.then(|| cx.focus_handle()),
                    other: cx.focus_handle(),
                }
            });
            cx.run_until_parked();
            test(&chat, if input_first { 40. } else { 0. }, cx);
        }
    }

    fn input_focused(chat: &Entity<Chat>, cx: &mut VisualTestContext) -> bool {
        let input = chat.read_with(cx, |chat, _| chat.input.clone());
        cx.update(|window, cx| input.read(cx).is_focused(window))
    }

    #[gpui::test]
    fn an_input_gets_the_focus_back(cx: &mut TestAppContext) {
        chats(cx, false, |chat, top, cx| {
            let on = |y: f32, column: f32| point(px(column * CHAR), px(top + y));
            drag(cx, on(10., 0.), on(10., 3.));
            assert!(!input_focused(chat, cx));
            assert_eq!(copied(cx).as_deref(), Some("one"));

            // From one text to the next, then away from both.
            drag(cx, on(50., 0.), on(50., 3.));
            assert_eq!(copied(cx).as_deref(), Some("thr"));
            click(cx, point(px(300.), px(400.)), 1);
            assert!(input_focused(chat, cx));
            assert_eq!(copied(cx), None);

            cx.simulate_input("hi");
            let typed = chat.read_with(cx, |chat, cx| chat.input.read(cx).value().to_string());
            assert_eq!(typed, "hi");

            click(cx, on(10., 1.), 2);
            assert_eq!(copied(cx).as_deref(), Some("one"));
            click(cx, on(10., 1.), 1);
            assert!(input_focused(chat, cx));
        });
    }

    #[gpui::test]
    fn a_click_on_text_leaves_the_focus_in_an_input(cx: &mut TestAppContext) {
        for pane in [false, true] {
            chats(cx, pane, |chat, top, cx| {
                click(cx, point(px(CHAR), px(top + 10.)), 1);
                assert!(input_focused(chat, cx));
                // Also when it takes a selection somewhere else away.
                click(cx, point(px(CHAR), px(top + 10.)), 2);
                assert!(!input_focused(chat, cx));
                click(cx, point(px(CHAR), px(top + 50.)), 1);
                assert!(input_focused(chat, cx));
            });
        }
    }

    #[gpui::test]
    fn what_is_clicked_next_can_take_the_focus(cx: &mut TestAppContext) {
        chats(cx, false, |chat, top, cx| {
            let other = chat.read_with(cx, |chat, _| chat.other.clone());
            drag(
                cx,
                point(px(0.), px(top + 10.)),
                point(px(3. * CHAR), px(top + 10.)),
            );
            click(cx, point(px(5.), px(top + 100.)), 1);
            assert!(cx.update(|window, _| other.is_focused(window)));

            // Empty space still takes it from a field when nothing was selected.
            chat.update_in(cx, |chat, window, cx| {
                chat.input.update(cx, |input, cx| input.focus(window, cx));
            });
            click(cx, point(px(300.), px(400.)), 1);
            assert!(cx.update(|window, cx| window.focused(cx).is_none()));
        });
    }
}
