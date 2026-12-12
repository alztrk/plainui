//! state (split from `text_input.rs`; see the parent module docs).

use crate::style::{Style as PlainStyle, StyleProps};
use crate::theme::Theme;
use crate::tokens::{TextSize, Weight};
use gpui::{
    AnyView, App, Bounds, ClipboardItem, Context, ElementId, Entity, FocusHandle, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, Point, Render, ScrollHandle, Task, Window,
};
use std::ops::Range;
use std::rc::Rc;
use std::time::Duration;

use super::config::*;
use super::validation::*;

pub(super) struct ResizeWidth {
    pub(super) current: Pixels,
    pub(super) min: Pixels,
    pub(super) max: Pixels,
}

#[derive(Clone, Copy)]
pub(super) struct ResizeOrigin {
    pub(super) pointer: Point<Pixels>,
    pub(super) rows: usize,
    pub(super) width: Pixels,
}

/// Editable text-input entity (single-line `Input` and multi-line
/// `Textarea` are both this type; see the [`Input`]/[`Textarea`] aliases).
#[allow(clippy::struct_excessive_bools)] // independent input mode flags
pub struct TextInputState {
    pub(super) focus_handle: FocusHandle,
    pub(super) engine: crate::text_engine::TextEditingEngine,
    pub(super) placeholder: String,
    pub(super) last_lines: Vec<PaintLine>,
    pub(super) last_bounds: Option<Bounds<Pixels>>,
    pub(super) paint_transform: Option<crate::rendering::Transform2D>,
    pub(super) is_selecting: bool,
    pub(super) theme: Option<Theme>,
    pub(super) font_size: TextSize,
    pub(super) font_weight: Weight,
    pub(super) multiline: bool,
    pub(super) rows: usize,
    /// Auto-grow bounds `(min_rows, max_rows)` for multiline inputs.
    pub(super) auto_grow: Option<(usize, usize)>,
    /// User dragged the resize grip; manual rows win over auto-grow.
    pub(super) manual_rows: bool,
    /// Grapheme limit for edits (`None` = unlimited).
    pub(super) char_limit: Option<usize>,
    pub(super) show_counter: bool,
    pub(super) counter_remaining_mode: bool,
    pub(super) counter_warning_threshold: Option<usize>,
    pub(super) show_clear: bool,
    pub(super) resize_limits: Option<(usize, usize)>,
    pub(super) resize_width: Option<ResizeWidth>,
    pub(super) resize_origin: Option<ResizeOrigin>,
    pub(super) password: bool,
    pub(super) readonly: bool,
    pub(super) disabled: bool,
    pub(super) validation: ValidationState,
    pub(super) focused: bool,
    pub(super) blink_visible: bool,
    /// Smooth-caret animation: (line index, from x, target x, started).
    /// Same-line caret moves interpolate over ~120 ms; line changes snap.
    pub(super) caret_smooth: Option<(usize, f32, f32, std::time::Instant)>,
    /// Display text as of the last paint; when it changes (typing,
    /// paste, IME commit, programmatic set) the caret snaps to its
    /// target instead of interpolating — restarting a 120 ms ease
    /// on every keystroke left the caret permanently trailing
    /// behind fast typing.
    pub(super) last_paint_text: Option<String>,
    pub(super) blink_epoch: usize,
    pub(super) blink_task: Option<Task<()>>,
    pub(super) on_change: Option<ValueHandler>,
    pub(super) on_submit: Option<ValueHandler>,
    pub(super) on_focus: Option<crate::components::focus_watcher::FocusHandler>,
    pub(super) on_blur: Option<crate::components::focus_watcher::FocusHandler>,
    pub(super) focus_subscriptions: Vec<gpui::Subscription>,
    pub(super) focus_registered: bool,
    pub(super) scroll_handle: ScrollHandle,
    // Boxed: StyleProps is ~6 KiB and EffectConfig ~10 KiB; keeping
    // them inline made every TextInputState ~20 KiB, which blew up
    // stack frames in builders constructing several inputs.
    pub(super) styles: Box<StyleProps>,
    pub(super) leading: Option<AnyView>,
    pub(super) trailing: Option<AnyView>,
    pub(super) identity: Option<ElementId>,
    pub(super) motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    pub(super) effect: Option<Box<crate::effects::EffectConfig>>,
    pub(super) peer_id: Option<String>,
    pub(super) accessibility: crate::accessibility::AccessibilityInfo,
}

/// Single-line text input (entity type alias).
pub type Input = TextInputState;
/// Multi-line text input (entity type alias; construct with
/// [`TextInputState::multiline`]).
pub type Textarea = TextInputState;

impl TextInputState {
    /// New empty single-line input.
    #[must_use]
    pub fn new(cx: &mut Context<Self>) -> TextInputState {
        let mut state = TextInputState {
            focus_handle: cx.focus_handle(),
            engine: crate::text_engine::TextEditingEngine::new(),
            placeholder: String::new(),
            last_lines: Vec::new(),
            last_bounds: None,
            paint_transform: None,
            is_selecting: false,
            theme: None,
            font_size: TextSize::Base,
            font_weight: crate::config::current()
                .font_weight_default
                .unwrap_or(Weight::Normal),
            multiline: false,
            rows: 1,
            auto_grow: None,
            manual_rows: false,
            char_limit: None,
            show_counter: false,
            counter_remaining_mode: false,
            counter_warning_threshold: None,
            show_clear: false,
            resize_limits: None,
            resize_width: None,
            resize_origin: None,
            password: false,
            readonly: false,
            disabled: false,
            validation: ValidationState::None,
            focused: false,
            blink_visible: true,
            caret_smooth: None,
            last_paint_text: None,
            blink_epoch: 0,
            blink_task: None,
            on_change: None,
            on_submit: None,
            on_focus: None,
            on_blur: None,
            focus_subscriptions: Vec::new(),
            focus_registered: false,
            scroll_handle: ScrollHandle::new(),
            leading: None,
            styles: Box::new(StyleProps::default()),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::TextInput,
            ),
            trailing: None,
            identity: None,
            motion: None,
            effect: None,
            peer_id: None,
        };
        let defaults = crate::config::current().input.clone();
        if let Some(v) = defaults.placeholder {
            state.placeholder = v.to_string();
        }
        if let Some(v) = defaults.disabled {
            state.disabled = v;
        }
        if let Some(v) = defaults.readonly {
            state.readonly = v;
        }
        if let Some(v) = defaults.password {
            state.password = v;
        }
        if let Some(v) = defaults.font_size {
            state.font_size = v;
        }
        if let Some(motion) = defaults.motion {
            state.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            state.effect = Some(effect);
        }
        state
    }

    /// New multi-line textarea with `rows` visible lines.
    #[must_use]
    pub fn multiline(cx: &mut Context<Self>, rows: usize) -> TextInputState {
        let mut state = TextInputState::new(cx);
        state.multiline = true;
        state.accessibility.role = crate::accessibility::SemanticRole::TextArea;
        state.rows = rows.max(1);
        state
    }

    /// Enable vertical resizing by whole rows for a multiline input.
    #[must_use]
    pub fn resize_rows(mut self, min: usize, max: usize) -> Self {
        if self.multiline {
            let min = min.max(1);
            let max = max.max(min);
            self.rows = self.rows.clamp(min, max);
            self.resize_limits = (min < max).then_some((min, max));
        }
        self
    }

    /// Grow the multiline visible height with content between
    /// `min_rows` and `max_rows` (wrapped lines). Dragging the
    /// resize grip switches to manual rows (see `resize_rows`);
    /// programmatic `set_value` does not clear the manual choice.
    #[must_use]
    pub fn auto_grow(mut self, min_rows: usize, max_rows: usize) -> Self {
        if self.multiline {
            let min = min_rows.max(1);
            let max = max_rows.max(min);
            self.auto_grow = Some((min, max));
            self.manual_rows = false;
        }
        self
    }

    /// Effective visible rows: auto-grown (from last shaped lines)
    /// unless the user manually resized.
    pub(super) fn effective_rows(&self) -> usize {
        if let (Some((min, max)), false) = (self.auto_grow, self.manual_rows) {
            return self.last_lines.len().max(1).clamp(min, max);
        }
        self.rows
    }

    /// Limit edits to `limit` graphemes (typing/paste/IME are
    /// truncated at grapheme boundaries; `set_value` is not
    /// truncated). `0` means unlimited.
    #[must_use]
    pub fn character_limit(mut self, limit: usize) -> Self {
        self.char_limit = (limit > 0).then_some(limit);
        self
    }

    /// Show a clear (×) button at the trailing edge while the
    /// field has content (hidden when disabled/read-only).
    /// Clicking clears the text and fires `on_change("")`.
    #[must_use]
    pub fn show_clear_button(mut self, show: bool) -> Self {
        self.show_clear = show;
        self
    }

    /// Show a character counter below the field.
    #[must_use]
    pub fn show_character_count(mut self, show: bool) -> Self {
        self.show_counter = show;
        self
    }

    /// Counter shows remaining characters (`N remaining`)
    /// instead of `count / limit` (requires a limit to differ;
    /// without one it falls back to the plain count).
    #[must_use]
    pub fn counter_shows_remaining(mut self, remaining: bool) -> Self {
        self.counter_remaining_mode = remaining;
        self
    }

    /// Counter turns warning-coloured when at most `remaining`
    /// characters are left (see `characters_remaining`).
    #[must_use]
    pub fn counter_warning_threshold(mut self, remaining: usize) -> Self {
        self.counter_warning_threshold = Some(remaining);
        self
    }

    /// Characters left before `character_limit` (None when
    /// unlimited). Saturating at zero.
    #[must_use]
    pub fn characters_remaining(&self) -> Option<usize> {
        self.char_limit
            .map(|limit| limit.saturating_sub(self.character_count()))
    }

    /// Current grapheme count of the content.
    #[must_use]
    pub fn character_count(&self) -> usize {
        crate::text_engine::grapheme_boundaries(&self.engine.content)
            .len()
            .saturating_sub(1)
    }

    /// Enable horizontal resizing of a multiline input in logical pixels.
    /// Combine with `resize_rows` to resize both axes from the same corner.
    /// The parent can constrain the rendered width below the requested size.
    #[must_use]
    pub fn resize_width(
        mut self,
        initial: Pixels,
        limits: std::ops::RangeInclusive<Pixels>,
    ) -> Self {
        if self.multiline {
            let (min, max) = limits.into_inner();
            let min = min.max(gpui::px(1.0));
            let max = max.max(min);
            self.resize_width = Some(ResizeWidth {
                current: initial.clamp(min, max),
                min,
                max,
            });
        }
        self
    }

    pub(super) fn resize_to(
        &mut self,
        pointer: Point<Pixels>,
        line_height: Pixels,
        cx: &mut Context<Self>,
    ) {
        let Some(start) = self.resize_origin else {
            return;
        };
        let delta = pointer - start.pointer;
        let mut changed = false;
        if let Some((min, max)) = self.resize_limits {
            let rows = usize::from((delta.y.abs() / f32::from(line_height).max(1.0)).round());
            let next = if delta.y < Pixels::ZERO {
                start.rows.saturating_sub(rows)
            } else {
                start.rows.saturating_add(rows)
            }
            .clamp(min, max);
            changed = next != self.rows;
            self.rows = next;
            if changed {
                self.manual_rows = true;
            }
        }
        if let Some(width) = &mut self.resize_width {
            let next = (start.width + delta.x).clamp(width.min, width.max);
            changed |= next != width.current;
            width.current = next;
        }
        if changed {
            cx.notify();
        }
    }

    /// Replace the theme after creation (notifies observers).
    pub fn set_theme(&mut self, theme: Theme, cx: &mut Context<Self>) {
        self.theme = Some(theme);
        cx.notify();
    }

    /// Theme for styling (pass the application theme).
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> TextInputState {
        self.theme = Some(theme);
        self
    }
    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> TextInputState {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text and tooltip).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> TextInputState {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> TextInputState {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> TextInputState {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }
    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub fn custom_variant(mut self, style: crate::style::Style) -> TextInputState {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Explicit element identity for config-level motion/effect
    /// state (defaults to structural (positional) identity; set this when
    /// several inputs carry motion/effect).
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> TextInputState {
        self.identity = Some(id.into());
        self
    }
    /// Stable list key for config-level motion/effect identity
    /// (alias of `.id(..)`; prefer keys in dynamic lists so
    /// identity survives reordering).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> TextInputState {
        self.identity = Some(key.into());
        self
    }

    /// Reusable style overrides (merged over the component defaults).
    #[must_use]
    pub fn style(mut self, style: PlainStyle) -> TextInputState {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Enable/disable selection gestures (`user-select`); caret
    /// movement and editing are unaffected.
    #[must_use]
    pub fn user_select(mut self, enabled: bool) -> TextInputState {
        self.styles.style = self.styles.style.user_select(enabled);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: PlainStyle) -> TextInputState {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: PlainStyle) -> TextInputState {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: PlainStyle) -> TextInputState {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(PlainStyle) -> PlainStyle) -> TextInputState {
        self.styles.hover = build(PlainStyle::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus_style_with(
        mut self,
        build: impl FnOnce(PlainStyle) -> PlainStyle,
    ) -> TextInputState {
        self.styles.focus = build(PlainStyle::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(PlainStyle) -> PlainStyle) -> TextInputState {
        self.styles.active = build(PlainStyle::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(
        mut self,
        build: impl FnOnce(PlainStyle) -> PlainStyle,
    ) -> TextInputState {
        self.styles.disabled = build(PlainStyle::new());
        self
    }

    /// Apply a reusable [`TextInputConfig`]: only set fields are applied;
    /// later builders override the config.
    #[must_use]
    pub fn config(mut self, config: TextInputConfig) -> TextInputState {
        if let Some(v) = config.placeholder {
            self.placeholder = v.to_string();
        }
        if let Some(v) = config.disabled {
            self.disabled = v;
        }
        if let Some(v) = config.readonly {
            self.readonly = v;
        }
        if let Some(v) = config.password {
            self.password = v;
        }
        if let Some(v) = config.font_size {
            self.font_size = v;
        }
        self.styles = Box::new(std::mem::take(&mut self.styles).merge(config.styles));
        self.accessibility.merge_config(&config.accessibility);
        if let Some(custom) = config.custom_variant {
            self.styles.style = custom.merge(self.styles.style);
        }
        if let Some(motion) = config.motion {
            self.motion = Some((motion, config.motion_trigger));
        }
        if let Some(effect) = config.effect {
            self.effect = Some(effect);
        }
        self
    }
    /// Leading slot view (icon/decoration before the text). Views are
    /// entity handles, so slots persist across frames correctly.
    #[must_use]
    pub fn leading(mut self, view: Entity<impl Render>) -> TextInputState {
        self.leading = Some(view.into());
        self
    }

    /// Trailing slot view (action/decoration after the text).
    #[must_use]
    pub fn trailing(mut self, view: Entity<impl Render>) -> TextInputState {
        self.trailing = Some(view.into());
        self
    }

    /// Focus handler (fires when this input gains focus).
    /// Register before first render for guaranteed wiring.
    #[must_use]
    pub fn on_focus(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> TextInputState {
        self.on_focus = Some(std::rc::Rc::new(handler));
        self
    }

    /// Blur handler (fires when this input loses focus).
    #[must_use]
    pub fn on_blur(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> TextInputState {
        self.on_blur = Some(std::rc::Rc::new(handler));
        self
    }

    /// Placeholder text shown while empty.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> TextInputState {
        self.placeholder = placeholder.into();
        self
    }

    /// Initial value (selection placed at the end).
    #[must_use]
    pub fn initial_value(mut self, value: impl Into<String>) -> TextInputState {
        self.engine.content = value.into();
        let end = self.engine.content.len();
        self.engine.selected_range = end..end;
        self
    }

    /// Font size step.
    #[must_use]
    pub fn font_size(mut self, size: TextSize) -> TextInputState {
        self.font_size = size;
        self
    }

    /// Font weight.
    #[must_use]
    pub fn font_weight(mut self, weight: Weight) -> TextInputState {
        self.font_weight = weight;
        self
    }

    /// Paragraph direction mode (explicit LTR/RTL, or `Auto`
    /// from the first strong character). Caret/selection stay
    /// in logical coordinates; visual left/right navigation
    /// follows the resolved paragraph direction. Glyph-level
    /// paragraph base direction in shaping remains a GPUI
    /// limitation (see `crate::text_engine::first_strong_direction`).
    #[must_use]
    pub fn paragraph_direction(
        mut self,
        direction: crate::text_engine::ParagraphDirection,
    ) -> TextInputState {
        self.engine.set_paragraph_direction(direction);
        self
    }

    /// Mask the displayed text with `•` (the stored value is unchanged;
    /// IME marked-range underlines are skipped in password mode).
    #[must_use]
    pub fn password(mut self, password: bool) -> TextInputState {
        self.password = password;
        self
    }

    /// Read-only: selectable/copyable, not editable.
    #[must_use]
    pub fn readonly(mut self, readonly: bool) -> TextInputState {
        self.readonly = readonly;
        self
    }

    /// Disabled: not focusable, no editing, muted styling.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> TextInputState {
        self.disabled = disabled;
        self
    }

    /// Validation state (border colour).
    #[must_use]
    pub fn validation(mut self, validation: ValidationState) -> TextInputState {
        self.validation = validation;
        self
    }

    /// In-place read-only setter (for entity-state updates).
    pub fn set_readonly(&mut self, readonly: bool) {
        self.readonly = readonly;
    }

    /// In-place paragraph-direction setter (for entity-state
    /// updates; logical offsets unaffected).
    pub fn set_paragraph_direction(&mut self, direction: crate::text_engine::ParagraphDirection) {
        self.engine.set_paragraph_direction(direction);
    }

    /// Resolved direction of the paragraph containing the caret.
    #[must_use]
    pub fn resolved_direction(&self) -> crate::text_engine::TextDirection {
        self.engine.resolved_direction()
    }

    /// In-place disabled setter.
    pub fn set_disabled(&mut self, disabled: bool) {
        self.disabled = disabled;
    }

    /// Apply a named headless behaviour preset from the
    /// active config (`[behaviors.<name>]`) as editable
    /// policy (read-only/disabled/password/invalid via the
    /// shared `EditableConfig`); later builders override.
    #[must_use]
    pub fn behavior_preset(mut self, name: &str) -> TextInputState {
        if let Some(preset) = crate::config::current().behavior_preset_named(name) {
            preset.editable_config().apply(&mut self);
        }
        self
    }

    /// Automatic peer-state publishing id (focus/focus-visible
    /// from the focus subscriptions; disabled/invalid refreshed
    /// on every edit path).
    #[must_use]
    pub fn peer_id(mut self, id: impl Into<String>) -> TextInputState {
        self.peer_id = Some(id.into());
        self
    }

    /// Shared peer-publish helper for edit paths (window-scoped).
    pub(crate) fn publish_peer(&self, window: &mut Window) {
        if let Some(peer) = &self.peer_id {
            let invalid = self.validation == ValidationState::Invalid;
            let disabled = self.disabled;
            crate::responsive::update_peer_state(window, peer, |peer| {
                peer.disabled = disabled;
                peer.invalid = invalid;
            });
        }
    }

    /// In-place password-masking setter.
    pub fn set_password(&mut self, password: bool) {
        self.password = password;
    }

    /// In-place invalid setter (`true` → `ValidationState::Invalid`).
    pub fn set_invalid(&mut self, invalid: bool) {
        self.validation = if invalid {
            ValidationState::Invalid
        } else {
            ValidationState::Valid
        };
    }

    /// Called with the new value after every edit.
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> TextInputState {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Called on Enter in single-line mode with the current value.
    #[must_use]
    pub fn on_submit(
        mut self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> TextInputState {
        self.on_submit = Some(Rc::new(handler));
        self
    }

    /// Shared text-editing engine (authoritative buffer,
    /// selection, marked range, undo/redo for this entity).
    #[must_use]
    pub fn editing_engine(&self) -> &crate::text_engine::TextEditingEngine {
        &self.engine
    }

    /// Headless editable policy snapshot for this entity.
    #[must_use]
    pub fn editable_config(&self) -> crate::interaction::EditableConfig {
        crate::interaction::EditableConfig {
            read_only: self.readonly,
            disabled: self.disabled,
            password: self.password,
            invalid: self.validation == ValidationState::Invalid,
            required: self.accessibility.required,
        }
    }

    /// Current value.
    #[must_use]
    pub fn value(&self) -> &str {
        self.engine.content()
    }

    /// Currently selected text (`""` for a caret).
    #[must_use]
    pub fn selected_text(&self) -> &str {
        self.engine.selected_text()
    }

    /// Selection byte range in the value.
    #[must_use]
    pub fn selection_range(&self) -> Range<usize> {
        self.engine.selected_range()
    }

    /// Programmatically replace the value (selection moves to the end;
    /// not recorded on the undo stack). Returns whether it changed.
    pub fn set_value(&mut self, value: impl Into<String>) -> bool {
        self.engine.set_programmatic(value)
    }

    /// Update the placeholder after creation. Returns whether
    /// it changed.
    pub fn set_placeholder(&mut self, placeholder: impl Into<String>) -> bool {
        let placeholder = placeholder.into();
        if self.placeholder == placeholder {
            return false;
        }
        self.placeholder = placeholder;
        true
    }

    /// Focus this input.
    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        if !self.disabled {
            self.focus_handle.focus(window, cx);
        }
    }

    /// Whether the input currently has keyboard focus.
    #[must_use]
    pub fn is_focused(&self) -> bool {
        self.focused
    }

    /// Update validation styling after creation (e.g. from an
    /// `on_change` handler validating the current value).
    pub fn set_validation(&mut self, validation: ValidationState, cx: &mut Context<Self>) {
        if self.validation != validation {
            self.validation = validation;
            cx.notify();
        }
    }

    /// Restart the blink phase (show caret now, don't toggle on the
    /// next tick). Called on focus, typing, and navigation.
    pub(crate) fn reset_blink(&mut self) {
        self.blink_visible = true;
        self.blink_epoch += 1;
    }

    pub(crate) fn cursor_offset(&self) -> usize {
        self.engine.cursor_offset()
    }

    pub(crate) fn move_to(&mut self, offset: usize, cx: &mut Context<Self>) {
        self.engine.move_to(offset);
        self.reset_blink();
        cx.notify();
    }

    /// Whether selection gestures are enabled (`user_select`).
    pub(crate) fn selection_enabled(&self) -> bool {
        self.styles.style.user_select.unwrap_or(true)
    }

    pub(crate) fn select_to(&mut self, offset: usize, cx: &mut Context<Self>) {
        if !self.selection_enabled() {
            return;
        }
        self.engine.select_to(offset, true);
        self.reset_blink();
        cx.notify();
    }

    pub(crate) fn previous_boundary(&self, offset: usize) -> usize {
        self.engine.previous_boundary(offset)
    }

    pub(crate) fn next_boundary(&self, offset: usize) -> usize {
        self.engine.next_boundary(offset)
    }

    /// One grapheme visually left of `offset` (resolved
    /// paragraph direction; logical offsets preserved).
    pub(crate) fn visual_left_boundary(&self, offset: usize) -> usize {
        self.engine.visual_left_boundary(offset)
    }

    /// One grapheme visually right of `offset`.
    pub(crate) fn visual_right_boundary(&self, offset: usize) -> usize {
        self.engine.visual_right_boundary(offset)
    }

    pub(crate) fn word_boundaries_prev(&self, offset: usize) -> usize {
        self.engine.word_boundaries_prev(offset)
    }

    pub(crate) fn word_boundaries_next(&self, offset: usize) -> usize {
        self.engine.word_boundaries_next(offset)
    }

    pub(crate) fn word_range_at(&self, offset: usize) -> Range<usize> {
        self.engine.word_range_at(offset)
    }

    /// Map a window-space pointer position into layout space using
    /// the paint transform captured at the last prepaint (singular
    /// matrices fall back to the raw position). Handles scale,
    /// rotation, skew, translation, and nested combinations.
    pub(crate) fn localize_point(&self, screen: Point<Pixels>) -> Point<Pixels> {
        match self.paint_transform {
            Some(forward) if !forward.is_identity() => forward
                .inverse()
                .map_or(screen, |inverse| inverse.apply(screen)),
            _ => screen,
        }
    }

    pub(crate) fn index_for_mouse_position(&self, position: Point<Pixels>) -> usize {
        if self.last_lines.is_empty() {
            return 0;
        }
        let mut best: Option<&PaintLine> = None;
        for line in &self.last_lines {
            if position.y < line.bounds.bottom() {
                best = Some(line);
                break;
            }
            best = Some(line);
        }
        let Some(line) = best else { return 0 };
        if self.engine.content.is_empty() {
            return 0;
        }
        let local = line
            .line
            .closest_index_for_x(position.x - line.bounds.left());
        if self.password {
            // `local` is a byte index into this line's bullet
            // display text; the shared source/rendered map
            // converts line-local rendered -> global source.
            let map = crate::text_mapping::TextIndexMap::password(&self.engine.content);
            return map.rendered_to_source(map.source_to_rendered(line.range.start) + local);
        }
        (line.range.start + local).min(self.engine.content.len())
    }

    pub(crate) fn replace_range(
        &mut self,
        range: Range<usize>,
        new_text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.readonly || self.disabled {
            return;
        }
        let truncated;
        let new_text = if let Some(limit) = self.char_limit {
            let removed =
                crate::text_engine::grapheme_boundaries(&self.engine.content[range.clone()])
                    .len()
                    .saturating_sub(1);
            let current = self.character_count();
            let allowed = limit.saturating_sub(current.saturating_sub(removed));
            let bounds = crate::text_engine::grapheme_boundaries(new_text);
            let take = allowed.min(bounds.len().saturating_sub(1));
            let byte_len = bounds.get(take).copied().unwrap_or(new_text.len());
            truncated = new_text[..byte_len].to_string();
            &truncated
        } else {
            new_text
        };
        let Some(value) = self.engine.replace_range(range, new_text, self.multiline) else {
            return;
        };
        self.publish_peer(window);
        self.reset_blink();
        if let Some(handler) = &self.on_change {
            handler(&value, window, cx);
        }
        cx.notify();
    }

    pub(crate) fn undo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(value) = self.engine.undo() else {
            return;
        };
        self.publish_peer(window);
        if let Some(handler) = &self.on_change {
            handler(&value, window, cx);
        }
        cx.notify();
    }

    pub(crate) fn redo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(value) = self.engine.redo() else {
            return;
        };
        self.publish_peer(window);
        if let Some(handler) = &self.on_change {
            handler(&value, window, cx);
        }
        cx.notify();
    }

    pub(crate) fn ensure_blink_task(&mut self, cx: &mut Context<Self>) {
        if self.blink_task.is_some() {
            return;
        }
        let mut last_epoch = self.blink_epoch;
        self.blink_task = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(530))
                    .await;
                let Some(entity) = this.upgrade() else { break };
                entity.update(cx, |this, cx| {
                    if this.blink_epoch != last_epoch {
                        // Focus/typing/navigation reset the phase: keep
                        // the caret visible for a full interval.
                        last_epoch = this.blink_epoch;
                        this.blink_visible = true;
                        cx.notify();
                    } else if this.focused {
                        this.blink_visible = !this.blink_visible;
                        cx.notify();
                    }
                });
            }
        }));
    }

    // -- action handlers -------------------------------------------------
    pub(crate) fn act_backspace(
        &mut self,
        _a: &Backspace,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.readonly || self.disabled {
            return;
        }
        let range = if self.engine.selected_range.is_empty() {
            self.previous_boundary(self.cursor_offset())..self.cursor_offset()
        } else {
            self.engine.selected_range.clone()
        };
        self.replace_range(range, "", window, cx);
    }

    pub(crate) fn act_delete(&mut self, _a: &Delete, window: &mut Window, cx: &mut Context<Self>) {
        if self.readonly || self.disabled {
            return;
        }
        let range = if self.engine.selected_range.is_empty() {
            self.cursor_offset()..self.next_boundary(self.cursor_offset())
        } else {
            self.engine.selected_range.clone()
        };
        self.replace_range(range, "", window, cx);
    }

    pub(crate) fn act_left(&mut self, _a: &Left, _window: &mut Window, cx: &mut Context<Self>) {
        // Visual left: previous logical grapheme under LTR,
        // next under RTL (paragraph-level; see engine docs).
        let target = if self.engine.selected_range.is_empty() {
            self.visual_left_boundary(self.cursor_offset())
        } else if self.engine.resolved_direction().is_rtl() {
            self.engine.selected_range.end
        } else {
            self.engine.selected_range.start
        };
        self.move_to(target, cx);
    }

    pub(crate) fn act_right(&mut self, _a: &Right, _window: &mut Window, cx: &mut Context<Self>) {
        let target = if self.engine.selected_range.is_empty() {
            self.visual_right_boundary(self.cursor_offset())
        } else if self.engine.resolved_direction().is_rtl() {
            self.engine.selected_range.start
        } else {
            self.engine.selected_range.end
        };
        self.move_to(target, cx);
    }

    pub(crate) fn act_word_left(
        &mut self,
        _a: &WordLeft,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.move_to(self.word_boundaries_prev(self.cursor_offset()), cx);
    }

    pub(crate) fn act_word_right(
        &mut self,
        _a: &WordRight,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.move_to(self.word_boundaries_next(self.cursor_offset()), cx);
    }

    pub(crate) fn act_select_left(
        &mut self,
        _a: &SelectLeft,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.select_to(self.visual_left_boundary(self.cursor_offset()), cx);
    }

    pub(crate) fn act_select_right(
        &mut self,
        _a: &SelectRight,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.select_to(self.visual_right_boundary(self.cursor_offset()), cx);
    }

    pub(crate) fn act_select_word_left(
        &mut self,
        _a: &SelectWordLeft,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.select_to(self.word_boundaries_prev(self.cursor_offset()), cx);
    }

    pub(crate) fn act_select_word_right(
        &mut self,
        _a: &SelectWordRight,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.select_to(self.word_boundaries_next(self.cursor_offset()), cx);
    }

    pub(crate) fn act_select_all(
        &mut self,
        _a: &SelectAll,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.selection_enabled() {
            return;
        }
        self.engine.select_all();
        cx.notify();
    }

    pub(crate) fn act_home(&mut self, _a: &Home, _window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(0, cx);
    }

    pub(crate) fn act_end(&mut self, _a: &End, _window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.engine.content.len(), cx);
    }

    pub(crate) fn act_line_up(&mut self, _a: &LineUp, window: &mut Window, cx: &mut Context<Self>) {
        if !self.multiline {
            self.act_home(&Home, window, cx);
            return;
        }
        let cursor = self.cursor_offset();
        let line_start = self.engine.content[..cursor]
            .rfind('\n')
            .map_or(0, |i| i + 1);
        let previous_end = if line_start == 0 { 0 } else { line_start - 1 };
        let column = self.engine.content[line_start..cursor].chars().count();
        let prev_start = self.engine.content[..previous_end]
            .rfind('\n')
            .map_or(0, |i| i + 1);
        let prev_line = &self.engine.content[prev_start..previous_end];
        let target = prev_start
            + prev_line
                .char_indices()
                .nth(column)
                .map_or(prev_line.len(), |(i, _)| i);
        self.move_to(target, cx);
    }

    pub(crate) fn act_line_down(
        &mut self,
        _a: &LineDown,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.multiline {
            self.move_to(self.engine.content.len(), cx);
            return;
        }
        let cursor = self.cursor_offset();
        let line_start = self.engine.content[..cursor]
            .rfind('\n')
            .map_or(0, |i| i + 1);
        let line_end = self.engine.content[cursor..]
            .find('\n')
            .map_or(self.engine.content.len(), |i| cursor + i);
        let column = self.engine.content[line_start..cursor].chars().count();
        if line_end >= self.engine.content.len() {
            self.move_to(self.engine.content.len(), cx);
            return;
        }
        let next_start = line_end + 1;
        let next_end = self.engine.content[next_start..]
            .find('\n')
            .map_or(self.engine.content.len(), |i| next_start + i);
        let next_line = &self.engine.content[next_start..next_end];
        let target = next_start
            + next_line
                .char_indices()
                .nth(column)
                .map_or(next_line.len(), |(i, _)| i);
        self.move_to(target, cx);
    }

    pub(crate) fn act_enter(&mut self, _a: &Enter, window: &mut Window, cx: &mut Context<Self>) {
        if self.multiline {
            let range = self.engine.selected_range.clone();
            self.replace_range(range, "\n", window, cx);
        } else if let Some(handler) = &self.on_submit {
            let value = self.engine.content.clone();
            handler(&value, window, cx);
        }
    }

    pub(crate) fn act_undo(&mut self, _a: &Undo, window: &mut Window, cx: &mut Context<Self>) {
        self.undo(window, cx);
    }

    pub(crate) fn act_redo(&mut self, _a: &Redo, window: &mut Window, cx: &mut Context<Self>) {
        self.redo(window, cx);
    }

    pub(crate) fn act_paste(&mut self, _a: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        if self.readonly || self.disabled {
            return;
        }
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            let range = self.engine.selected_range.clone();
            let text = if self.multiline {
                text
            } else {
                text.replace(['\n', '\r'], " ")
            };
            self.replace_range(range, &text, window, cx);
        }
    }

    pub(crate) fn act_copy(&mut self, _a: &Copy, _window: &mut Window, cx: &mut Context<Self>) {
        if !self.engine.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.engine.content[self.engine.selected_range.clone()].to_string(),
            ));
        }
    }

    pub(crate) fn act_cut(&mut self, _a: &Cut, window: &mut Window, cx: &mut Context<Self>) {
        if self.readonly || self.disabled || self.engine.selected_range.is_empty() {
            return;
        }
        cx.write_to_clipboard(ClipboardItem::new_string(
            self.engine.content[self.engine.selected_range.clone()].to_string(),
        ));
        let range = self.engine.selected_range.clone();
        self.replace_range(range, "", window, cx);
    }

    pub(crate) fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.disabled {
            return;
        }
        self.focus_handle.focus(window, cx);
        self.is_selecting = true;
        self.reset_blink();
        if event.click_count >= 2 && self.selection_enabled() {
            let at = self.index_for_mouse_position(self.localize_point(window.mouse_position()));
            let word = self.word_range_at(at);
            self.engine.selected_range = word;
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

    pub(crate) fn on_mouse_up(
        &mut self,
        _event: &MouseUpEvent,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) {
        self.is_selecting = false;
    }

    pub(crate) fn on_mouse_move(
        &mut self,
        _event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_selecting && !self.disabled {
            self.select_to(
                self.index_for_mouse_position(self.localize_point(window.mouse_position())),
                cx,
            );
        }
    }

    pub(crate) fn offset_from_utf16(&self, offset: usize) -> usize {
        crate::text_mapping::byte_offset_for_utf16(&self.engine.content, offset)
    }

    pub(crate) fn offset_to_utf16(&self, offset: usize) -> usize {
        crate::text_mapping::utf16_offset_for_byte(&self.engine.content, offset)
    }

    pub(crate) fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    pub(crate) fn range_from_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(range.start)..self.offset_from_utf16(range.end)
    }

    /// Source->rendered index map for the current display
    /// mode (identity, password bullets, or case transform).
    pub(crate) fn index_map(&self) -> crate::text_mapping::TextIndexMap {
        if self.password {
            crate::text_mapping::TextIndexMap::password(&self.engine.content)
        } else if let Some(transform) = self.styles.style.text_transform {
            crate::text_mapping::TextIndexMap::case_transformed(&self.engine.content, transform).1
        } else {
            crate::text_mapping::TextIndexMap::identity(&self.engine.content)
        }
    }

    pub(crate) fn display_offset(&self, byte_offset: usize) -> usize {
        // Byte offset into the *displayed* text (password
        // bullets differ); same values as
        // `index_map().source_to_rendered(..)`, computed
        // allocation-free for the per-frame paint path.
        let end = crate::text_mapping::floor_char_boundary(&self.engine.content, byte_offset);
        if self.password {
            return self.engine.content[..end].chars().count() * '•'.len_utf8();
        }
        if self.styles.style.text_transform.is_some() {
            // Case-transformed display: map through the
            // shared index map (per-char expansion aware).
            return self.index_map().source_to_rendered(end);
        }
        end
    }
}

#[allow(unused_imports)] // grapheme_boundaries re-exported for selectable_text
pub(crate) use crate::text_engine::{grapheme_boundaries, next_word_boundary, prev_word_boundary};
