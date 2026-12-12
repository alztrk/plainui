//! Autocomplete: a free-text input (caller-supplied
//! [`TextInputState`] entity) with a suggestion dropdown filtered
//! by the current query text.
//!
//! API choice (documented): suggestions are plain `String`s — the
//! picked string is both the display text and the `on_select`
//! payload. `(id, label)` pairs were deliberately not added: the
//! entity only ever holds text, so an id would need a parallel
//! value channel the text field cannot represent. Owners needing
//! ids can map the picked string back through their own list.
//!
//! Query reading uses the same mechanism as
//! [`Combobox`](crate::components::forms::combobox::Combobox): a
//! cx-less builder/panel cannot read the entity, so an
//! `EntityTextSync` wrapper element mirrors the entity text into a
//! shared cell during `request_layout`, before the panel builder
//! runs on that frame; keyboard handlers read the entity directly
//! with their `cx`.
//!
//! Keyboard (captured on the trigger row, like `NumberInput`):
//! Down/Up open and move the highlight (wrapping), typing /
//! backspace opens the panel, Escape closes. Enter picks the
//! highlighted suggestion, or the first filtered suggestion when
//! none is explicitly highlighted; with no matches Enter does
//! nothing (the free text simply stays). Picking (click, Enter, or
//! semantic Select) writes the suggestion back into the entity via
//! `set_value`, mirrors it into the optional [`AutocompleteHandle`],
//! fires `on_select`, and closes the panel. Open/highlight state
//! is controlled (owner props) exactly like `Select`.

use super::combobox::{EntityTextSync, write_back};
use super::text_input::TextInputState;
use crate::accessibility::{AccessibilityInfo, SemanticRole};
use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{ControlSize, LineHeight, Radius, ShadowLevel, TextSize, Weight};
use gpui::{
    AnyElement, App, CursorStyle, ElementId, Entity, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, StatefulInteractiveElement, Styled, Window, div,
};
use std::cell::RefCell;
use std::rc::Rc;

/// Select handler receiving the picked suggestion.
pub type AutocompleteSelectHandler = Rc<dyn Fn(String, &mut Window, &mut App) + 'static>;
/// Open-state handler receiving the new open value.
pub type AutocompleteOpenHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;
/// Highlight-change handler receiving the new index *within the
/// currently visible (filtered, truncated) list*.
pub type AutocompleteHighlightHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;
/// Custom suggestion-row content renderer: `(suggestion,
/// visible_index, highlighted)`. Cx-less because the panel builder
/// only receives a `LayerContext`. Replaces the row's text content;
/// the row chrome, click handling and accessibility `Option` node
/// (name = suggestion string) stay.
pub type AutocompleteSuggestionRenderer = Rc<dyn Fn(&str, usize, bool) -> AnyElement + 'static>;

/// Shared uncontrolled text state for [`Autocomplete::uncontrolled`]:
/// mirrors the last picked suggestion (the entity's text remains
/// authoritative for the live query).
#[derive(Debug, Clone)]
pub struct AutocompleteHandle(pub Rc<RefCell<String>>);

impl AutocompleteHandle {
    /// New handle holding `value`.
    #[must_use]
    pub fn new(value: impl Into<String>) -> AutocompleteHandle {
        AutocompleteHandle(Rc::new(RefCell::new(value.into())))
    }

    /// Current text.
    #[must_use]
    pub fn get(&self) -> String {
        self.0.borrow().clone()
    }

    /// Set the text.
    pub fn set(&self, value: impl Into<String>) {
        *self.0.borrow_mut() = value.into();
    }
}

impl Default for AutocompleteHandle {
    fn default() -> AutocompleteHandle {
        AutocompleteHandle::new(String::new())
    }
}

/// Reusable autocomplete defaults (static data only).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AutocompleteConfig {
    /// Disabled state.
    pub disabled: Option<bool>,
    /// Maximum visible suggestions (`0` = none).
    pub max_visible: Option<usize>,
    /// Placeholder shown by the panel when nothing matches.
    pub empty_text: Option<&'static str>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Motion applied to the whole component (config-level).
    pub motion: Option<crate::motion::AnimationConfig>,
    /// Trigger for `motion`.
    pub motion_trigger: crate::motion::AnimationTrigger,
    /// Surface effect applied to the whole component.
    pub effect: Option<Box<crate::effects::EffectConfig>>,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
}

impl AutocompleteConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> AutocompleteConfig {
        AutocompleteConfig {
            disabled: None,
            max_visible: None,
            empty_text: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set disabled.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> AutocompleteConfig {
        self.disabled = Some(value);
        self
    }

    /// Set maximum visible suggestions.
    #[must_use]
    pub const fn max_visible(mut self, value: usize) -> AutocompleteConfig {
        self.max_visible = Some(value);
        self
    }

    /// Set the empty-panel text.
    #[must_use]
    pub const fn empty_text(mut self, value: &'static str) -> AutocompleteConfig {
        self.empty_text = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> AutocompleteConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> AutocompleteConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> AutocompleteConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> AutocompleteConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> AutocompleteConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> AutocompleteConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for AutocompleteConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for AutocompleteConfig {
    fn merged(self, other: AutocompleteConfig) -> AutocompleteConfig {
        AutocompleteConfig {
            disabled: other.disabled.or(self.disabled),
            max_visible: other.max_visible.or(self.max_visible),
            empty_text: other.empty_text.or(self.empty_text),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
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

/// Visible suggestions for `query`: case-insensitive contains
/// (empty query matches all), truncated to `max_visible` when set.
fn visible_suggestions(
    suggestions: &[String],
    query: &str,
    max_visible: Option<usize>,
) -> Vec<String> {
    let needle = query.to_lowercase();
    let mut visible: Vec<String> = suggestions
        .iter()
        .filter(|label| needle.is_empty() || label.to_lowercase().contains(&needle))
        .cloned()
        .collect();
    if let Some(max) = max_visible {
        visible.truncate(max);
    }
    visible
}

/// Free-text input with a filtered suggestion dropdown.
pub struct Autocomplete {
    id: ElementId,
    theme: Option<Theme>,
    handle: Option<AutocompleteHandle>,
    input: Entity<TextInputState>,
    suggestions: Vec<String>,
    open: bool,
    disabled: bool,
    max_visible: Option<usize>,
    empty_text: gpui::SharedString,
    highlighted: Option<usize>,
    on_select: Option<AutocompleteSelectHandler>,
    on_open_change: Option<AutocompleteOpenHandler>,
    on_highlight_change: Option<AutocompleteHighlightHandler>,
    styles: StyleProps,
    accessibility: AccessibilityInfo,
    overlay: crate::overlay::OverlayConfig,
    dismiss: crate::overlay::DismissConfig,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    leading_slot: Option<AnyElement>,
    trailing_slot: Option<AnyElement>,
    item_renderer: Option<AutocompleteSuggestionRenderer>,
}

impl std::fmt::Debug for Autocomplete {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Autocomplete")
            .field("suggestions", &self.suggestions.len())
            .field("open", &self.open)
            .field("disabled", &self.disabled)
            .field("max_visible", &self.max_visible)
            .finish_non_exhaustive()
    }
}

impl Autocomplete {
    /// New autocomplete over the owner-created text entity `input`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, input: Entity<TextInputState>) -> Autocomplete {
        (Autocomplete {
            id: id.into(),
            theme: None,
            handle: None,
            input,
            suggestions: Vec::new(),
            open: false,
            disabled: false,
            max_visible: None,
            empty_text: "No suggestions".into(),
            highlighted: None,
            on_select: None,
            on_open_change: None,
            on_highlight_change: None,
            styles: StyleProps::default(),
            accessibility: AccessibilityInfo::for_role(SemanticRole::ComboBox),
            overlay: crate::overlay::OverlayConfig::new()
                .preferred(crate::overlay::OverlayPlacement::BottomStart)
                .gap_px(4.0),
            dismiss: crate::overlay::DismissConfig::new(),
            motion: None,
            effect: None,
            leading_slot: None,
            trailing_slot: None,
            item_renderer: None,
        })
        .config((*crate::config::current().autocomplete).clone())
    }

    /// Uncontrolled variant backed by an [`AutocompleteHandle`]:
    /// picks write through the handle (and still fire `on_select`
    /// when set). The entity's text stays authoritative for the
    /// query; seed the entity with `initial_value(..)` to match.
    #[must_use]
    pub fn uncontrolled(
        id: impl Into<ElementId>,
        handle: AutocompleteHandle,
        input: Entity<TextInputState>,
    ) -> Autocomplete {
        let mut auto = Autocomplete::new(id, input);
        auto.handle = Some(handle);
        auto
    }

    /// Apply a reusable [`AutocompleteConfig`]: only set fields are
    /// applied; later builders override the config. Constructors
    /// auto-apply the active global/scoped config (precedence:
    /// built-in defaults → global/scoped config → explicit
    /// `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: AutocompleteConfig) -> Autocomplete {
        if let Some(v) = config.disabled {
            self.disabled = v;
        }
        if let Some(v) = config.max_visible {
            self.max_visible = Some(v);
        }
        if let Some(v) = config.empty_text {
            self.empty_text = v.into();
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(motion) = config.motion {
            self.motion = Some((motion, config.motion_trigger));
        }
        if let Some(effect) = config.effect {
            self.effect = Some(*effect);
        }
        self
    }

    /// Leading slot element (before the text entity in the trigger row).
    #[must_use]
    pub fn leading(mut self, element: impl IntoElement) -> Autocomplete {
        self.leading_slot = Some(element.into_any_element());
        self
    }

    /// Trailing slot element (after the text entity, before the chevron).
    #[must_use]
    pub fn trailing(mut self, element: impl IntoElement) -> Autocomplete {
        self.trailing_slot = Some(element.into_any_element());
        self
    }

    /// Custom suggestion-row content renderer
    /// (see [`AutocompleteSuggestionRenderer`]).
    #[must_use]
    pub fn item_renderer(
        mut self,
        renderer: impl Fn(&str, usize, bool) -> AnyElement + 'static,
    ) -> Autocomplete {
        self.item_renderer = Some(Rc::new(renderer));
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Autocomplete {
        self.theme = Some(theme);
        self
    }

    /// Reusable style overrides (applied to the trigger row).
    #[must_use]
    pub fn style(mut self, style: Style) -> Autocomplete {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> Autocomplete {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> Autocomplete {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Disabled-state style overrides.
    #[must_use]
    pub fn disabled_style(mut self, style: Style) -> Autocomplete {
        self.styles.disabled = self.styles.disabled.merge(style);
        self
    }

    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> Autocomplete {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Autocomplete {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> Autocomplete {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Add one suggestion.
    #[must_use]
    pub fn suggestion(mut self, suggestion: impl Into<String>) -> Autocomplete {
        self.suggestions.push(suggestion.into());
        self
    }

    /// Replace the suggestion list.
    #[must_use]
    pub fn suggestions(mut self, suggestions: impl IntoIterator<Item = String>) -> Autocomplete {
        self.suggestions = suggestions.into_iter().collect();
        self
    }

    /// Controlled open state.
    #[must_use]
    pub fn open(mut self, open: bool) -> Autocomplete {
        self.open = open;
        self
    }

    /// Disabled state (keyboard/chevron activation inert; disable
    /// the entity itself via its own `disabled(..)` for full
    /// inertness).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Autocomplete {
        self.disabled = disabled;
        self
    }

    /// Maximum number of suggestions shown in the panel (all
    /// filtered matches when unset).
    #[must_use]
    pub fn max_visible(mut self, max: usize) -> Autocomplete {
        self.max_visible = Some(max);
        self
    }

    /// Text shown in the panel when no suggestion matches.
    #[must_use]
    pub fn empty_text(mut self, text: impl Into<gpui::SharedString>) -> Autocomplete {
        self.empty_text = text.into();
        self
    }

    /// Controlled keyboard highlight index within the visible
    /// list (`None` = first visible suggestion).
    #[must_use]
    pub fn highlighted(mut self, highlighted: Option<usize>) -> Autocomplete {
        self.highlighted = highlighted;
        self
    }

    /// Pick handler receiving the selected suggestion.
    #[must_use]
    pub fn on_select(
        mut self,
        handler: impl Fn(String, &mut Window, &mut App) + 'static,
    ) -> Autocomplete {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Open-state handler (controlled `open`).
    #[must_use]
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Autocomplete {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Highlight-change handler (keyboard navigation).
    #[must_use]
    pub fn on_highlight_change(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Autocomplete {
        self.on_highlight_change = Some(Rc::new(handler));
        self
    }

    /// Popup placement/collision configuration.
    #[must_use]
    pub fn overlay(mut self, overlay: crate::overlay::OverlayConfig) -> Autocomplete {
        self.overlay = overlay;
        self
    }

    /// Preferred popup placement.
    #[must_use]
    pub fn placement(mut self, placement: crate::overlay::OverlayPlacement) -> Autocomplete {
        self.overlay = self.overlay.preferred(placement);
        self
    }

    /// Popup dismissal behaviour.
    #[must_use]
    pub fn dismiss(mut self, dismiss: crate::overlay::DismissConfig) -> Autocomplete {
        self.dismiss = dismiss;
        self
    }
}

impl IntoElement for Autocomplete {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // trigger + panel assembly in one pass
    fn into_element(mut self) -> AnyElement {
        // Uncontrolled: picks write through the handle (before the
        // user handler).
        if let Some(handle) = &self.handle {
            let original = self.on_select.take();
            let handle = handle.clone();
            self.on_select = Some(Rc::new(move |value, window, cx| {
                handle.set(value.clone());
                if let Some(handler) = &original {
                    handler(value, window, cx);
                }
            }));
        }
        let mut a11y_info = self.accessibility.clone();
        a11y_info.expanded = Some(self.open);
        a11y_info.disabled = self.disabled;
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let colors = &theme.colors;
        let comp_theme = self.theme.clone();
        let input = self.input.clone();
        let mirror: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
        let open = self.open;
        let disabled = self.disabled;
        let comp_id = self.id.clone();
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let leading_el = self
            .leading_slot
            .take()
            .map(|slot| div().flex().items_center().child(slot).into_any_element());
        let trailing_el = self
            .trailing_slot
            .take()
            .map(|slot| div().flex().items_center().child(slot).into_any_element());

        // --- Trigger row: text entity + chevron toggle. ---
        let suggestions_snapshot = self.suggestions.clone();
        let max_visible = self.max_visible;
        let highlighted_now = self.highlighted;
        let on_select_key = self.on_select.clone();
        let on_open_key = self.on_open_change.clone();
        let on_highlight_key = self.on_highlight_change.clone();
        let mirror_key = mirror.clone();
        let input_key = input.clone();
        let mut trigger_row = div()
            .id(self.id.clone())
            .w_full()
            .min_w(tokens.control_height(ControlSize::Md) * 4.0)
            .flex()
            .flex_row()
            .items_center()
            .gap(tokens.spacing(2.0))
            .capture_key_down(move |event: &KeyDownEvent, window, cx| {
                if disabled {
                    return;
                }
                let query = input_key.read(cx).value().to_string();
                let visible = visible_suggestions(&suggestions_snapshot, &query, max_visible);
                let request_open = |window: &mut Window, cx: &mut App| {
                    if !open && let Some(handler) = &on_open_key {
                        handler(true, window, cx);
                    }
                };
                match event.keystroke.key.as_str() {
                    "down" | "up" => {
                        cx.stop_propagation();
                        if visible.is_empty() {
                            request_open(window, cx);
                            return;
                        }
                        let current = highlighted_now
                            .filter(|index| *index < visible.len())
                            .unwrap_or(0);
                        let next = if event.keystroke.key.as_str() == "down" {
                            (current + 1) % visible.len()
                        } else {
                            (current + visible.len() - 1) % visible.len()
                        };
                        if let Some(handler) = &on_highlight_key {
                            handler(next, window, cx);
                        }
                        request_open(window, cx);
                    }
                    "escape" => {
                        if open {
                            cx.stop_propagation();
                            if let Some(handler) = &on_open_key {
                                handler(false, window, cx);
                            }
                        }
                    }
                    "enter" => {
                        let picked = highlighted_now
                            .and_then(|index| visible.get(index))
                            .or_else(|| visible.first())
                            .cloned();
                        if let Some(picked) = picked {
                            write_back(&input_key, &picked, cx);
                            (*mirror_key.borrow_mut()).clone_from(&picked);
                            if let Some(handler) = &on_select_key {
                                handler(picked, window, cx);
                            }
                            if let Some(handler) = &on_open_key {
                                handler(false, window, cx);
                            }
                            cx.stop_propagation();
                        }
                    }
                    key if key.chars().count() == 1 || key == "backspace" || key == "space" => {
                        request_open(window, cx);
                    }
                    _ => {}
                }
            })
            .children(leading_el)
            .child(div().flex_1().child(input.clone()))
            .children(trailing_el);
        let on_open_toggle = self.on_open_change.clone();
        let chevron_open = open;
        trigger_row = trigger_row.child(
            div()
                .id((self.id.clone(), "toggle"))
                .cursor(if disabled {
                    CursorStyle::OperationNotAllowed
                } else {
                    CursorStyle::PointingHand
                })
                .child(
                    div()
                        .typography_token(tokens, TextSize::Sm, Weight::Normal, LineHeight::Snug)
                        .text_color(colors.get(SemanticColor::MutedForeground))
                        .child(if chevron_open {
                            crate::icons::Icon::semantic(crate::icons::SemanticIcon::ChevronUp)
                                .size(f32::from(tokens.icon_size(crate::tokens::IconSize::Sm)))
                                .into_any_element()
                        } else {
                            crate::icons::Icon::semantic(crate::icons::SemanticIcon::ChevronDown)
                                .size(f32::from(tokens.icon_size(crate::tokens::IconSize::Sm)))
                                .into_any_element()
                        }),
                )
                .on_click(move |_event, window, cx| {
                    if disabled {
                        return;
                    }
                    if let Some(handler) = &on_open_toggle {
                        handler(!chevron_open, window, cx);
                    }
                }),
        );
        let trigger = self.styles.apply_all(trigger_row, &theme, disabled);

        // --- Panel (builder is cx-less: reads the mirror cell). ---
        let suggestions_cell = RefCell::new(std::mem::take(&mut self.suggestions));
        let highlight_prop = self.highlighted;
        let select_id = self.id.clone();
        let empty_text = self.empty_text.clone();
        let on_select_row = self.on_select.clone();
        let item_renderer = self.item_renderer.clone();
        let input_row = input.clone();
        let mirror_row = mirror.clone();
        let builder: crate::components::overlay_layer::OverlayContentBuilder = Rc::new(
            move |ctx: &crate::components::overlay_layer::LayerContext| {
                let theme = &ctx.theme;
                let tokens = &theme.tokens;
                let colors = &theme.colors;
                let query = mirror_row.borrow().clone();
                let suggestions = suggestions_cell.borrow();
                let visible = visible_suggestions(&suggestions, &query, max_visible);
                let effective = highlight_prop
                    .filter(|index| *index < visible.len())
                    .unwrap_or(0);
                let mut panel = div()
                    .id((select_id.clone(), "panel"))
                    .flex()
                    .flex_col()
                    .w(ctx
                        .trigger_width
                        .unwrap_or_else(|| tokens.control_height(ControlSize::Md) * 4.0))
                    .max_h(tokens.spacing(64.0))
                    .overflow_y_scroll()
                    .rounded_token(tokens, Radius::Md)
                    .border_1()
                    .border_color(colors.get(SemanticColor::Border))
                    .bg(colors.get(SemanticColor::SurfaceElevated))
                    .shadow_theme(theme, ShadowLevel::Lg)
                    .p(tokens.spacing(1.0));
                if visible.is_empty() {
                    panel = panel.child(
                        div()
                            .px(tokens.spacing(2.0))
                            .py(tokens.spacing(1.5))
                            .typography_token(
                                tokens,
                                TextSize::Base,
                                Weight::Normal,
                                LineHeight::Snug,
                            )
                            .text_theme(theme, SemanticColor::MutedForeground)
                            .child(empty_text.clone()),
                    );
                }
                for (index, suggestion) in visible.iter().enumerate() {
                    let is_highlighted = index == effective;
                    let mut row = div()
                        .id((select_id.clone(), index.to_string()))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(tokens.spacing(2.0))
                        .px(tokens.spacing(2.0))
                        .py(tokens.spacing(1.5))
                        .rounded_token(tokens, Radius::Sm)
                        .typography_token(tokens, TextSize::Base, Weight::Normal, LineHeight::Snug)
                        .text_theme(theme, SemanticColor::SurfaceElevatedForeground)
                        .cursor(CursorStyle::PointingHand);
                    row = match &item_renderer {
                        Some(renderer) => row.child(div().flex_1().child(renderer(
                            suggestion,
                            index,
                            is_highlighted,
                        ))),
                        None => {
                            row.child(div().child(gpui::SharedString::from(suggestion.clone())))
                        }
                    };
                    if is_highlighted {
                        row = row.bg(colors.get(SemanticColor::Muted));
                    }
                    {
                        let picked = suggestion.clone();
                        let handler = on_select_row.clone();
                        let actions = ctx.actions.clone();
                        let pick_input = input_row.clone();
                        let pick_mirror = mirror_row.clone();
                        row = row
                            .on_click(move |_event, window, cx| {
                                write_back(&pick_input, &picked, cx);
                                (*pick_mirror.borrow_mut()).clone_from(&picked);
                                if let Some(handler) = &handler {
                                    handler(picked.clone(), window, cx);
                                }
                                // actions.close also forwards to
                                // on_open_change via the layer.
                                actions.close(
                                    window,
                                    cx,
                                    crate::overlay::DismissReason::ActionSelected,
                                );
                            })
                            .hover(|style| style.bg(colors.get(SemanticColor::Muted)));
                    }
                    let mut option_info = AccessibilityInfo::for_role(SemanticRole::Option);
                    option_info.name = Some(suggestion.clone().into());
                    let option_handler: crate::semantic_actions::SemanticActionHandler = {
                        let handler = on_select_row.clone();
                        let picked = suggestion.clone();
                        let actions = ctx.actions.clone();
                        let pick_input = input_row.clone();
                        let pick_mirror = mirror_row.clone();
                        Rc::new(move |action, _bounds, window, cx| {
                            use crate::semantic_actions::SemanticAction;
                            match action {
                                SemanticAction::Select | SemanticAction::Invoke => {}
                                _ => {
                                    return Err(crate::semantic_actions::ActionError::Unsupported);
                                }
                            }
                            write_back(&pick_input, &picked, cx);
                            (*pick_mirror.borrow_mut()).clone_from(&picked);
                            let Some(handler) = &handler else {
                                return Err(crate::semantic_actions::ActionError::Unsupported);
                            };
                            handler(picked.clone(), window, cx);
                            actions.close(
                                window,
                                cx,
                                crate::overlay::DismissReason::ActionSelected,
                            );
                            Ok(())
                        })
                    };
                    panel = panel.child(crate::accessibility::wrap_accessible_with_actions(
                        row.into_any_element(),
                        option_info,
                        None,
                        option_handler,
                    ));
                }
                let mut element = panel.into_any_element();
                if ctx.opacity < 0.999 {
                    element = div().opacity(ctx.opacity).child(element).into_any_element();
                }
                element
            },
        );
        let mut overlay_cfg = self.overlay;
        let mut dismiss_cfg = self.dismiss;
        crate::config::current()
            .overlay_defaults
            .apply(&mut overlay_cfg, &mut dismiss_cfg);
        let on_open_for_layer = self.on_open_change.clone();
        let on_open_layer: crate::components::overlay_layer::OpenChangeHandler =
            Rc::new(move |open_now, _reason, window, cx| {
                if let Some(handler) = &on_open_for_layer {
                    handler(open_now, window, cx);
                }
            });
        let layer = crate::components::overlay_layer::AnchoredLayer::new(
            trigger.into_any_element(),
            builder,
            overlay_cfg,
            dismiss_cfg,
            crate::overlay::OverlayKind::Menu,
            crate::components::overlay_layer::LayerMode::Anchored,
        )
        .controlled(Some(open), Some(on_open_layer))
        .trigger_mode(crate::components::overlay_layer::TriggerMode::Programmatic)
        .id_hint(Some(self.id.clone()))
        .theme(comp_theme.clone())
        .stack_name("autocomplete")
        .exit_duration(
            motion_cfg
                .and_then(|(config, _trigger)| config.total_duration())
                .unwrap_or(std::time::Duration::from_millis(100)),
        );
        let synced = EntityTextSync::new(
            layer.into_any_element(),
            input,
            mirror,
            Some(self.id.clone()),
        )
        .into_any_element();
        let semantic_handler: crate::semantic_actions::SemanticActionHandler = {
            let handler = self.on_open_change.clone();
            let trigger_behavior =
                crate::interaction::OverlayTriggerBehavior::controlled(open).disabled(disabled);
            Rc::new(move |action, _bounds, window, cx| {
                let Some(handler) = &handler else {
                    return Err(crate::semantic_actions::ActionError::Unsupported);
                };
                let mut behavior = trigger_behavior;
                let next = behavior.handle_action(action)?;
                handler(next, window, cx);
                Ok(())
            })
        };
        crate::accessibility::wrap_accessible_with_actions(
            crate::motion::wrap_config_motion_effect(
                synced,
                Some(&comp_id),
                motion_cfg,
                effect_cfg,
                comp_theme,
            ),
            a11y_info,
            None,
            semantic_handler,
        )
    }
}
