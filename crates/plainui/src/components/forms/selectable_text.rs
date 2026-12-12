//! Selectable (read-only) text entity.
//!
//! The read-only counterpart of [`crate::components::text_input`]:
//! mouse drag selection, double-click word selection, keyboard
//! selection/copy (via the shared text-input actions and the
//! `"PlainUiSelectableText"` key context — call
//! [`crate::components::text_input::bind_keys`] once at app startup),
//! and clipboard copy. There is no caret and no editing.
//!
//! Configuration: [`SelectableTextConfig`] (applied with the
//! by-value `.config(..)` builder, the `TextInputState`
//! convention) covers the typography/style/accessibility subset
//! this entity actually renders — font size/weight, line height,
//! `StyleProps`, custom variant, and accessibility defaults.
//! Motion/effect are intentionally absent: this entity's render
//! does not wrap motion/effect (there is no identity/motion/
//! effect state to key them on — render is `StyleProps::apply_all`
//! plus the dynamic accessibility wrapper), so config fields for
//! them would be dishonest. Constructors auto-apply the active
//! global/scoped `[components.selectable_text]` config.

use super::text_input::{
    Backspace, Copy, Cut, Delete, End, Enter, Home, Left, LineDown, LineUp, PaintLine, Paste, Redo,
    Right, SelectAll, SelectLeft, SelectRight, SelectWordLeft, SelectWordRight, Undo, WordLeft,
    WordRight, next_word_boundary, prev_word_boundary, wrap_lines,
};
use crate::semantic::SemanticColor;
use crate::style::{Style as PlainStyle, StyleProps};
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, TextSize, Weight};
use gpui::{
    App, Bounds, ClipboardItem, Context, ElementId, FocusHandle, GlobalElementId,
    InspectorElementId, InteractiveElement, IntoElement, LayoutId, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Point, Render, Style, Styled, TextRun,
    Window, div, point, px, relative, size,
};
use std::ops::Range;

/// Reusable selectable-text configuration (static data only).
/// Apply with `.config(..)`: only set fields are applied, later
/// builders override the config. This is the subset of the
/// `TextInputConfig`/`SwitchConfig` shape that this entity
/// honestly renders: typography (`font_size`/`font_weight`/
/// `line_height`, mirroring the entity's builders), `styles`,
/// `custom_variant`, and `accessibility`. No motion/effect
/// fields: the entity render wraps neither (see module docs).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SelectableTextConfig {
    /// Font size token.
    pub font_size: Option<TextSize>,
    /// Font weight.
    pub font_weight: Option<Weight>,
    /// Line-height step.
    pub line_height: Option<LineHeight>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<PlainStyle>,
}

impl SelectableTextConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> SelectableTextConfig {
        SelectableTextConfig {
            font_size: None,
            font_weight: None,
            line_height: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
        }
    }

    /// Set font size.
    #[must_use]
    pub const fn font_size(mut self, value: TextSize) -> SelectableTextConfig {
        self.font_size = Some(value);
        self
    }

    /// Set font weight.
    #[must_use]
    pub const fn font_weight(mut self, value: Weight) -> SelectableTextConfig {
        self.font_weight = Some(value);
        self
    }

    /// Set line height.
    #[must_use]
    pub const fn line_height(mut self, value: LineHeight) -> SelectableTextConfig {
        self.line_height = Some(value);
        self
    }

    /// Custom visual variant style.
    #[must_use]
    pub const fn custom_variant(mut self, style: PlainStyle) -> SelectableTextConfig {
        self.custom_variant = Some(style);
        self
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for SelectableTextConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for SelectableTextConfig {
    fn merged(self, other: SelectableTextConfig) -> SelectableTextConfig {
        SelectableTextConfig {
            font_size: other.font_size.or(self.font_size),
            font_weight: other.font_weight.or(self.font_weight),
            line_height: other.line_height.or(self.line_height),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            custom_variant: other.custom_variant.or(self.custom_variant),
        }
    }
}

/// Read-only selectable text entity.
pub struct SelectableTextState {
    engine: crate::text_engine::TextEditingEngine,
    theme: Option<Theme>,
    font_size: TextSize,
    font_weight: Weight,
    line_height: LineHeight,
    focus_handle: FocusHandle,
    is_selecting: bool,
    last_lines: Vec<PaintLine>,
    display_map_cache: Option<crate::text_mapping::TextIndexMap>,
    paint_transform: Option<crate::rendering::Transform2D>,
    // Boxed: StyleProps is ~6 KiB (see TextInputState).
    styles: Box<StyleProps>,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl SelectableTextState {
    /// New selectable text.
    ///
    /// Auto-applies the active global/scoped
    /// `[components.selectable_text]` config
    /// (`current().selectable_text`); precedence: built-in
    /// defaults → global/scoped config → explicit `.config(..)`
    /// → builders. This is clean here (unlike a render-only
    /// entity) because construction already happens inside
    /// `cx.new(|cx| SelectableTextState::new(cx, ..))`, the same
    /// read point `MaskedInputState::new`/`PasswordInputState::new`
    /// use for their global configs.
    #[must_use]
    pub fn new(cx: &mut Context<Self>, text: impl Into<String>) -> SelectableTextState {
        SelectableTextState {
            styles: Box::new(StyleProps::default()),
            engine: crate::text_engine::TextEditingEngine::with_content(text),
            theme: None,
            font_size: TextSize::Base,
            font_weight: Weight::Normal,
            line_height: LineHeight::Normal,
            focus_handle: cx.focus_handle(),
            is_selecting: false,
            last_lines: Vec::new(),
            display_map_cache: None,
            paint_transform: None,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::StaticText,
            ),
        }
        .config((*crate::config::current().selectable_text).clone())
    }

    /// Replace the theme after creation (notifies observers).
    pub fn set_theme(&mut self, theme: Theme, cx: &mut Context<Self>) {
        self.theme = Some(theme);
        cx.notify();
    }

    /// Reusable style overrides (merged over the component defaults).
    #[must_use]
    pub fn style(mut self, style: PlainStyle) -> SelectableTextState {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Enable/disable selection gestures (`user-select`).
    #[must_use]
    pub fn user_select(mut self, enabled: bool) -> SelectableTextState {
        self.styles.style = self.styles.style.user_select(enabled);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: PlainStyle) -> SelectableTextState {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: PlainStyle) -> SelectableTextState {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: PlainStyle) -> SelectableTextState {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(PlainStyle) -> PlainStyle) -> SelectableTextState {
        self.styles.hover = build(PlainStyle::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(PlainStyle) -> PlainStyle) -> SelectableTextState {
        self.styles.focus = build(PlainStyle::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(PlainStyle) -> PlainStyle) -> SelectableTextState {
        self.styles.active = build(PlainStyle::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(
        mut self,
        build: impl FnOnce(PlainStyle) -> PlainStyle,
    ) -> SelectableTextState {
        self.styles.disabled = build(PlainStyle::new());
        self
    }

    /// Apply a reusable [`SelectableTextConfig`]: only set fields
    /// are applied; later builders override the config. The
    /// by-value consuming-builder shape matches `TextInputState`
    /// (the entity sibling convention; `MaskedInputState`/
    /// `PasswordInputState` use the same shape). Constructors
    /// auto-apply the active global/scoped config (precedence:
    /// built-in defaults → global/scoped config → explicit
    /// `.config(..)` → builders).
    ///
    /// Note there is deliberately no `apply_config(&mut self)`
    /// sibling: no forms entity exposes one, and post-construction
    /// reconfiguration goes through `cx.update` + setters
    /// (`set_theme`, `set_text`) or by rebuilding the entity.
    #[must_use]
    #[allow(clippy::needless_pass_by_value)] // consuming entity-builder shape, mirrors TextInputState::config
    pub fn config(mut self, config: SelectableTextConfig) -> SelectableTextState {
        if let Some(v) = config.font_size {
            self.font_size = v;
        }
        if let Some(v) = config.font_weight {
            self.font_weight = v;
        }
        if let Some(v) = config.line_height {
            self.line_height = v;
        }
        self.styles = Box::new(std::mem::take(&mut self.styles).merge(config.styles));
        self.accessibility.merge_config(&config.accessibility);
        if let Some(custom) = config.custom_variant {
            self.styles.style = custom.merge(self.styles.style);
        }
        self
    }

    /// Accessibility semantics (role/name/state + tree
    /// registration), merged over the `StaticText` role node.
    /// The dynamic text/selection/read-only values are still
    /// refreshed per render and win over config-provided ones.
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> SelectableTextState {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of the displayed text).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> SelectableTextState {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> SelectableTextState {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(PlainStyle) -> PlainStyle,
    ) -> SelectableTextState {
        self.accessibility.focus_visible_style = Some(build(PlainStyle::new()));
        self
    }

    /// Custom visual variant style (merged under `.style(..)`
    /// overrides).
    #[must_use]
    pub fn custom_variant(mut self, style: PlainStyle) -> SelectableTextState {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Theme for styling.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> SelectableTextState {
        self.theme = Some(theme);
        self
    }

    /// Font size step.
    #[must_use]
    pub fn font_size(mut self, size: TextSize) -> SelectableTextState {
        self.font_size = size;
        self
    }

    /// Font weight.
    #[must_use]
    pub fn font_weight(mut self, weight: Weight) -> SelectableTextState {
        self.font_weight = weight;
        self
    }

    /// Line-height step.
    #[must_use]
    pub fn line_height(mut self, line_height: LineHeight) -> SelectableTextState {
        self.line_height = line_height;
        self
    }

    /// The full text.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.engine.content
    }

    /// Current selection (byte range).
    #[must_use]
    pub fn selection_range(&self) -> Range<usize> {
        self.engine.selected_range.clone()
    }

    /// Shared text-editing engine (read-only use: buffer +
    /// selection; editing methods stay unused here).
    #[must_use]
    pub fn editing_engine(&self) -> &crate::text_engine::TextEditingEngine {
        &self.engine
    }

    /// Paragraph direction mode (explicit LTR/RTL, or `Auto`
    /// from the first strong character). Drives the
    /// direction-aware `start` text alignment; selection and
    /// caret stay in logical coordinates. Glyph-level
    /// paragraph base direction in shaping remains a GPUI
    /// limitation (see `crate::text_engine::first_strong_direction`).
    #[must_use]
    pub fn paragraph_direction(
        mut self,
        direction: crate::text_engine::ParagraphDirection,
    ) -> SelectableTextState {
        self.engine.set_paragraph_direction(direction);
        self
    }

    /// In-place paragraph-direction setter (for entity-state
    /// updates; logical offsets unaffected).
    pub fn set_paragraph_direction(&mut self, direction: crate::text_engine::ParagraphDirection) {
        self.engine.set_paragraph_direction(direction);
    }

    /// Resolved direction of the paragraph containing the
    /// caret (selection end, or start when reversed).
    #[must_use]
    pub fn resolved_direction(&self) -> crate::text_engine::TextDirection {
        self.engine.resolved_direction()
    }

    /// Display text + source->rendered map for the current
    /// presentation: whitespace collapse (Normal/PreLine,
    /// mirroring the vendored GPUI collapse) composed with
    /// the case transform, when set. Source is never mutated.
    fn display_map(&self) -> (String, crate::text_mapping::TextIndexMap) {
        let source = &self.engine.content;
        let (collapsed, map) = match self.styles.style.white_space {
            Some(crate::style::StyleWhiteSpace::Normal) => {
                crate::text_mapping::TextIndexMap::whitespace_collapsed(source, false)
            }
            Some(crate::style::StyleWhiteSpace::PreLine) => {
                crate::text_mapping::TextIndexMap::whitespace_collapsed(source, true)
            }
            _ => (
                source.clone(),
                crate::text_mapping::TextIndexMap::identity(source),
            ),
        };
        if let Some(transform) = self.styles.style.text_transform {
            let (rendered, tmap) =
                crate::text_mapping::TextIndexMap::case_transformed(&collapsed, transform);
            (rendered, map.compose(&tmap))
        } else {
            (collapsed, map)
        }
    }

    /// Selected text slice.
    #[must_use]
    pub fn selected_text(&self) -> &str {
        self.engine.selected_text()
    }

    /// Replace the text (selection collapses to the start).
    pub fn set_text(&mut self, text: impl Into<String>, cx: &mut Context<Self>) {
        self.engine.set_programmatic(text);
        self.engine.move_to(0);
        self.last_lines.clear();
        self.display_map_cache = None;
        cx.notify();
    }

    fn cursor_offset(&self) -> usize {
        self.engine.cursor_offset()
    }

    fn move_to(&mut self, offset: usize, cx: &mut Context<Self>) {
        self.engine.move_to(offset);
        cx.notify();
    }

    /// Whether selection gestures are enabled (`user_select`).
    fn selection_enabled(&self) -> bool {
        self.styles.style.user_select.unwrap_or(true)
    }

    fn select_to(&mut self, offset: usize, cx: &mut Context<Self>) {
        if !self.selection_enabled() {
            return;
        }
        self.engine.select_to(offset, true);
        cx.notify();
    }

    fn previous_boundary(&self, offset: usize) -> usize {
        self.engine.previous_boundary(offset)
    }

    fn next_boundary(&self, offset: usize) -> usize {
        self.engine.next_boundary(offset)
    }

    /// Map a window-space pointer position into layout space using
    /// the paint transform captured at the last prepaint (singular
    /// matrices fall back to the raw position). Handles scale,
    /// rotation, skew, translation, and nested combinations.
    fn localize_point(&self, screen: Point<Pixels>) -> Point<Pixels> {
        match self.paint_transform {
            Some(forward) if !forward.is_identity() => forward
                .inverse()
                .map_or(screen, |inverse| inverse.apply(screen)),
            _ => screen,
        }
    }

    fn index_for_mouse_position(&self, position: Point<Pixels>) -> usize {
        if self.last_lines.is_empty() || self.engine.content.is_empty() {
            return 0;
        }
        let mut chosen = &self.last_lines[0];
        for line in &self.last_lines {
            if position.y < line.bounds.bottom() {
                chosen = line;
                break;
            }
            chosen = line;
        }
        let local = chosen
            .line
            .closest_index_for_x(position.x - chosen.bounds.left());
        // Line ranges are display ranges; convert back to a
        // source offset through the shared index map.
        let map = self
            .display_map_cache
            .clone()
            .unwrap_or_else(|| self.display_map().1);
        map.rendered_to_source(chosen.range.start + local)
            .min(self.engine.content.len())
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.focus_handle.focus(window, cx);
        self.is_selecting = true;
        if event.click_count >= 2 && self.selection_enabled() {
            let at = self.index_for_mouse_position(self.localize_point(window.mouse_position()));
            let start = prev_word_boundary(&self.engine.content, at);
            let end = next_word_boundary(&self.engine.content, start);
            self.engine.selected_range = start..end;
            self.engine.selection_reversed = false;
            cx.notify();
        } else if event.modifiers.shift {
            self.select_to(
                self.index_for_mouse_position(self.localize_point(window.mouse_position())),
                cx,
            );
        } else {
            self.move_to(
                self.index_for_mouse_position(self.localize_point(window.mouse_position())),
                cx,
            );
        }
    }

    fn on_mouse_up(
        &mut self,
        _event: &MouseUpEvent,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) {
        self.is_selecting = false;
    }

    fn on_mouse_move(
        &mut self,
        _event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_selecting {
            self.select_to(
                self.index_for_mouse_position(self.localize_point(window.mouse_position())),
                cx,
            );
        }
    }

    fn act_copy(&mut self, _action: &Copy, _window: &mut Window, cx: &mut Context<Self>) {
        if !self.engine.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.engine.content[self.engine.selected_range.clone()].to_string(),
            ));
        }
    }
}

impl gpui::Focusable for SelectableTextState {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

struct SelectablePaintElement {
    state: gpui::Entity<SelectableTextState>,
}

impl gpui::Element for SelectablePaintElement {
    type RequestLayoutState = ();
    type PrepaintState = (
        Vec<PaintLine>,
        Vec<gpui::PaintQuad>,
        crate::text_mapping::TextIndexMap,
    );

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let state = self.state.read(cx);
        let mut style = Style::default();
        style.size.width = relative(1.0).into();
        style.size.height = relative(1.0).into();
        let _ = &state.theme;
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
    ) -> (
        Vec<PaintLine>,
        Vec<gpui::PaintQuad>,
        crate::text_mapping::TextIndexMap,
    ) {
        let paint_transform = {
            let current = window.current_transform();
            crate::rendering::Transform2D {
                a: current.rotation_scale[0][0],
                c: current.rotation_scale[0][1],
                b: current.rotation_scale[1][0],
                d: current.rotation_scale[1][1],
                e: current.translation[0],
                f: current.translation[1],
            }
        };
        self.state.update(cx, |state, _cx| {
            state.paint_transform = Some(paint_transform);
        });
        let state = self.state.read(cx);
        let theme = resolve_theme(state.theme.clone());
        let font_size = theme.tokens.font_size(state.font_size);
        let line_height_px = theme.tokens.line_height(state.line_height, state.font_size);
        let base_font = {
            let mut font = window.text_style().font();
            if let Some(family) = &theme.tokens.typography.font_family {
                font.family = family.clone();
            }
            font.weight = state.font_weight.to_gpui();
            font
        };
        let text_colour = theme.colors.get(SemanticColor::Foreground);
        let (display_text, display_map) = state.display_map();
        let shaped = wrap_lines(
            window,
            &display_text,
            bounds.size.width,
            true,
            font_size,
            |_text, range| {
                vec![TextRun {
                    len: range.end - range.start,
                    font: base_font.clone(),
                    color: text_colour,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                    letter_spacing: state.styles.style.letter_spacing.unwrap_or_default(),
                    word_spacing: state.styles.style.word_spacing.unwrap_or_default(),
                    overline: None,
                    text_shadow: None,
                }]
            },
        );
        let selection_colour = theme.colors.get(SemanticColor::Selection);
        let mut lines = Vec::with_capacity(shaped.len());
        let mut quads = Vec::new();
        // Direction-aware block alignment (CSS `start`): an
        // RTL paragraph anchors its lines to the right edge
        // of the content box. Per-line paragraph direction
        // resolves through the display->source map
        // (whitespace-collapse/transform aware); glyph
        // order itself is content-derived (GPUI shapes bidi
        // runs natively, no base-direction override).
        for (index, (range, line)) in shaped.into_iter().enumerate() {
            let top = bounds.top() + line_height_px * index;
            let content_start = display_map.rendered_to_source(range.start);
            let align_offset = if state.engine.resolved_direction_at(content_start).is_rtl() {
                (f32::from(bounds.size.width) - f32::from(line.width())).max(0.0)
            } else {
                0.0
            };
            let line_bounds = Bounds::new(
                point(bounds.left() + px(align_offset), top),
                size(bounds.size.width, line_height_px),
            );
            let display_selection =
                display_map.source_range_to_rendered(&state.engine.selected_range);
            let sel_start = display_selection.start.max(range.start);
            let sel_end = display_selection.end.min(range.end);
            if sel_start < sel_end {
                quads.push(gpui::fill(
                    Bounds::from_corners(
                        point(
                            line_bounds.left() + line.x_for_index(sel_start - range.start),
                            line_bounds.top(),
                        ),
                        point(
                            line_bounds.left() + line.x_for_index(sel_end - range.start),
                            line_bounds.bottom(),
                        ),
                    ),
                    selection_colour,
                ));
            }
            lines.push(PaintLine {
                range,
                line,
                bounds: line_bounds,
                align_offset,
            });
        }
        (lines, quads, display_map)
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        prepaint: &mut (
            Vec<PaintLine>,
            Vec<gpui::PaintQuad>,
            crate::text_mapping::TextIndexMap,
        ),
        window: &mut Window,
        cx: &mut App,
    ) {
        for quad in &prepaint.1 {
            window.paint_quad(quad.clone());
        }
        for line in &prepaint.0 {
            let _ = line.line.paint(
                line.bounds.origin,
                window.line_height(),
                gpui::TextAlign::Left,
                None,
                window,
                cx,
            );
        }
        self.state.update(cx, |state, _cx| {
            state.last_lines.clone_from(&prepaint.0);
            state.display_map_cache = Some(prepaint.2.clone());
            let _ = bounds;
        });
    }
}

impl Render for SelectableTextState {
    #[allow(clippy::too_many_lines)] // text + selection paint wiring in one pass
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let logical_lines = self.display_map().0.matches('\n').count() + 1;
        let theme = resolve_theme(self.theme.clone());
        let height = theme.tokens.line_height(self.line_height, self.font_size) * logical_lines;
        let element = div()
            .h(height)
            .key_context("PlainUiSelectableText")
            .track_focus(&self.focus_handle.clone())
            .cursor(gpui::CursorStyle::IBeam)
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .on_action(cx.listener(Self::act_copy))
            .on_action(
                cx.listener(|this: &mut Self, _event: &SelectAll, _window, cx| {
                    if !this.selection_enabled() {
                        return;
                    }
                    this.engine.selected_range = 0..this.engine.content.len();
                    this.engine.selection_reversed = false;
                    cx.notify();
                }),
            )
            .on_action(cx.listener(|this: &mut Self, _event: &Left, _window, cx| {
                let target = if this.engine.selected_range.is_empty() {
                    this.previous_boundary(this.cursor_offset())
                } else {
                    this.engine.selected_range.start
                };
                this.move_to(target, cx);
            }))
            .on_action(cx.listener(|this: &mut Self, _event: &Right, _window, cx| {
                let target = if this.engine.selected_range.is_empty() {
                    this.next_boundary(this.cursor_offset())
                } else {
                    this.engine.selected_range.end
                };
                this.move_to(target, cx);
            }))
            .on_action(
                cx.listener(|this: &mut Self, _event: &SelectLeft, _window, cx| {
                    let target = this.previous_boundary(this.cursor_offset());
                    this.select_to(target, cx);
                }),
            )
            .on_action(
                cx.listener(|this: &mut Self, _event: &SelectRight, _window, cx| {
                    let target = this.next_boundary(this.cursor_offset());
                    this.select_to(target, cx);
                }),
            )
            .on_action(
                cx.listener(|this: &mut Self, _event: &WordLeft, _window, cx| {
                    let target = prev_word_boundary(&this.engine.content, this.cursor_offset());
                    this.move_to(target, cx);
                }),
            )
            .on_action(
                cx.listener(|this: &mut Self, _event: &WordRight, _window, cx| {
                    let target = next_word_boundary(&this.engine.content, this.cursor_offset());
                    this.move_to(target, cx);
                }),
            )
            .on_action(
                cx.listener(|this: &mut Self, _event: &SelectWordLeft, _window, cx| {
                    let target = prev_word_boundary(&this.engine.content, this.cursor_offset());
                    this.select_to(target, cx);
                }),
            )
            .on_action(
                cx.listener(|this: &mut Self, _event: &SelectWordRight, _window, cx| {
                    let target = next_word_boundary(&this.engine.content, this.cursor_offset());
                    this.select_to(target, cx);
                }),
            )
            .on_action(cx.listener(|this: &mut Self, _event: &Home, _window, cx| {
                this.move_to(0, cx);
            }))
            .on_action(cx.listener(|this: &mut Self, _event: &End, _window, cx| {
                let end = this.engine.content.len();
                this.move_to(end, cx);
            }))
            // Editing actions are intentionally ignored (read-only):
            // Backspace/Delete/Undo/Redo/Enter/Cut/Paste/LineUp/LineDown
            // have scroll-independent no-op semantics for this view.
            .on_action(cx.listener(|_this: &mut Self, _event: &Backspace, _w, _cx| {}))
            .on_action(cx.listener(|_this: &mut Self, _event: &Delete, _w, _cx| {}))
            .on_action(cx.listener(|_this: &mut Self, _event: &Undo, _w, _cx| {}))
            .on_action(cx.listener(|_this: &mut Self, _event: &Redo, _w, _cx| {}))
            .on_action(cx.listener(|_this: &mut Self, _event: &Enter, _w, _cx| {}))
            .on_action(cx.listener(|_this: &mut Self, _event: &LineUp, _w, _cx| {}))
            .on_action(cx.listener(|_this: &mut Self, _event: &LineDown, _w, _cx| {}))
            .on_action(cx.listener(|_this: &mut Self, _event: &Cut, _w, _cx| {}))
            .on_action(cx.listener(|_this: &mut Self, _event: &Paste, _w, _cx| {}))
            .child(SelectablePaintElement { state: cx.entity() });
        let styled = (*self.styles).apply_all(element, &theme, false);
        // Stored accessibility info (config/builders merged over
        // the `StaticText` role defaults); the dynamic closure
        // below still refreshes text value/selection/read-only
        // per render.
        let info = self.accessibility.clone();
        let semantic_entity = cx.entity();
        let dynamic_entity = cx.entity();
        crate::accessibility::AccessibleElement::with_dynamic(
            styled.into_any_element(),
            info,
            Some(self.focus_handle.clone()),
            move |info, _window, cx| {
                let state = dynamic_entity.read(cx);
                info.text_value = Some(state.engine.content.clone().into());
                info.selection_start = Some(state.engine.selected_range.start);
                info.selection_end = Some(state.engine.selected_range.end);
                info.read_only = true;
            },
        )
        .semantic_action(move |action, _bounds, _window, cx| {
            use crate::semantic_actions::{ActionError, SemanticAction};
            match action {
                SemanticAction::SetText(_) => Err(ActionError::ReadOnly),
                SemanticAction::SetTextSelection { start, end } => {
                    semantic_entity.update(cx, |state, _cx| {
                        let len = state.engine.content.len();
                        let mut start = start.min(len);
                        let mut end = end.min(len).max(start);
                        while start > 0 && !state.engine.content.is_char_boundary(start) {
                            start -= 1;
                        }
                        while end < len && !state.engine.content.is_char_boundary(end) {
                            end += 1;
                        }
                        state.engine.selected_range = start..end;
                    });
                    Ok(())
                }
                _ => Err(ActionError::Unsupported),
            }
        })
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use gpui::{AppContext, Modifiers, ParentElement, TestAppContext, point, px};

    struct Root {
        text: gpui::Entity<SelectableTextState>,
    }

    impl Render for Root {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div().size_full().p(px(8.0)).child(self.text.clone())
        }
    }

    #[gpui::test]
    fn mouse_drag_selects_and_copy_writes_clipboard(cx: &mut TestAppContext) {
        let (root, cx) = cx.add_window_view(|_window, cx| Root {
            text: cx.new(|cx| SelectableTextState::new(cx, "hello selectable world")),
        });
        let text = root.update(cx, |root, _cx| root.text.clone());
        // Focus so keyboard/action dispatch reaches the selectable view.
        cx.update(|window, cx| {
            text.update(cx, |state, cx| {
                state.focus_handle.focus(window, cx);
            });
        });
        cx.simulate_mouse_down(
            point(px(10.0), px(10.0)),
            gpui::MouseButton::Left,
            Modifiers::default(),
        );
        cx.simulate_mouse_move(
            point(px(70.0), px(10.0)),
            Some(gpui::MouseButton::Left),
            Modifiers::default(),
        );
        cx.simulate_mouse_up(
            point(px(70.0), px(10.0)),
            gpui::MouseButton::Left,
            Modifiers::default(),
        );
        let selected = text.update(cx, |state, _cx| state.selected_text().to_string());
        assert!(!selected.is_empty(), "drag should select some text");
        cx.dispatch_action(Copy);
        cx.run_until_parked();
        let clipboard = cx
            .update(|window, cx| {
                let _ = window;
                cx.read_from_clipboard().and_then(|item| item.text())
            })
            .expect("clipboard text after copy");
        assert_eq!(clipboard, selected);
    }
}
