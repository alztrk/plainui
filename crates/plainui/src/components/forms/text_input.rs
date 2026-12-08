//! Text input: a GPUI entity view with real editing, selection,
//! clipboard, IME, caret blink, undo/redo, and validation styling.
//!
//! Construct it as an entity in the owning view
//! (`cx.new(|cx| TextInputState::new(cx)…)`) and embed the entity as a
//! child element. Call [`bind_keys`] once from the application
//! (`cx.bind_keys(...)` at startup) to register the keyboard bindings
//! for the `"PlainUiTextInput"` key context.
//!
//! Navigation works on **grapheme cluster boundaries** via the
//! `unicode-segmentation` crate (full UAX #29: CRLF pairs, combining
//! marks, variation selectors, emoji modifiers/ZWJ sequences,
//! regional-indicator pairs, Hangul Jamo). Word navigation uses
//! whitespace/punctuation classes, and UTF-16 IME ranges are
//! handled correctly for ordinary text.
// GPUI's `actions!` macro generates undocumented action structs.
#![allow(missing_docs)]

use crate::semantic::SemanticColor;
use crate::style::{Style as PlainStyle, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, TextSize, Weight};
use gpui::{
    AnyView, App, Bounds, ClipboardItem, Context, ElementId, ElementInputHandler, Entity,
    EntityInputHandler, FocusHandle, Focusable, GlobalElementId, Hsla, InspectorElementId,
    InteractiveElement, IntoElement, KeyBinding, LayoutId, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, PaintQuad, ParentElement, Pixels, Point, Render, ScrollHandle,
    ShapedLine, SharedString, StatefulInteractiveElement, Style, Styled, Task, TextRun,
    UTF16Selection, UnderlineStyle, Window, actions, div, point, px, relative, size,
};
use std::ops::Range;
use std::rc::Rc;
use std::time::Duration;

/// Validation state affecting the input border colour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ValidationState {
    /// Neutral styling.
    #[default]
    None,
    /// Invalid value (destructive border).
    Invalid,
    /// Valid value (success border).
    Valid,
}

actions!(
    plainui_text_input,
    [
        Backspace,
        Delete,
        Left,
        Right,
        WordLeft,
        WordRight,
        SelectLeft,
        SelectRight,
        SelectWordLeft,
        SelectWordRight,
        SelectAll,
        Home,
        End,
        LineUp,
        LineDown,
        Enter,
        Undo,
        Redo,
        Paste,
        Cut,
        Copy,
    ]
);

/// Register keyboard bindings for [`TextInputState`] (call once at app
/// startup from an `App` context). Both the text-input and the
/// selectable-text key contexts are bound.
pub fn bind_keys(cx: &mut App) {
    const CONTEXT: Option<&str> = Some("PlainUiTextInput");
    const SELECTABLE_CONTEXT: Option<&str> = Some("PlainUiSelectableText");
    macro_rules! bind {
        ($keystrokes:expr, $action:expr) => {
            cx.bind_keys([
                KeyBinding::new($keystrokes, $action, CONTEXT),
                KeyBinding::new($keystrokes, $action, SELECTABLE_CONTEXT),
            ]);
        };
    }
    bind!("backspace", Backspace);
    bind!("delete", Delete);
    bind!("left", Left);
    bind!("right", Right);
    bind!("ctrl-left", WordLeft);
    bind!("alt-left", WordLeft);
    bind!("ctrl-right", WordRight);
    bind!("alt-right", WordRight);
    bind!("shift-left", SelectLeft);
    bind!("shift-right", SelectRight);
    bind!("ctrl-shift-left", SelectWordLeft);
    bind!("alt-shift-left", SelectWordLeft);
    bind!("ctrl-shift-right", SelectWordRight);
    bind!("alt-shift-right", SelectWordRight);
    bind!("cmd-a", SelectAll);
    bind!("ctrl-a", SelectAll);
    bind!("home", Home);
    bind!("end", End);
    bind!("up", LineUp);
    bind!("down", LineDown);
    bind!("enter", Enter);
    bind!("cmd-z", Undo);
    bind!("ctrl-z", Undo);
    bind!("cmd-shift-z", Redo);
    bind!("ctrl-shift-z", Redo);
    bind!("ctrl-y", Redo);
    bind!("cmd-c", Copy);
    bind!("ctrl-c", Copy);
    bind!("cmd-x", Cut);
    bind!("ctrl-x", Cut);
    bind!("cmd-v", Paste);
    bind!("ctrl-v", Paste);
}

/// One shaped line together with its content byte-range and bounds.
/// Public so custom editable compositions can reuse the same
/// wrapping/shaping path as `TextInputState`.
#[derive(Clone)]
pub struct PaintLine {
    /// Byte range of this line in the shaped text.
    pub range: Range<usize>,
    /// The shaped line.
    pub line: ShapedLine,
    /// Painted bounds (updated per frame).
    pub bounds: Bounds<Pixels>,
}

/// Wrap `text` into shaped lines of at most `max_width` (word-aware),
/// or one line when `multiline` is false. `runs_for` builds the text
/// runs for a byte range of the display text. Public for custom
/// editable compositions.
pub fn wrap_lines<F>(
    window: &mut Window,
    text: &str,
    max_width: Pixels,
    multiline: bool,
    font_size: Pixels,
    mut runs_for: F,
) -> Vec<(Range<usize>, ShapedLine)>
where
    F: FnMut(&str, Range<usize>) -> Vec<TextRun>,
{
    if !multiline {
        let runs = runs_for(text, 0..text.len());
        let line = window.text_system().shape_line(
            SharedString::from(text.to_string()),
            font_size,
            &runs,
            None,
        );
        return vec![(0..text.len(), line)];
    }
    let mut out = Vec::new();
    let mut start = 0_usize;
    let bytes = text.as_bytes();
    loop {
        let logical_end = (start..text.len())
            .find(|&i| bytes[i] == b'\n')
            .unwrap_or(text.len());
        let mut seg_start = start;
        loop {
            let rest = &text[seg_start..logical_end];
            let runs = runs_for(text, seg_start..logical_end);
            let line = window.text_system().shape_line(
                SharedString::from(rest.to_string()),
                font_size,
                &runs,
                None,
            );
            if line.width <= max_width || rest.is_empty() {
                out.push((seg_start..logical_end, line));
                break;
            }
            let fit = line.closest_index_for_x(max_width);
            let mut break_at = seg_start + fit.min(rest.len());
            // Prefer a word boundary at or before the fit point.
            if let Some(space) = text[seg_start..break_at].rfind(char::is_whitespace)
                && space > 0
            {
                break_at = seg_start + space;
            }
            if break_at <= seg_start {
                break_at = seg_start + rest.chars().next().map_or(0, char::len_utf8);
            }
            let runs = runs_for(text, seg_start..break_at);
            let piece = window.text_system().shape_line(
                SharedString::from(text[seg_start..break_at].to_string()),
                font_size,
                &runs,
                None,
            );
            out.push((seg_start..break_at, piece));
            seg_start = break_at;
            // Skip the separating whitespace at the wrap point.
            while seg_start < logical_end && bytes[seg_start] == b' ' {
                seg_start += 1;
            }
            if seg_start >= logical_end {
                break;
            }
        }
        if logical_end >= text.len() {
            break;
        }
        start = logical_end + 1;
    }
    if out.is_empty() {
        let runs = runs_for(text, 0..text.len());
        let line = window.text_system().shape_line(
            SharedString::from(text.to_string()),
            font_size,
            &runs,
            None,
        );
        out.push((0..text.len(), line));
    }
    out
}

/// Value callback receiving the new text after an edit (or on submit).
pub type ValueHandler = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// Reusable text input configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TextInputConfig {
    /// Placeholder text.
    pub placeholder: Option<&'static str>,
    /// Disabled state.
    pub disabled: Option<bool>,
    /// Read-only state.
    pub readonly: Option<bool>,
    /// Password masking.
    pub password: Option<bool>,
    /// Font size token.
    pub font_size: Option<TextSize>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Motion applied to the whole component (config-level).
    pub motion: Option<crate::motion::AnimationConfig>,
    /// Trigger for `motion`.
    pub motion_trigger: crate::motion::AnimationTrigger,
    /// Surface effect applied to the whole component.
    pub effect: Option<crate::effects::EffectConfig>,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<crate::style::Style>,
}

impl TextInputConfig {
    /// Empty configuration (no fields set).
    pub const fn new() -> TextInputConfig {
        TextInputConfig {
            placeholder: None,
            disabled: None,
            readonly: None,
            password: None,
            font_size: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set placeholder.
    #[must_use]
    pub const fn placeholder(mut self, value: &'static str) -> TextInputConfig {
        self.placeholder = Some(value);
        self
    }

    /// Set disabled.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> TextInputConfig {
        self.disabled = Some(value);
        self
    }

    /// Set readonly.
    #[must_use]
    pub const fn readonly(mut self, value: bool) -> TextInputConfig {
        self.readonly = Some(value);
        self
    }

    /// Set password.
    #[must_use]
    pub const fn password(mut self, value: bool) -> TextInputConfig {
        self.password = Some(value);
        self
    }

    /// Set font_size.
    #[must_use]
    pub const fn font_size(mut self, value: TextSize) -> TextInputConfig {
        self.font_size = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> TextInputConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> TextInputConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> TextInputConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub const fn effect(mut self, effect: crate::effects::EffectConfig) -> TextInputConfig {
        self.effect = Some(effect);
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> TextInputConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> TextInputConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(effect);
        }
        self
    }
}
/// Editable text-input entity (single-line `Input` and multi-line
/// `Textarea` are both this type; see the [`Input`]/[`Textarea`] aliases).
#[allow(clippy::struct_excessive_bools)] // independent input mode flags
pub struct TextInputState {
    focus_handle: FocusHandle,
    engine: crate::text_engine::TextEditingEngine,
    placeholder: String,
    last_lines: Vec<PaintLine>,
    last_bounds: Option<Bounds<Pixels>>,
    paint_transform: Option<crate::rendering::Transform2D>,
    is_selecting: bool,
    theme: Option<Theme>,
    font_size: TextSize,
    font_weight: Weight,
    multiline: bool,
    rows: usize,
    password: bool,
    readonly: bool,
    disabled: bool,
    validation: ValidationState,
    focused: bool,
    blink_visible: bool,
    blink_epoch: usize,
    blink_task: Option<Task<()>>,
    on_change: Option<ValueHandler>,
    on_submit: Option<ValueHandler>,
    on_focus: Option<crate::components::focus_watcher::FocusHandler>,
    on_blur: Option<crate::components::focus_watcher::FocusHandler>,
    focus_subscriptions: Vec<gpui::Subscription>,
    focus_registered: bool,
    scroll_handle: ScrollHandle,
    styles: StyleProps,
    leading: Option<AnyView>,
    trailing: Option<AnyView>,
    identity: Option<ElementId>,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    peer_id: Option<String>,
    accessibility: crate::accessibility::AccessibilityInfo,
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
            password: false,
            readonly: false,
            disabled: false,
            validation: ValidationState::None,
            focused: false,
            blink_visible: true,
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
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::TextInput,
            ),
            trailing: None,
            identity: None,
            motion: None,
            effect: None,
            peer_id: None,
        };
        let defaults = crate::config::current().input;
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
        self.styles = self.styles.merge(config.styles);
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
    fn publish_peer(&self, window: &mut Window) {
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
    pub fn focus(&self, window: &mut Window, _cx: &mut App) {
        if !self.disabled {
            self.focus_handle.focus(window);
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
    fn reset_blink(&mut self) {
        self.blink_visible = true;
        self.blink_epoch += 1;
    }

    fn cursor_offset(&self) -> usize {
        self.engine.cursor_offset()
    }

    fn move_to(&mut self, offset: usize, cx: &mut Context<Self>) {
        self.engine.move_to(offset);
        self.reset_blink();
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
        self.reset_blink();
        cx.notify();
    }

    fn previous_boundary(&self, offset: usize) -> usize {
        self.engine.previous_boundary(offset)
    }

    fn next_boundary(&self, offset: usize) -> usize {
        self.engine.next_boundary(offset)
    }

    fn word_boundaries_prev(&self, offset: usize) -> usize {
        self.engine.word_boundaries_prev(offset)
    }

    fn word_boundaries_next(&self, offset: usize) -> usize {
        self.engine.word_boundaries_next(offset)
    }

    fn word_range_at(&self, offset: usize) -> Range<usize> {
        self.engine.word_range_at(offset)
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

    fn replace_range(
        &mut self,
        range: Range<usize>,
        new_text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.readonly || self.disabled {
            return;
        }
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

    fn undo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(value) = self.engine.undo() else {
            return;
        };
        self.publish_peer(window);
        if let Some(handler) = &self.on_change {
            handler(&value, window, cx);
        }
        cx.notify();
    }

    fn redo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(value) = self.engine.redo() else {
            return;
        };
        self.publish_peer(window);
        if let Some(handler) = &self.on_change {
            handler(&value, window, cx);
        }
        cx.notify();
    }

    fn ensure_blink_task(&mut self, cx: &mut Context<Self>) {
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
                let updated = entity.update(cx, |this, cx| {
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
                if updated.is_err() {
                    break;
                }
            }
        }));
    }

    // -- action handlers -------------------------------------------------
    fn act_backspace(&mut self, _a: &Backspace, window: &mut Window, cx: &mut Context<Self>) {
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

    fn act_delete(&mut self, _a: &Delete, window: &mut Window, cx: &mut Context<Self>) {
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

    fn act_left(&mut self, _a: &Left, _window: &mut Window, cx: &mut Context<Self>) {
        let target = if self.engine.selected_range.is_empty() {
            self.previous_boundary(self.cursor_offset())
        } else {
            self.engine.selected_range.start
        };
        self.move_to(target, cx);
    }

    fn act_right(&mut self, _a: &Right, _window: &mut Window, cx: &mut Context<Self>) {
        let target = if self.engine.selected_range.is_empty() {
            self.next_boundary(self.cursor_offset())
        } else {
            self.engine.selected_range.end
        };
        self.move_to(target, cx);
    }

    fn act_word_left(&mut self, _a: &WordLeft, _window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.word_boundaries_prev(self.cursor_offset()), cx);
    }

    fn act_word_right(&mut self, _a: &WordRight, _window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.word_boundaries_next(self.cursor_offset()), cx);
    }

    fn act_select_left(&mut self, _a: &SelectLeft, _window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.previous_boundary(self.cursor_offset()), cx);
    }

    fn act_select_right(&mut self, _a: &SelectRight, _window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.next_boundary(self.cursor_offset()), cx);
    }

    fn act_select_word_left(
        &mut self,
        _a: &SelectWordLeft,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.select_to(self.word_boundaries_prev(self.cursor_offset()), cx);
    }

    fn act_select_word_right(
        &mut self,
        _a: &SelectWordRight,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.select_to(self.word_boundaries_next(self.cursor_offset()), cx);
    }

    fn act_select_all(&mut self, _a: &SelectAll, _window: &mut Window, cx: &mut Context<Self>) {
        if !self.selection_enabled() {
            return;
        }
        self.engine.select_all();
        cx.notify();
    }

    fn act_home(&mut self, _a: &Home, _window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(0, cx);
    }

    fn act_end(&mut self, _a: &End, _window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.engine.content.len(), cx);
    }

    fn act_line_up(&mut self, _a: &LineUp, window: &mut Window, cx: &mut Context<Self>) {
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

    fn act_line_down(&mut self, _a: &LineDown, _window: &mut Window, cx: &mut Context<Self>) {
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

    fn act_enter(&mut self, _a: &Enter, window: &mut Window, cx: &mut Context<Self>) {
        if self.multiline {
            let range = self.engine.selected_range.clone();
            self.replace_range(range, "\n", window, cx);
        } else if let Some(handler) = &self.on_submit {
            let value = self.engine.content.clone();
            handler(&value, window, cx);
        }
    }

    fn act_undo(&mut self, _a: &Undo, window: &mut Window, cx: &mut Context<Self>) {
        self.undo(window, cx);
    }

    fn act_redo(&mut self, _a: &Redo, window: &mut Window, cx: &mut Context<Self>) {
        self.redo(window, cx);
    }

    fn act_paste(&mut self, _a: &Paste, window: &mut Window, cx: &mut Context<Self>) {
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

    fn act_copy(&mut self, _a: &Copy, _window: &mut Window, cx: &mut Context<Self>) {
        if !self.engine.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.engine.content[self.engine.selected_range.clone()].to_string(),
            ));
        }
    }

    fn act_cut(&mut self, _a: &Cut, window: &mut Window, cx: &mut Context<Self>) {
        if self.readonly || self.disabled || self.engine.selected_range.is_empty() {
            return;
        }
        cx.write_to_clipboard(ClipboardItem::new_string(
            self.engine.content[self.engine.selected_range.clone()].to_string(),
        ));
        let range = self.engine.selected_range.clone();
        self.replace_range(range, "", window, cx);
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.disabled {
            return;
        }
        self.focus_handle.focus(window);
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
        if self.is_selecting && !self.disabled {
            self.select_to(
                self.index_for_mouse_position(self.localize_point(window.mouse_position())),
                cx,
            );
        }
    }

    fn offset_from_utf16(&self, offset: usize) -> usize {
        crate::text_mapping::byte_offset_for_utf16(&self.engine.content, offset)
    }

    fn offset_to_utf16(&self, offset: usize) -> usize {
        crate::text_mapping::utf16_offset_for_byte(&self.engine.content, offset)
    }

    fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    fn range_from_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(range.start)..self.offset_from_utf16(range.end)
    }

    /// Source->rendered index map for the current display
    /// mode (identity, password bullets, or case transform).
    fn index_map(&self) -> crate::text_mapping::TextIndexMap {
        if self.password {
            crate::text_mapping::TextIndexMap::password(&self.engine.content)
        } else if let Some(transform) = self.styles.style.text_transform {
            crate::text_mapping::TextIndexMap::case_transformed(&self.engine.content, transform).1
        } else {
            crate::text_mapping::TextIndexMap::identity(&self.engine.content)
        }
    }

    fn display_offset(&self, byte_offset: usize) -> usize {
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

impl Focusable for TextInputState {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl EntityInputHandler for TextInputState {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.range_from_utf16(&range_utf16);
        actual_range.replace(self.range_to_utf16(&range));
        Some(self.engine.content[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(&self.engine.selected_range),
            reversed: self.engine.selection_reversed,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.engine
            .marked_range
            .as_ref()
            .map(|range| self.range_to_utf16(range))
    }

    fn unmark_text(&mut self, _window: &mut Window, _cx: &mut Context<Self>) {
        self.engine.set_marked_range(None);
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range| self.range_from_utf16(range))
            .or_else(|| self.engine.marked_range.clone())
            .unwrap_or_else(|| self.engine.selected_range.clone());
        self.replace_range(range, new_text, window, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range| self.range_from_utf16(range))
            .or_else(|| self.engine.marked_range.clone())
            .unwrap_or_else(|| self.engine.selected_range.clone());
        let start = range.start;
        self.replace_range(range, new_text, window, cx);
        if self.readonly || self.disabled {
            return;
        }
        self.engine.set_marked_range(if new_text.is_empty() {
            None
        } else {
            Some(start..start + new_text.len())
        });
        if let Some(selected) = new_selected_range_utf16 {
            let name_start = start + self.offset_from_utf16(selected.start);
            let name_end = start + self.offset_from_utf16(selected.end);
            self.engine.selected_range = name_start..name_end.max(name_start);
        }
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        _bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let range = self.range_from_utf16(&range_utf16);
        let line = self
            .last_lines
            .iter()
            .find(|line| range.start >= line.range.start && range.start <= line.range.end)?;
        let map = self.index_map();
        let line_rendered_start = map.source_to_rendered(line.range.start);
        let local_start = map
            .source_to_rendered(range.start)
            .saturating_sub(line_rendered_start);
        let local_end = map
            .source_to_rendered(range.end.min(line.range.end))
            .saturating_sub(line_rendered_start)
            .max(local_start);
        let local = Bounds::from_corners(
            point(
                line.bounds.left() + line.line.x_for_index(local_start),
                line.bounds.top(),
            ),
            point(
                line.bounds.left() + line.line.x_for_index(local_end),
                line.bounds.bottom(),
            ),
        );
        // IME plumbing reports this range in window (client) space:
        // forward-map through the captured paint transform so the
        // composition/candidate window anchors at the transformed
        // caret even under scale/rotate/skew ancestors.
        Some(match self.paint_transform {
            Some(forward) if !forward.is_identity() => {
                crate::effects::transformed_bounds(local, forward)
            }
            _ => local,
        })
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        // GPUI hands us window-space points here; localize through
        // the paint transform like the component's own mouse path.
        let point = self.localize_point(point);
        let line = self
            .last_lines
            .iter()
            .find(|line| point.y >= line.bounds.top() && point.y <= line.bounds.bottom())?;
        let local = line.line.index_for_x(point.x - line.bounds.left())?;
        // `local` is a rendered (display) byte index within
        // the line; map rendered -> source -> UTF-16 through
        // the shared index map (password bullets included).
        let map = self.index_map();
        let source = map.rendered_to_source(map.source_to_rendered(line.range.start) + local);
        Some(map.source_to_utf16(source))
    }
}

/// Custom painting element for the input's text/caret/selection.
struct TextPaintElement {
    input: Entity<TextInputState>,
}

struct PaintState {
    lines: Vec<PaintLine>,
    selection_quads: Vec<PaintQuad>,
    cursor_quad: Option<PaintQuad>,
}

impl IntoElement for TextPaintElement {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl gpui::Element for TextPaintElement {
    type RequestLayoutState = ();
    type PrepaintState = PaintState;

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
        let state = self.input.read(cx);
        let mut style = Style::default();
        style.size.width = relative(1.0).into();
        style.size.height = if state.multiline {
            // Content height (last frame's wrapped line count) so the
            // scroll container knows the scrollable extent.
            let est_lines = state.last_lines.len().max(state.rows.max(1));
            (resolve_theme(state.theme.clone())
                .tokens
                .line_height(LineHeight::Normal, state.font_size)
                * est_lines)
                .into()
        } else {
            resolve_theme(state.theme.clone())
                .tokens
                .line_height(LineHeight::Normal, state.font_size)
                .into()
        };
        (window.request_layout(style, [], cx), ())
    }

    #[allow(clippy::too_many_lines)] // shaping + selection/caret geometry in one pass
    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> PaintState {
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
        self.input.update(cx, |state, _cx| {
            state.paint_transform = Some(paint_transform);
        });
        let state = self.input.read(cx);
        let theme = resolve_theme(state.theme.clone());
        let display_text: String = if state.engine.content.is_empty() {
            state.placeholder.clone()
        } else if state.password {
            "•".repeat(state.engine.content.chars().count())
        } else if let Some(transform) = state.styles.style.text_transform {
            transform.apply(&state.engine.content)
        } else {
            state.engine.content.clone()
        };
        let is_placeholder = state.engine.content.is_empty();
        let text_colour: Hsla = if is_placeholder {
            theme.colors.get(SemanticColor::MutedForeground)
        } else if state.disabled {
            theme.colors.get(SemanticColor::DisabledForeground)
        } else {
            theme.colors.get(SemanticColor::InputForeground)
        };
        let base_font = {
            let mut font = window.text_style().font();
            if let Some(family) = &theme.tokens.typography.font_family {
                font.family = family.clone();
            }
            font.weight = state.font_weight.to_gpui();
            font
        };
        let font_size = theme.tokens.font_size(state.font_size);
        let line_height_px = theme
            .tokens
            .line_height(LineHeight::Normal, state.font_size);
        let marked = state
            .engine
            .marked_range
            .clone()
            .filter(|_| !state.password && !is_placeholder);

        let shaped = wrap_lines(
            window,
            &display_text,
            bounds.size.width,
            state.multiline,
            font_size,
            |_text, range| {
                let base = TextRun {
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
                };
                match &marked {
                    Some(marked_range) if !is_placeholder => {
                        let seg_start = range.start;
                        let seg_end = range.end;
                        let overlap_start = marked_range.start.max(seg_start);
                        let overlap_end = marked_range.end.min(seg_end);
                        if overlap_start >= overlap_end {
                            return vec![base];
                        }
                        let mut runs = Vec::new();
                        if overlap_start > seg_start {
                            runs.push(TextRun {
                                len: overlap_start - seg_start,
                                ..base.clone()
                            });
                        }
                        runs.push(TextRun {
                            len: overlap_end - overlap_start,
                            underline: Some(UnderlineStyle {
                                color: Some(text_colour),
                                thickness: px(1.0),
                                wavy: false,
                                line_style: Default::default(),
                            }),
                            ..base.clone()
                        });
                        if overlap_end < seg_end {
                            runs.push(TextRun {
                                len: seg_end - overlap_end,
                                ..base
                            });
                        }
                        runs
                    }
                    _ => vec![base],
                }
            },
        );

        let mut lines = Vec::with_capacity(shaped.len());
        let mut selection_quads = Vec::new();
        let mut cursor_quad = None;
        let selection_colour = theme.colors.get(SemanticColor::Selection);
        let cursor_colour = theme.colors.get(SemanticColor::Primary);
        for (index, (range, line)) in shaped.into_iter().enumerate() {
            let top = bounds.top() + line_height_px * index;
            let line_bounds = Bounds::new(
                point(bounds.left(), top),
                size(bounds.size.width, line_height_px),
            );
            // Selection intersection (content byte space; skipped for placeholder/password display mapping handled via display_offset on the state side for bounds_for_range, painting uses local indices on the display line).
            if !is_placeholder {
                let sel_start = state.engine.selected_range.start.max(range.start);
                let sel_end = state.engine.selected_range.end.min(range.end);
                if sel_start < sel_end {
                    let local_start =
                        state.display_offset(sel_start) - state.display_offset(range.start);
                    let local_end =
                        state.display_offset(sel_end) - state.display_offset(range.start);
                    selection_quads.push(gpui::fill(
                        Bounds::from_corners(
                            point(
                                line_bounds.left() + line.x_for_index(local_start),
                                line_bounds.top(),
                            ),
                            point(
                                line_bounds.left() + line.x_for_index(local_end),
                                line_bounds.bottom(),
                            ),
                        ),
                        selection_colour,
                    ));
                }
            }
            // The caret must render independently of content: an empty
            // (placeholder-showing) input still has a caret at offset 0.
            if state.engine.selected_range.is_empty() {
                let cursor = state.cursor_offset();
                if cursor >= range.start && cursor <= range.end {
                    let local = state.display_offset(cursor) - state.display_offset(range.start);
                    cursor_quad = Some(gpui::fill(
                        Bounds::new(
                            point(
                                line_bounds.left() + line.x_for_index(local),
                                line_bounds.top(),
                            ),
                            size(px(2.0), line_bounds.size.height),
                        ),
                        cursor_colour,
                    ));
                }
            }
            lines.push(PaintLine {
                range: range.clone(),
                line,
                bounds: line_bounds,
            });
        }
        // If content ends with '\n', wrap_lines yields no trailing empty
        // line; the cursor then sits after the last line (acceptable v1).
        PaintState {
            lines,
            selection_quads,
            cursor_quad,
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        prepaint: &mut PaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let (focus_handle, disabled) = {
            let state = self.input.read(cx);
            (state.focus_handle.clone(), state.disabled)
        };
        if !disabled {
            window.handle_input(
                &focus_handle,
                ElementInputHandler::new(bounds, self.input.clone()),
                cx,
            );
        }
        // Paint selection, then text, then caret.
        let selections: Vec<PaintQuad> = prepaint.selection_quads.drain(..).collect();
        for quad in &selections {
            window.paint_quad(quad.clone());
        }
        let focused = self.input.read(cx).focused;
        let blink_visible = self.input.read(cx).blink_visible;
        for line in &prepaint.lines {
            let _ = line
                .line
                .paint(line.bounds.origin, window.line_height(), window, cx);
        }
        if focused
            && blink_visible
            && let Some(cursor) = &prepaint.cursor_quad
        {
            window.paint_quad(cursor.clone());
        }
        self.input.update(cx, |state, _cx| {
            state.last_lines.clone_from(&prepaint.lines);
            state.last_bounds = Some(bounds);
        });
    }
}

impl Render for TextInputState {
    #[allow(clippy::too_many_lines)] // handler wiring for all text actions
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let was_focused = self.focused;
        self.focused = !self.disabled && self.focus_handle.is_focused(window);
        if self.focused {
            if !was_focused {
                self.reset_blink();
            }
            self.ensure_blink_task(cx);
            if !self.focus_registered
                && (self.on_focus.is_some() || self.on_blur.is_some() || self.peer_id.is_some())
            {
                self.focus_registered = true;
                let handle = self.focus_handle.clone();
                let focus_peer = self.peer_id.clone();
                if self.on_focus.is_some() || focus_peer.is_some() {
                    let handler = self.on_focus.clone();
                    let peer = focus_peer.clone();
                    self.focus_subscriptions.push(cx.on_focus(
                        &handle,
                        window,
                        move |_this, window, cx| {
                            if let Some(peer) = &peer {
                                crate::responsive::update_peer_state(window, peer, |peer| {
                                    peer.focused = true;
                                    peer.focus_visible = true;
                                });
                            }
                            if let Some(handler) = &handler {
                                handler(window, cx);
                            }
                        },
                    ));
                }
                if self.on_blur.is_some() || focus_peer.is_some() {
                    let handler = self.on_blur.clone();
                    let peer = focus_peer;
                    self.focus_subscriptions.push(cx.on_blur(
                        &handle,
                        window,
                        move |_this, window, cx| {
                            if let Some(peer) = &peer {
                                crate::responsive::update_peer_state(window, peer, |peer| {
                                    peer.focused = false;
                                    peer.focus_visible = false;
                                });
                            }
                            if let Some(handler) = &handler {
                                handler(window, cx);
                            }
                        },
                    ));
                }
            }
        } else {
            self.blink_task = None;
            self.blink_visible = true;
        }
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let border_colour = match self.validation {
            ValidationState::Invalid => theme.colors.get(SemanticColor::Destructive),
            ValidationState::Valid => theme.colors.get(SemanticColor::Success),
            ValidationState::None => theme.colors.get(SemanticColor::InputBorder),
        };
        let bg = if self.disabled {
            theme.colors.get(SemanticColor::Disabled)
        } else {
            theme.colors.get(SemanticColor::Input)
        };
        let line_height_px = tokens.line_height(LineHeight::Normal, self.font_size);
        if self.multiline && !self.last_lines.is_empty() {
            // Keep the caret inside the viewport on both axes: adjust
            // the scroll offset (positive amount = -offset) when needed.
            let viewport_h = f32::from(line_height_px * self.rows.max(1));
            let viewport_w = f32::from(self.scroll_handle.bounds().size.width);
            let cursor = self.cursor_offset();
            if let Some(index) = self
                .last_lines
                .iter()
                .position(|line| cursor >= line.range.start && cursor <= line.range.end)
            {
                let line_top = f32::from(line_height_px * index);
                let line_h = f32::from(line_height_px);
                let current_y = f32::from(-self.scroll_handle.offset().y);
                let mut desired_y = current_y;
                if line_top < current_y {
                    desired_y = line_top;
                } else if line_top + line_h > current_y + viewport_h {
                    desired_y = line_top + line_h - viewport_h;
                }
                let current_x = f32::from(-self.scroll_handle.offset().x);
                let mut desired_x = current_x;
                if viewport_w > 0.0 {
                    let line = &self.last_lines[index];
                    {
                        let caret_x = f32::from(line.line.x_for_index(cursor - line.range.start));
                        let pad = 4.0;
                        if caret_x < current_x + pad {
                            desired_x = (caret_x - pad).max(0.0);
                        } else if caret_x > current_x + viewport_w - pad {
                            desired_x = caret_x - viewport_w + pad;
                        }
                    }
                }
                if (desired_y - current_y).abs() > 0.01 || (desired_x - current_x).abs() > 0.01 {
                    self.scroll_handle
                        .set_offset(point(px(-desired_x), px(-desired_y)));
                }
            }
        }
        let mut element = div()
            .id(&self.focus_handle)
            .key_context("PlainUiTextInput")
            .flex()
            .bg(bg)
            .border_1()
            .border_color(border_colour)
            .rounded_token(tokens, crate::tokens::Radius::Md)
            .px(tokens.spacing(3.0))
            .py(tokens.spacing(2.0))
            .cursor(if self.disabled {
                gpui::CursorStyle::OperationNotAllowed
            } else {
                gpui::CursorStyle::IBeam
            })
            .text_size(tokens.font_size(self.font_size))
            .text_color(theme.colors.get(SemanticColor::InputForeground));
        if self.multiline {
            element = element
                .h(line_height_px * self.rows.max(1) + tokens.spacing(4.0))
                .overflow_y_scroll()
                .overflow_x_scroll()
                .track_scroll(&self.scroll_handle);
        }
        if !self.disabled {
            element = element.track_focus(&self.focus_handle.clone());
            let ring = theme.colors.get(SemanticColor::FocusRing);
            element = element.focus(move |style| style.border_color(ring));
        }
        element = element
            .on_action(cx.listener(Self::act_backspace))
            .on_action(cx.listener(Self::act_delete))
            .on_action(cx.listener(Self::act_left))
            .on_action(cx.listener(Self::act_right))
            .on_action(cx.listener(Self::act_word_left))
            .on_action(cx.listener(Self::act_word_right))
            .on_action(cx.listener(Self::act_select_left))
            .on_action(cx.listener(Self::act_select_right))
            .on_action(cx.listener(Self::act_select_word_left))
            .on_action(cx.listener(Self::act_select_word_right))
            .on_action(cx.listener(Self::act_select_all))
            .on_action(cx.listener(Self::act_home))
            .on_action(cx.listener(Self::act_end))
            .on_action(cx.listener(Self::act_line_up))
            .on_action(cx.listener(Self::act_line_down))
            .on_action(cx.listener(Self::act_enter))
            .on_action(cx.listener(Self::act_undo))
            .on_action(cx.listener(Self::act_redo))
            .on_action(cx.listener(Self::act_paste))
            .on_action(cx.listener(Self::act_cut))
            .on_action(cx.listener(Self::act_copy))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_move(cx.listener(Self::on_mouse_move));
        let text_element = div()
            .flex_1()
            .min_w(px(0.0))
            .child(TextPaintElement { input: cx.entity() });
        let element = if self.leading.is_some() || self.trailing.is_some() {
            let mut row = element.flex_row().items_center().gap(tokens.spacing(2.0));
            if let Some(leading) = self.leading.clone() {
                row = row.child(div().flex().items_center().justify_center().child(leading));
            }
            row = row.child(text_element);
            if let Some(trailing) = self.trailing.clone() {
                row = row.child(div().flex().items_center().justify_center().child(trailing));
            }
            row
        } else {
            element.child(text_element)
        };
        let input_entity = cx.entity();
        let semantic_entity = cx.entity();
        crate::accessibility::AccessibleElement::with_dynamic(
            crate::motion::wrap_config_motion_effect(
                self.styles
                    .apply_all(element, &theme, self.disabled)
                    .into_any_element(),
                self.identity.as_ref(),
                self.motion,
                self.effect,
                self.theme.clone(),
            ),
            self.accessibility.clone(),
            Some(self.focus_handle.clone()),
            move |info, _window, cx| {
                let state = input_entity.read(cx);
                if state.password {
                    info.value_text = Some("•".repeat(state.engine.content.chars().count()).into());
                    info.text_value = None;
                    info.selection_start = None;
                    info.selection_end = None;
                } else {
                    info.value_text = Some(state.engine.content.clone().into());
                    info.text_value = Some(state.engine.content.clone().into());
                    info.selection_start = Some(state.engine.selected_range.start);
                    info.selection_end = Some(state.engine.selected_range.end);
                }
                info.read_only = state.readonly;
                info.disabled = state.disabled;
            },
        )
        .semantic_action(move |action, _bounds, window, cx| {
            use crate::semantic_actions::{ActionError, SemanticAction};
            let (disabled, readonly) = {
                let state = semantic_entity.read(cx);
                (state.disabled, state.readonly)
            };
            if disabled {
                return Err(ActionError::Disabled);
            }
            match action {
                SemanticAction::SetText(text) => {
                    if readonly {
                        return Err(ActionError::ReadOnly);
                    }
                    semantic_entity.update(cx, |state, cx| {
                        state.replace_text_in_range(None, &text, window, cx);
                    });
                    Ok(())
                }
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
                        state.engine.marked_range = None;
                    });
                    Ok(())
                }
                _ => Err(ActionError::Unsupported),
            }
        })
        .into_any_element()
    }
}

impl TextInputConfig {
    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> TextInputConfig {
        self.custom_variant = Some(style);
        self
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for TextInputConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for TextInputConfig {
    fn merged(self, other: TextInputConfig) -> TextInputConfig {
        TextInputConfig {
            placeholder: other.placeholder.or(self.placeholder),
            disabled: other.disabled.or(self.disabled),
            readonly: other.readonly.or(self.readonly),
            password: other.password.or(self.password),
            font_size: other.font_size.or(self.font_size),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            custom_variant: other.custom_variant.or(self.custom_variant),
            motion: other.motion.or(self.motion),
            motion_trigger: if other.motion.is_some() {
                other.motion_trigger
            } else {
                self.motion_trigger
            },
            effect: other.effect.or(self.effect),
        }
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::float_cmp)]
mod tests {
    use super::*;
    use gpui::{AppContext, ParentElement, TestAppContext, div};

    struct Root {
        input: Entity<TextInputState>,
    }

    impl Render for Root {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div().size_full().p(px(8.0)).child(self.input.clone())
        }
    }

    fn focus_input(input: &Entity<TextInputState>, cx: &mut gpui::VisualTestContext) {
        cx.update(|window, cx| {
            input.update(cx, |state, _cx| {
                state.focus_handle.focus(window);
            });
        });
    }

    #[gpui::test]
    fn typing_backspace_and_undo(cx: &mut TestAppContext) {
        let (root, cx) = cx.add_window_view(|_window, cx| Root {
            input: cx.new(TextInputState::new),
        });
        let input = root.update(cx, |root, _cx| root.input.clone());
        focus_input(&input, cx);
        cx.simulate_keystrokes("hello");
        input.update(cx, |state, _cx| {
            assert_eq!(state.value(), "hello");
        });
        cx.dispatch_action(Backspace);
        input.update(cx, |state, _cx| {
            assert_eq!(state.value(), "hell");
        });
        cx.dispatch_action(Undo);
        input.update(cx, |state, _cx| {
            assert_eq!(state.value(), "hello");
        });
        cx.dispatch_action(Redo);
        input.update(cx, |state, _cx| {
            assert_eq!(state.value(), "hell");
        });
    }

    #[gpui::test]
    fn select_all_and_word_navigation(cx: &mut TestAppContext) {
        let (root, cx) = cx.add_window_view(|_window, cx| Root {
            input: cx.new(|cx| TextInputState::new(cx).initial_value("foo bar baz")),
        });
        let input = root.update(cx, |root, _cx| root.input.clone());
        focus_input(&input, cx);
        cx.dispatch_action(SelectAll);
        input.update(cx, |state, _cx| {
            assert_eq!(state.selected_text(), "foo bar baz");
        });
        cx.dispatch_action(End);
        cx.dispatch_action(WordLeft);
        input.update(cx, |state, _cx| {
            assert_eq!(state.selection_range(), 8..8);
        });
        cx.dispatch_action(SelectWordLeft);
        input.update(cx, |state, _cx| {
            // Editor convention: word-select extends to the previous
            // word start, including the separating space ("bar ").
            assert_eq!(state.selected_text(), "bar ");
        });
    }

    #[gpui::test]
    fn empty_input_paints_caret_and_blinks(cx: &mut TestAppContext) {
        use gpui::Element as _;
        let (root, cx) = cx.add_window_view(|_window, cx| Root {
            input: cx.new(|cx| TextInputState::new(cx).placeholder("Name")),
        });
        let input = root.update(cx, |root, _cx| root.input.clone());
        focus_input(&input, cx);
        cx.run_until_parked();

        // Regression: an empty input must still produce a caret quad
        // (before the fix, the placeholder excluded it entirely).
        let has_caret = cx.update(|window, cx| {
            let mut element = TextPaintElement {
                input: input.clone(),
            };
            let paint_state = element.prepaint(
                None,
                None,
                Bounds::new(point(px(0.0), px(0.0)), size(px(300.0), px(28.0))),
                &mut (),
                window,
                cx,
            );
            paint_state.cursor_quad.is_some()
        });
        assert!(has_caret, "empty focused input must paint a caret");

        // Blink: the focus reset happens before the task spawns, so
        // the first tick (~530ms) toggles the caret off, the next on.
        let visible_now = input.update(cx, |state, _cx| state.blink_visible);
        assert!(visible_now);
        cx.background_executor
            .advance_clock(std::time::Duration::from_millis(600));
        cx.run_until_parked();
        let visible_after = input.update(cx, |state, _cx| state.blink_visible);
        assert!(!visible_after, "caret should blink off after ~0.6s");
        cx.background_executor
            .advance_clock(std::time::Duration::from_millis(600));
        cx.run_until_parked();
        let visible_again = input.update(cx, |state, _cx| state.blink_visible);
        assert!(visible_again, "caret should blink back on");

        // Clearing all text (Ctrl+A + Backspace path via actions) keeps
        // the caret alive on the now-empty input.
        cx.dispatch_action(SelectAll);
        cx.dispatch_action(Backspace);
        let has_caret_after_clear = cx.update(|window, cx| {
            let mut element = TextPaintElement {
                input: input.clone(),
            };
            let paint_state = element.prepaint(
                None,
                None,
                Bounds::new(point(px(0.0), px(0.0)), size(px(300.0), px(28.0))),
                &mut (),
                window,
                cx,
            );
            paint_state.cursor_quad.is_some()
        });
        assert!(
            has_caret_after_clear,
            "caret must remain after deleting all text"
        );
    }

    #[gpui::test]
    fn textarea_scrolls_to_caret_at_end(cx: &mut TestAppContext) {
        let many_lines = (0..20)
            .map(|i| format!("line {i}"))
            .collect::<Vec<_>>()
            .join("\n");
        let (root, cx) = cx.add_window_view(|_window, cx| Root {
            input: cx.new(|cx| TextInputState::multiline(cx, 3).initial_value(many_lines.clone())),
        });
        let input = root.update(cx, |root, _cx| root.input.clone());
        // First frames establish the wrapped line list + content height.
        cx.refresh().expect("first frame");
        cx.run_until_parked();
        cx.refresh().expect("second frame");
        focus_input(&input, cx);
        cx.dispatch_action(End);
        cx.run_until_parked();
        cx.refresh().expect("frame after End");
        cx.run_until_parked();
        cx.refresh().expect("settling frame");
        let offset_y = input.update(cx, |state, _cx| state.scroll_handle.offset().y);
        assert!(
            offset_y < px(0.0),
            "textarea should scroll so the caret line at the end is visible, offset={offset_y:?}"
        );
    }

    #[gpui::test]
    fn readonly_blocks_editing(cx: &mut TestAppContext) {
        let (root, cx) = cx.add_window_view(|_window, cx| Root {
            input: cx.new(|cx| {
                TextInputState::new(cx)
                    .initial_value("fixed")
                    .readonly(true)
            }),
        });
        let input = root.update(cx, |root, _cx| root.input.clone());
        focus_input(&input, cx);
        cx.simulate_keystrokes("x");
        cx.dispatch_action(Backspace);
        input.update(cx, |state, _cx| {
            assert_eq!(state.value(), "fixed");
        });
    }
}
