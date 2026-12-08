//! intrinsic_inline (split from `layout.rs`; see the parent module docs).

use crate::config::PlainUIConfig;
use crate::responsive::{ContainerCondition, ContainerMeasure, ResponsiveCondition};
use crate::style::{Style, StyleDirection, StyleLength};
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AlignContent, AlignItems, AlignSelf, App, Bounds, DefiniteLength, Display, Div, Element,
    ElementId, FlexDirection, FlexWrap, GlobalElementId, InspectorElementId, InteractiveElement,
    IntoElement, JustifyContent, LayoutId, ParentElement, Pixels, Refineable, Size,
    Style as GpuiStyle, StyleRefinement, Styled, Window, div, px,
};
use std::cell::RefCell;
use std::rc::Rc;

use super::container::*;
use super::flex::*;
use super::grid::*;
use super::positioned::*;
use super::primitives::*;
use super::stack_box::*;
use super::*;

/// Intrinsic-sizing wrapper: measures its child under
/// min-content / max-content / fit-content available space (via
/// GPUI's root measurement, so text shaping is reused exactly
/// once) and sizes itself to the result. Percent-sized children
/// inside an intrinsic wrapper resolve against the measured
/// available space (indefinite for min/max-content).
pub struct Intrinsic {
    pub(super) child: Option<gpui::AnyElement>,
    pub(super) width_mode: Option<StyleLength>,
    pub(super) height_mode: Option<StyleLength>,
    pub(super) style: Style,
    pub(super) theme: Option<Theme>,
}

impl Intrinsic {
    /// Wrap `child` with max-content intrinsic sizing on both axes.
    #[must_use]
    pub fn new(child: impl IntoElement) -> Intrinsic {
        Intrinsic {
            child: Some(child.into_any_element()),
            width_mode: Some(StyleLength::MaxContent),
            height_mode: Some(StyleLength::MaxContent),
            style: Style::new(),
            theme: None,
        }
    }

    pub(crate) fn wrap(
        child: gpui::AnyElement,
        width_mode: Option<StyleLength>,
        height_mode: Option<StyleLength>,
        theme: Option<Theme>,
    ) -> Intrinsic {
        Intrinsic {
            child: Some(child),
            width_mode,
            height_mode,
            style: Style::new(),
            theme,
        }
    }

    /// Width intrinsic mode.
    #[must_use]
    pub fn width(mut self, mode: StyleLength) -> Intrinsic {
        self.width_mode = Some(mode);
        self
    }

    /// Height intrinsic mode.
    #[must_use]
    pub fn height(mut self, mode: StyleLength) -> Intrinsic {
        self.height_mode = Some(mode);
        self
    }

    /// Minimum-content width.
    #[must_use]
    pub fn w_min_content(mut self) -> Intrinsic {
        self.width_mode = Some(StyleLength::MinContent);
        self
    }

    /// Maximum-content width.
    #[must_use]
    pub fn w_max_content(mut self) -> Intrinsic {
        self.width_mode = Some(StyleLength::MaxContent);
        self
    }

    /// Minimum-content height.
    #[must_use]
    pub fn h_min_content(mut self) -> Intrinsic {
        self.height_mode = Some(StyleLength::MinContent);
        self
    }

    /// Maximum-content height.
    #[must_use]
    pub fn h_max_content(mut self) -> Intrinsic {
        self.height_mode = Some(StyleLength::MaxContent);
        self
    }

    /// Unified style for the wrapper box.
    #[must_use]
    pub fn style(mut self, style: Style) -> Intrinsic {
        self.style = self.style.merge(style);
        self
    }

    /// Explicit theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Intrinsic {
        self.theme = Some(theme);
        self
    }
}

pub(super) fn intrinsic_available(
    mode: Option<StyleLength>,
    rem_size: Pixels,
) -> gpui::AvailableSpace {
    match mode {
        Some(StyleLength::MinContent) => gpui::AvailableSpace::MinContent,
        Some(StyleLength::FitContent(limit)) => match limit {
            DefiniteLength::Absolute(abs) => {
                gpui::AvailableSpace::Definite(abs.to_pixels(rem_size).into())
            }
            _ => gpui::AvailableSpace::MaxContent,
        },
        _ => gpui::AvailableSpace::MaxContent,
    }
}

impl Element for Intrinsic {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let theme = resolve_theme(self.theme.clone());
        let mut refinement = self.style.to_refinement(&theme);
        refinement.display = Some(Display::Flex);
        if let Some(child) = &mut self.child {
            let rem_size = window.rem_size();
            let available = Size {
                width: intrinsic_available(self.width_mode, rem_size),
                height: intrinsic_available(self.height_mode, rem_size),
            };
            let measured = child.layout_as_root(available, window, cx);
            refinement.size.width =
                Some(DefiniteLength::Absolute(gpui::AbsoluteLength::Pixels(measured.width)).into());
            refinement.size.height = Some(
                DefiniteLength::Absolute(gpui::AbsoluteLength::Pixels(measured.height)).into(),
            );
        }
        let mut style = GpuiStyle::default();
        style.refine(&refinement);
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(child) = &mut self.child {
            let shift = bounds.origin - window.element_offset();
            if shift.x == px(0.0) && shift.y == px(0.0) {
                child.prepaint(window, cx);
            } else {
                window.with_element_offset(shift, |window| {
                    child.prepaint(window, cx);
                });
            }
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(child) = &mut self.child {
            child.paint(window, cx);
        }
    }
}

impl IntoElement for Intrinsic {
    type Element = Intrinsic;

    fn into_element(self) -> Intrinsic {
        self
    }
}

/// One inline item (text token source or opaque element).
pub(super) enum InlineItem {
    Text(String, Style),
    Element(gpui::AnyElement),
}

/// One measured inline piece.
#[derive(Clone)]
pub enum InlinePieceKind {
    /// Shaped text piece.
    Text(gpui::ShapedLine),
    /// Opaque element piece (index into the element items).
    Element(usize),
}

/// Measured inline piece metrics.
#[derive(Clone)]
pub struct InlinePiece {
    pub(super) kind: InlinePieceKind,
    pub(super) width: Pixels,
    pub(super) ascent: Pixels,
    pub(super) descent: Pixels,
}

/// Computed inline layout retained between measure and paint.
#[derive(Clone, Default)]
pub struct ComputedInline {
    pub(super) pieces: Vec<InlinePiece>,
    pub(super) placements: Vec<(usize, gpui::Point<Pixels>)>,
    pub(super) width: Pixels,
    pub(super) height: Pixels,
}

/// True inline content layout: mixed styled text runs and inline
/// elements (icons, badges, links) flow on shared lines with
/// baseline alignment and wrapping — not a flex row.
///
/// Text is tokenized into words/spaces (kerning within words is
/// preserved by GPUI shaping; spaces between tokens are measured
/// as their own pieces), each piece is shaped/measured once per
/// line computation (repeated tokens hit a bounded
/// 256-entry shaped-line cache keyed by token + run style, so
/// common separators/words are not re-shaped every frame), and
/// lines break greedily at the available
/// width (min-content = one word per line). Element pieces are
/// measured as roots once per available-space signature and
/// prepainted at their inline position, so their hit-testing,
/// semantics, and interactivity work normally.
pub struct Inline {
    pub(super) items: Rc<std::cell::RefCell<Vec<InlineItem>>>,
    pub(super) computed: Rc<std::cell::RefCell<Option<ComputedInline>>>,
    pub(super) element_sizes:
        Rc<std::cell::RefCell<std::collections::HashMap<(usize, u64), Size<Pixels>>>>,
    pub(super) shaped_cache:
        Rc<std::cell::RefCell<std::collections::HashMap<u64, (String, gpui::ShapedLine)>>>,
    pub(super) theme: Option<Theme>,
    pub(super) padding_top: f32,
    pub(super) padding_right: f32,
    pub(super) padding_bottom: f32,
    pub(super) padding_left: f32,
}

impl Inline {
    /// New empty inline container.
    #[must_use]
    pub fn new() -> Inline {
        Inline {
            items: Rc::new(std::cell::RefCell::new(Vec::new())),
            computed: Rc::new(std::cell::RefCell::new(None)),
            element_sizes: Rc::new(std::cell::RefCell::new(std::collections::HashMap::new())),
            shaped_cache: Rc::new(std::cell::RefCell::new(std::collections::HashMap::new())),
            theme: None,
            padding_top: 0.0,
            padding_right: 0.0,
            padding_bottom: 0.0,
            padding_left: 0.0,
        }
    }

    /// Plain text with the ambient text style.
    #[must_use]
    pub fn text(self, text: impl Into<String>) -> Inline {
        self.items
            .borrow_mut()
            .push(InlineItem::Text(text.into(), Style::new()));
        self
    }

    /// Styled text run (font, size, colour, spacing from `style`).
    #[must_use]
    pub fn styled_text(self, text: impl Into<String>, style: Style) -> Inline {
        self.items
            .borrow_mut()
            .push(InlineItem::Text(text.into(), style));
        self
    }

    /// Inline element (icon, badge, link, custom element).
    #[must_use]
    pub fn element(self, element: impl IntoElement) -> Inline {
        self.items
            .borrow_mut()
            .push(InlineItem::Element(element.into_any_element()));
        self
    }

    /// Explicit theme for resolving run colours.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Inline {
        self.theme = Some(theme);
        self
    }

    /// Uniform padding (logical px) around the inline content.
    #[must_use]
    pub fn padding(mut self, value: f32) -> Inline {
        self.padding_top = value.max(0.0);
        self.padding_right = value.max(0.0);
        self.padding_bottom = value.max(0.0);
        self.padding_left = value.max(0.0);
        self
    }
}

impl Default for Inline {
    fn default() -> Inline {
        Inline::new()
    }
}

pub(super) fn inline_tokenize(state: &mut Vec<(bool, String)>, text: &str) {
    let mut current = String::new();
    let mut current_is_space: Option<bool> = None;
    for ch in text.chars() {
        if ch == '\n' {
            if !current.is_empty() {
                state.push((
                    current_is_space.unwrap_or(false),
                    std::mem::take(&mut current),
                ));
            }
            current_is_space = None;
            state.push((false, "\n".to_string()));
            continue;
        }
        let is_space = ch == ' ' || ch == '\t';
        match current_is_space {
            None => {
                current_is_space = Some(is_space);
                current.push(ch);
            }
            Some(was_space) if was_space == is_space => current.push(ch),
            Some(was_space) => {
                state.push((was_space, std::mem::take(&mut current)));
                current_is_space = Some(is_space);
                current.push(ch);
            }
        }
    }
    if !current.is_empty() {
        state.push((current_is_space.unwrap_or(false), current));
    }
}

/// Cache key for one shaped inline token: token text plus
/// the full run style (font family/weight/style, size bits,
/// colour, letter/word spacing).
pub(super) fn inline_shape_key(
    token: &str,
    font: &gpui::Font,
    font_size: Pixels,
    color: gpui::Hsla,
    letter_spacing: Pixels,
    word_spacing: Pixels,
) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    token.hash(&mut hasher);
    font.family.hash(&mut hasher);
    // Font fallbacks + OpenType features participate in
    // shaping (script fallback, ligatures/features), so they
    // must participate in the key: the same family with a
    // different fallback chain shapes differently.
    format!("{:?}", font.features).hash(&mut hasher);
    format!("{:?}", font.fallbacks).hash(&mut hasher);
    format!(
        "{:?}|{:?}|{:.4}|{:?}|{}|{}|{}",
        font.weight,
        font.style,
        f32::from(font_size),
        color,
        f32::from(letter_spacing).to_bits(),
        f32::from(word_spacing).to_bits(),
        token.len()
    )
    .hash(&mut hasher);
    hasher.finish()
}

pub(super) fn inline_avail_key(available: Size<gpui::AvailableSpace>) -> u64 {
    fn axis_key(space: gpui::AvailableSpace) -> u64 {
        match space {
            gpui::AvailableSpace::Definite(px) => (f32::from(px).to_bits() as u64) << 2,
            gpui::AvailableSpace::MinContent => 1,
            gpui::AvailableSpace::MaxContent => 2,
        }
    }
    (axis_key(available.width) << 32) | axis_key(available.height)
}

impl Element for Inline {
    type RequestLayoutState = ();
    type PrepaintState = Rc<std::cell::RefCell<Option<ComputedInline>>>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        _cx: &mut App,
    ) -> (LayoutId, ()) {
        let items = Rc::clone(&self.items);
        let computed = Rc::clone(&self.computed);
        let element_sizes = Rc::clone(&self.element_sizes);
        let shaped_cache = Rc::clone(&self.shaped_cache);
        let theme = resolve_theme(self.theme.clone());
        let (pad_top, pad_right, pad_bottom, pad_left) = (
            self.padding_top,
            self.padding_right,
            self.padding_bottom,
            self.padding_left,
        );
        let layout_id = window.request_measured_layout(
            GpuiStyle::default(),
            move |known_dimensions, available, window, cx| {
                let to_axis = |space: gpui::AvailableSpace| match space {
                    gpui::AvailableSpace::Definite(px) => f32::from(px),
                    gpui::AvailableSpace::MinContent => f32::INFINITY,
                    gpui::AvailableSpace::MaxContent => f32::INFINITY,
                };
                let avail_width = known_dimensions
                    .width
                    .map(f32::from)
                    .unwrap_or_else(|| to_axis(available.width));
                let min_content_width = matches!(available.width, gpui::AvailableSpace::MinContent);
                let mut items = items.borrow_mut();
                let mut pieces: Vec<InlinePiece> = Vec::new();
                let avail_key = inline_avail_key(available);
                let mut elem_counter = 0usize;
                for item in items.iter_mut() {
                    match item {
                        InlineItem::Text(text, style) => {
                            let font_size = style.font_size.unwrap_or_else(|| {
                                window.text_style().font_size.to_pixels(window.rem_size())
                            });
                            let mut base_font = window.text_style().font();
                            if let Some(family) = style.font_family {
                                base_font.family = family.into();
                            }
                            if let Some(weight) = style.font_weight {
                                base_font.weight = weight.to_gpui();
                            }
                            if style.font_style == Some(crate::style::StyleFontStyle::Italic) {
                                base_font.style = gpui::FontStyle::Italic;
                            }
                            let color = style
                                .foreground
                                .map(|c| c.resolve(&theme))
                                .unwrap_or_else(|| window.text_style().color);
                            let mut tokens: Vec<(bool, String)> = Vec::new();
                            inline_tokenize(&mut tokens, text);
                            for (_is_space, token) in tokens {
                                if token == "\n" {
                                    pieces.push(InlinePiece {
                                        kind: InlinePieceKind::Text(gpui::ShapedLine::default()),
                                        width: px(0.0),
                                        ascent: px(0.0),
                                        descent: px(0.0),
                                    });
                                    continue;
                                }
                                // Bounded shaped-line cache: token
                                // shaping is the hot path (every
                                // word/space piece), and separators
                                // repeat constantly. Key covers the
                                // token text + full run style; the
                                // stored token string guards hash
                                // collisions. Cleared wholesale at
                                // the cap (bounded memory).
                                let cache_key = inline_shape_key(
                                    &token,
                                    &base_font,
                                    font_size,
                                    color,
                                    style.letter_spacing.unwrap_or_default(),
                                    style.word_spacing.unwrap_or_default(),
                                );
                                let shaped = {
                                    let mut cache = shaped_cache.borrow_mut();
                                    match cache.get(&cache_key) {
                                        Some((cached_token, cached_line))
                                            if *cached_token == token =>
                                        {
                                            cached_line.clone()
                                        }
                                        _ => {
                                            let run = gpui::TextRun {
                                                len: token.len(),
                                                font: base_font.clone(),
                                                color,
                                                background_color: None,
                                                underline: None,
                                                strikethrough: None,
                                                letter_spacing: style
                                                    .letter_spacing
                                                    .unwrap_or_default(),
                                                word_spacing: style
                                                    .word_spacing
                                                    .unwrap_or_default(),
                                                overline: None,
                                                text_shadow: None,
                                            };
                                            let shaped_line = window.text_system().shape_line(
                                                token.clone().into(),
                                                font_size,
                                                &[run],
                                                None,
                                            );
                                            if cache.len() >= 256 {
                                                cache.clear();
                                            }
                                            cache.insert(
                                                cache_key,
                                                (token.clone(), shaped_line.clone()),
                                            );
                                            shaped_line
                                        }
                                    }
                                };
                                let (w, asc, desc) = (shaped.width, shaped.ascent, shaped.descent);
                                pieces.push(InlinePiece {
                                    kind: InlinePieceKind::Text(shaped),
                                    width: w,
                                    ascent: asc,
                                    descent: desc,
                                });
                            }
                        }
                        InlineItem::Element(element) => {
                            let idx = elem_counter;
                            elem_counter += 1;
                            let key = (idx, avail_key);
                            let size = {
                                let mut sizes = element_sizes.borrow_mut();
                                match sizes.get(&key) {
                                    Some(size) => *size,
                                    None => {
                                        let measured = element.layout_as_root(
                                            Size {
                                                width: gpui::AvailableSpace::MaxContent,
                                                height: gpui::AvailableSpace::MaxContent,
                                            },
                                            window,
                                            cx,
                                        );
                                        if sizes.len() < 64 {
                                            sizes.insert(key, measured);
                                        }
                                        measured
                                    }
                                }
                            };
                            pieces.push(InlinePiece {
                                kind: InlinePieceKind::Element(idx),
                                width: size.width,
                                ascent: size.height,
                                descent: px(0.0),
                            });
                        }
                    }
                }
                drop(items);
                let computed_inline =
                    layout_inline_pieces(pieces, avail_width, min_content_width, pad_left, pad_top);
                let size = Size {
                    width: px(f32::from(computed_inline.width) + pad_left + pad_right),
                    height: px(f32::from(computed_inline.height) + pad_top + pad_bottom),
                };
                *computed.borrow_mut() = Some(computed_inline);
                size
            },
        );
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Rc<std::cell::RefCell<Option<ComputedInline>>> {
        let computed = Rc::clone(&self.computed);
        if let Some(computed) = computed.borrow().as_ref() {
            let content_origin = gpui::point(
                bounds.origin.x + px(self.padding_left),
                bounds.origin.y + px(self.padding_top),
            );
            let mut items = self.items.borrow_mut();
            for (piece_ix, rel) in &computed.placements {
                let piece = &computed.pieces[*piece_ix];
                if let InlinePieceKind::Element(elem_ix) = piece.kind {
                    let mut elem_counter = 0usize;
                    for item in items.iter_mut() {
                        if let InlineItem::Element(element) = item {
                            if elem_counter == elem_ix {
                                let desired = content_origin + *rel;
                                let shift = desired - window.element_offset();
                                if shift.x == px(0.0) && shift.y == px(0.0) {
                                    element.prepaint(window, cx);
                                } else {
                                    window.with_element_offset(shift, |window| {
                                        element.prepaint(window, cx);
                                    });
                                }
                                break;
                            }
                            elem_counter += 1;
                        }
                    }
                }
            }
        }
        computed
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        prepaint: &mut Rc<std::cell::RefCell<Option<ComputedInline>>>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(computed) = prepaint.borrow().clone() else {
            return;
        };
        let content_origin = gpui::point(
            bounds.origin.x + px(self.padding_left),
            bounds.origin.y + px(self.padding_top),
        );
        let mut items = self.items.borrow_mut();
        for (piece_ix, rel) in &computed.placements {
            let piece = &computed.pieces[*piece_ix];
            match &piece.kind {
                InlinePieceKind::Text(shaped) => {
                    let _ = shaped.paint(
                        content_origin + *rel,
                        piece.ascent + piece.descent,
                        window,
                        cx,
                    );
                }
                InlinePieceKind::Element(elem_ix) => {
                    let mut elem_counter = 0usize;
                    for item in items.iter_mut() {
                        if let InlineItem::Element(element) = item {
                            if elem_counter == *elem_ix {
                                element.paint(window, cx);
                                break;
                            }
                            elem_counter += 1;
                        }
                    }
                }
            }
        }
    }
}

impl IntoElement for Inline {
    type Element = Inline;

    fn into_element(self) -> Inline {
        self
    }
}

pub(super) fn layout_inline_pieces(
    pieces: Vec<InlinePiece>,
    avail_width: f32,
    min_content: bool,
    pad_left: f32,
    pad_top: f32,
) -> ComputedInline {
    let _ = (pad_left, pad_top);
    let mut placements: Vec<(usize, gpui::Point<Pixels>)> = Vec::new();
    let mut lines: Vec<Vec<usize>> = Vec::new();
    let mut current_line: Vec<usize> = Vec::new();
    let mut current_width = 0f32;
    let is_break = |piece: &InlinePiece| {
        piece.width == px(0.0) && piece.ascent == px(0.0) && piece.descent == px(0.0)
    };
    let flush = |line: &mut Vec<usize>, lines: &mut Vec<Vec<usize>>| {
        if !line.is_empty() {
            lines.push(std::mem::take(line));
        }
    };
    for (ix, piece) in pieces.iter().enumerate() {
        if is_break(piece) {
            flush(&mut current_line, &mut lines);
            current_width = 0.0;
            continue;
        }
        let w = f32::from(piece.width);
        let overflow = current_width > 0.0 && current_width + w > avail_width;
        if overflow || (min_content && !current_line.is_empty()) {
            flush(&mut current_line, &mut lines);
            current_width = 0.0;
        }
        current_line.push(ix);
        current_width += w;
    }
    flush(&mut current_line, &mut lines);

    let mut total_height = 0f32;
    let mut max_width = 0f32;
    for line in &lines {
        // Trim trailing zero-width/space pieces at line starts are
        // kept simple: leading spaces are placed (documented).
        let line_ascent = line
            .iter()
            .map(|ix| f32::from(pieces[*ix].ascent))
            .fold(0f32, f32::max);
        let line_descent = line
            .iter()
            .map(|ix| f32::from(pieces[*ix].descent))
            .fold(0f32, f32::max);
        let line_top = total_height;
        let mut x = 0f32;
        for ix in line {
            let piece = &pieces[*ix];
            let y = line_top + (line_ascent - f32::from(piece.ascent));
            placements.push((*ix, gpui::point(px(x), px(y))));
            x += f32::from(piece.width);
        }
        max_width = max_width.max(x);
        total_height += line_ascent + line_descent;
    }
    ComputedInline {
        pieces,
        placements,
        width: px(max_width),
        height: px(total_height),
    }
}
