//! Tabs: controlled active-tab selection with keyboard navigation,
//! or uncontrolled via a shared [`TabsHandle`].

use crate::responsive::{
    ResponsiveCondition, TextLayoutDirection, resolve_layout_direction_for_texts,
    wrap_responsive_rules,
};
use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::text_engine::ParagraphDirection;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};
use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, ElementId, FocusHandle, Hsla, InteractiveElement,
    IntoElement, KeyDownEvent, ParentElement, StatefulInteractiveElement, Styled, Window, div,
};
use std::rc::Rc;

/// Tab change handler receiving the new index.
pub type TabChangeHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

/// Shared uncontrolled state for [`Tabs::uncontrolled`]: clone the
/// handle into the component each render; selection changes mutate
/// the cell (and still fire `on_change`, through which bound views
/// are notified — the same contract as `SwitchHandle` /
/// `CheckboxHandle`).
///
/// ```rust
/// use plainui::prelude::*;
/// let handle = TabsHandle::new(0);
/// let tabs = Tabs::uncontrolled(handle.clone()).tab("first", "First");
/// assert_eq!(handle.get(), 0);
/// ```
#[derive(Clone, Debug)]
pub struct TabsHandle(pub Rc<std::cell::Cell<usize>>);

impl TabsHandle {
    /// New handle with initial selected index (clamped when rendered).
    #[must_use]
    pub fn new(selected: usize) -> TabsHandle {
        TabsHandle(Rc::new(std::cell::Cell::new(selected)))
    }

    /// Current selected index.
    #[must_use]
    pub fn get(&self) -> usize {
        self.0.get()
    }

    /// Set selected index.
    pub fn set(&self, selected: usize) {
        self.0.set(selected);
    }
}

/// Structural variant: tab list orientation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TabsOrientation {
    /// Tabs across the top (default).
    #[default]
    Horizontal,
    /// Tabs down the side; panel sits beside the list.
    Vertical,
}

/// Tab list style.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum TabsVariant {
    /// Underline-style tabs with a bottom border track.
    #[default]
    Underline,
    /// Pill segmented control.
    Segmented,
}

/// Reusable tabs configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Debug, Default, PartialEq)]
/// Controlled tabs: header row + caller-provided panel content.
pub struct TabsConfig {
    /// Visual variant.
    pub variant: Option<TabsVariant>,
    /// Custom variant style payload.
    pub custom_variant: Option<Style>,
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
    /// Requested writing direction (`None` keeps the builder's).
    pub direction: Option<ParagraphDirection>,
}

impl TabsConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> TabsConfig {
        TabsConfig {
            variant: None,
            custom_variant: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
            direction: None,
        }
    }

    /// Set requested writing direction.
    #[must_use]
    pub const fn direction(mut self, value: ParagraphDirection) -> TabsConfig {
        self.direction = Some(value);
        self
    }

    /// Set variant.
    #[must_use]
    pub const fn variant(mut self, value: TabsVariant) -> TabsConfig {
        self.variant = Some(value);
        self
    }

    /// Set custom_variant.
    #[must_use]
    pub const fn custom_variant(mut self, value: Style) -> TabsConfig {
        self.custom_variant = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> TabsConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(mut self, config: crate::motion::AnimationConfig) -> TabsConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(mut self, config: crate::motion::AnimationConfig) -> TabsConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> TabsConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> TabsConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> TabsConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}
/// Controlled tabs: header row + caller-provided panel content.
pub struct Tabs {
    theme: Option<Theme>,
    variant: TabsVariant,
    entries: Vec<(ElementId, gpui::SharedString)>,
    selected: usize,
    panel: Option<AnyElement>,
    disabled: bool,
    focus_handle: Option<FocusHandle>,
    on_change: Option<TabChangeHandler>,
    handle: Option<TabsHandle>,
    styles: StyleProps,
    custom_variant_style: Option<Style>,
    identity: Option<ElementId>,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    peer_id: Option<String>,
    orientation: TabsOrientation,
    wrap_navigation: bool,
    typeahead_enabled: bool,
    accessibility: crate::accessibility::AccessibilityInfo,
    direction: ParagraphDirection,
    responsive_rules: Vec<(ResponsiveCondition, Style)>,
}

impl std::fmt::Debug for Tabs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Tabs")
            .field("tabs", &self.entries.len())
            .field("selected", &self.selected)
            .field("uncontrolled", &self.handle.is_some())
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl Tabs {
    /// New tab set at `selected` index (clamped when rendered).
    #[must_use]
    pub fn new(selected: usize) -> Tabs {
        let mut tabs = Tabs {
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::TabList,
            ),
            custom_variant_style: None,
            theme: None,
            variant: TabsVariant::Underline,
            entries: Vec::new(),
            selected,
            panel: None,
            disabled: false,
            focus_handle: None,
            on_change: None,
            handle: None,
            identity: None,
            motion: None,
            effect: None,
            peer_id: None,
            orientation: TabsOrientation::Horizontal,
            wrap_navigation: true,
            typeahead_enabled: true,
            direction: ParagraphDirection::Auto,
            responsive_rules: Vec::new(),
        };
        let defaults = crate::config::current().tabs.clone();
        if let Some(variant) = defaults.variant {
            tabs.variant = variant;
        }
        if let Some(style) = defaults.custom_variant {
            tabs.custom_variant_style = Some(style);
        }
        if let Some(motion) = defaults.motion {
            tabs.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            tabs.effect = Some(*effect);
        }
        tabs
    }

    /// Uncontrolled tab set backed by a shared [`TabsHandle`]: the
    /// effective selection is read from the handle each render, and
    /// click/keyboard/semantic selection writes through it (and
    /// still fires `on_change` when set). Element identity for
    /// motion/effect is set with `.id(..)`, as for `Tabs::new`.
    #[must_use]
    pub fn uncontrolled(handle: TabsHandle) -> Tabs {
        Tabs {
            handle: Some(handle),
            ..Tabs::new(0)
        }
    }

    /// Reusable style overrides (merged over the component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> Tabs {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> Tabs {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> Tabs {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> Tabs {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> Tabs {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> Tabs {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> Tabs {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> Tabs {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Apply a reusable [`TabsConfig`]: only set fields are applied;
    /// later builders override the config.
    #[must_use]
    pub fn config(mut self, config: TabsConfig) -> Tabs {
        if let Some(v) = config.variant {
            self.variant = v;
        }
        if let Some(v) = config.custom_variant {
            self.custom_variant_style = Some(v);
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(motion) = config.motion {
            self.motion = Some((motion, config.motion_trigger));
        }
        if let Some(effect) = config.effect {
            self.effect = Some(*effect);
        }
        if let Some(direction) = config.direction {
            self.direction = direction;
        }
        self
    }

    /// Custom variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub fn custom_variant(mut self, style: Style) -> Tabs {
        self.custom_variant_style = Some(style);
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Tabs {
        self.theme = Some(theme);
        self
    }
    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(mut self, config: crate::accessibility::AccessibilityConfig) -> Tabs {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text and tooltip).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Tabs {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(mut self, description: impl Into<gpui::SharedString>) -> Tabs {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> Tabs {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }

    /// Explicit element identity for config-level motion/effect
    /// state (defaults to structural (positional) identity; set this when several instances of
    /// this component carry motion/effect).
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Tabs {
        self.identity = Some(id.into());
        self
    }
    /// Stable list key for config-level motion/effect identity
    /// (alias of `.id(..)`; prefer keys in dynamic lists so
    /// identity survives reordering).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> Tabs {
        self.identity = Some(key.into());
        self
    }

    /// Visual variant.
    #[must_use]
    pub fn variant(mut self, variant: TabsVariant) -> Tabs {
        self.variant = variant;
        self
    }

    /// Add a tab. `id` must be unique among interactive siblings.
    #[must_use]
    pub fn tab(mut self, id: impl Into<ElementId>, label: impl Into<gpui::SharedString>) -> Tabs {
        self.entries.push((id.into(), label.into()));
        self
    }

    /// Panel content for the selected tab (caller switches content by
    /// rendering different children per index).
    #[must_use]
    pub fn panel(mut self, panel: impl IntoElement) -> Tabs {
        self.panel = Some(panel.into_any_element());
        self
    }

    /// Structural variant: horizontal (top) or vertical (side).
    #[must_use]
    pub fn orientation(mut self, orientation: TabsOrientation) -> Tabs {
        self.orientation = orientation;
        self
    }

    /// Requested writing direction (default `Auto`).
    ///
    /// Resolution (see `crate::responsive::TextLayoutDirection`)
    /// samples the tab labels in logical order under `Auto`.
    /// Under a resolved RTL direction a *horizontal* tab list
    /// is visually reversed (first tab at the right) and the
    /// physical Left/Right keys swap meaning: Right moves to
    /// the logical previous tab, Left to the logical next tab.
    /// Logical indices, Home/End, typeahead, and the vertical
    /// list's Up/Down keys are unchanged; LTR is unchanged.
    /// Under RTL a *vertical* tab list additionally moves to
    /// the inline-start (right) edge: the root row reverses so
    /// the list sits right of the panel, and the underline
    /// variant's accent border flips from the right edge to the
    /// left edge (still facing the panel).
    #[must_use]
    pub fn direction(mut self, direction: ParagraphDirection) -> Tabs {
        self.direction = direction;
        self
    }

    /// Resolved writing direction for the current labels.
    #[must_use]
    pub fn resolved_direction(&self) -> TextLayoutDirection {
        let samples: Vec<&str> = self
            .entries
            .iter()
            .map(|(_id, label)| -> &str { label.as_ref() })
            .collect();
        resolve_layout_direction_for_texts(self.direction, &samples)
    }

    /// Viewport responsive rule applied to the whole component
    /// via the shared `Responsive` wrapper (rules apply in
    /// registration order). For container/breakpoint variants
    /// wrap the built component in `Responsive::new(..)` instead.
    #[must_use]
    pub fn responsive(mut self, condition: ResponsiveCondition, style: Style) -> Tabs {
        self.responsive_rules.push((condition, style));
        self
    }

    /// Behavioral variant: keyboard navigation wraps at the
    /// ends (default true, shared `SelectionBehavior`).
    #[must_use]
    pub fn wrap_navigation(mut self, wrap: bool) -> Tabs {
        self.wrap_navigation = wrap;
        self
    }

    /// Behavioral variant: single-character typeahead in the
    /// keyboard handler (default true).
    #[must_use]
    pub fn typeahead(mut self, enabled: bool) -> Tabs {
        self.typeahead_enabled = enabled;
        self
    }

    /// Apply a named headless behaviour preset from the
    /// active config (`[behaviors.<name>]`): wrap/disabled
    /// seed this tab list (later builders override).
    #[must_use]
    pub fn behavior_preset(mut self, name: &str) -> Tabs {
        if let Some(preset) = crate::config::current().behavior_preset_named(name) {
            if let Some(wrap) = preset.wrap {
                self.wrap_navigation = wrap;
            }
            if let Some(disabled) = preset.disabled {
                self.disabled = disabled;
            }
        }
        self
    }

    /// Disabled state.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Tabs {
        self.disabled = disabled;
        self
    }

    /// Automatic peer-state publishing id (selected published
    /// on click, keyboard, and semantic tab activation).
    #[must_use]
    pub fn peer_id(mut self, id: impl Into<String>) -> Tabs {
        self.peer_id = Some(id.into());
        self
    }

    /// Focus handle on the tab list enabling Left/Right/Home/End keys.
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> Tabs {
        self.focus_handle = Some(handle);
        self
    }

    /// Change handler receiving the new index.
    #[must_use]
    pub fn on_change(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Tabs {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl IntoElement for Tabs {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // header assembly + keyboard wiring
    fn into_element(self) -> AnyElement {
        let comp_id = self.identity.clone();
        let mut a11y_info = self.accessibility.clone();
        a11y_info.selection_required = true;
        let a11y_focus = self.focus_handle.clone();
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let colors = &theme.colors;
        let count = self.entries.len();
        let selected = self
            .handle
            .as_ref()
            .map_or(self.selected, TabsHandle::get)
            .min(count.saturating_sub(1));
        // Shared selection behaviour (required, wrapping):
        // rendering, clicks, semantic selects, and keyboard
        // navigation all read/decide through it.
        let mut selection = crate::interaction::SelectionBehavior::new(count)
            .required(true)
            .wrap(self.wrap_navigation);
        if count > 0 {
            selection.sync_selected(Some(selected));
        }
        if self.disabled {
            for index in 0..count {
                selection.set_disabled(index, true);
            }
        }
        let vertical = self.orientation == TabsOrientation::Vertical;
        let layout_direction = self.resolved_direction();
        let mut header = div().flex().flex_row();
        if vertical {
            header = header.flex_col();
        } else if layout_direction.is_rtl() {
            // Visual order only: DOM/logical tab order (and the
            // semantic tree) keeps insertion order; the first
            // tab renders at the right.
            header = header.flex_row_reverse();
        }
        if self.variant == TabsVariant::Underline {
            header = if vertical {
                let header = if layout_direction.is_rtl() {
                    header.border_l_1()
                } else {
                    header.border_r_1()
                };
                header
                    .border_color(colors.get(SemanticColor::Border))
                    .gap(tokens.spacing(1.0))
            } else {
                header
                    .border_b_1()
                    .border_color(colors.get(SemanticColor::Border))
                    .gap(tokens.spacing(1.0))
            };
        } else {
            header = header
                .gap(tokens.spacing(1.0))
                .p(tokens.spacing(1.0))
                .rounded_token(tokens, Radius::Md)
                .bg(colors.get(SemanticColor::Muted));
        }
        for (index, (id, label)) in self.entries.iter().enumerate() {
            let is_selected = selection.is_selected(index);
            let (background, foreground): (Hsla, Hsla) =
                match (self.variant, is_selected, self.disabled) {
                    (_, _, true) => (
                        colors.get(SemanticColor::Disabled),
                        colors.get(SemanticColor::DisabledForeground),
                    ),
                    (TabsVariant::Segmented, true, false) => (
                        colors.get(SemanticColor::Surface),
                        colors.get(SemanticColor::Foreground),
                    ),
                    (TabsVariant::Segmented, false, false) => (
                        colors.get(SemanticColor::Muted),
                        colors.get(SemanticColor::MutedForeground),
                    ),
                    (TabsVariant::Underline, true, false) => (colors.primary, colors.primary),
                    (TabsVariant::Underline, false, false) => (
                        colors.get(SemanticColor::MutedForeground),
                        colors.get(SemanticColor::MutedForeground),
                    ),
                };
            // Underline tabs use colour + a bottom bar instead of a pill bg.
            let mut tab = div()
                .id(id.clone())
                .flex()
                .items_center()
                .px(tokens.spacing(3.0))
                .py(tokens.spacing(2.0))
                .typography_token(tokens, TextSize::Base, Weight::Medium, LineHeight::Snug)
                .cursor(if self.disabled {
                    CursorStyle::OperationNotAllowed
                } else {
                    CursorStyle::PointingHand
                })
                .child(label.clone());
            tab = match self.variant {
                TabsVariant::Underline => {
                    let tab = tab.text_color(if is_selected && !self.disabled {
                        colors.primary
                    } else {
                        background
                    });
                    let tab = if vertical && layout_direction.is_rtl() {
                        tab.border_l_2()
                    } else if vertical {
                        tab.border_r_2()
                    } else {
                        tab.border_b_2()
                    };
                    tab.border_color(if is_selected && !self.disabled {
                        colors.primary
                    } else {
                        Hsla {
                            h: 0.0,
                            s: 0.0,
                            l: 0.0,
                            a: 0.0,
                        }
                    })
                }
                TabsVariant::Segmented => tab
                    .rounded_token(tokens, Radius::Sm)
                    .bg(background)
                    .text_color(foreground),
            };
            if !self.disabled && (self.on_change.is_some() || self.handle.is_some()) {
                let handler = self.on_change.clone();
                let click_handle = self.handle.clone();
                let click_selection = selection.clone();
                let click_peer = self.peer_id.clone();
                tab = tab.on_click(move |_event: &ClickEvent, window, cx| {
                    let mut click_selection = click_selection.clone();
                    if matches!(
                        click_selection
                            .handle_select(index, crate::semantic_actions::SemanticAction::Select),
                        Ok(true)
                    ) {
                        if let Some(handle) = &click_handle {
                            handle.set(index);
                        }
                        if let Some(handler) = &handler {
                            handler(index, window, cx);
                        }
                    }
                    if let Some(peer) = &click_peer {
                        crate::responsive::update_peer_state(window, peer, |peer| {
                            peer.selected = true;
                        });
                    }
                });
            }
            let mut tab_info = crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Tab,
            );
            tab_info.name = Some(label.clone());
            tab_info.selected = Some(is_selected);
            tab_info.disabled = self.disabled;
            let tab_handler: crate::semantic_actions::SemanticActionHandler = {
                let handler = self.on_change.clone();
                let tab_handle = self.handle.clone();
                let tab_selection = selection.clone();
                let tab_peer = self.peer_id.clone();
                std::rc::Rc::new(move |action, _bounds, window, cx| {
                    use crate::semantic_actions::SemanticAction;
                    let action = match action {
                        SemanticAction::Invoke | SemanticAction::AddToSelection => {
                            SemanticAction::Select
                        }
                        other => other,
                    };
                    let mut tab_selection = tab_selection.clone();
                    let changed = tab_selection.handle_select(index, action)?;
                    if changed && let Some(handle) = &tab_handle {
                        handle.set(index);
                    }
                    if let Some(peer) = &tab_peer {
                        crate::responsive::update_peer_state(window, peer, |peer| {
                            peer.selected = true;
                        });
                    }
                    match &handler {
                        Some(handler) => {
                            handler(index, window, cx);
                            Ok(())
                        }
                        // Uncontrolled without a handler still
                        // applies through the shared selection logic.
                        None if tab_handle.is_some() => Ok(()),
                        None => Err(crate::semantic_actions::ActionError::Unsupported),
                    }
                })
            };
            header = header.child(crate::accessibility::wrap_accessible_with_actions(
                tab.into_any_element(),
                tab_info,
                None,
                tab_handler,
            ));
        }
        if !self.disabled
            && let Some(handle) = &self.focus_handle
        {
            header = header.track_focus(handle).tab_stop(true);
            let handler = self.on_change.clone();
            let key_handle = self.handle.clone();
            let key_selection = selection.clone();
            let key_peer = self.peer_id.clone();
            let key_vertical = vertical;
            let key_rtl = layout_direction.is_rtl();
            let key_typeahead = self.typeahead_enabled;
            let key_labels: Vec<String> = self
                .entries
                .iter()
                .map(|(_id, label)| label.to_string())
                .collect();
            header = header.on_key_down(move |event: &KeyDownEvent, window, cx| {
                if handler.is_none() && key_handle.is_none() {
                    return;
                }
                if count == 0 {
                    return;
                }
                let mut key_selection = key_selection.clone();
                let key = event.keystroke.key.as_str();
                let next = match key {
                    // Horizontal: physical Right/Left follow the
                    // visual (reversed under RTL) tab order, so
                    // under RTL Right is logical previous and
                    // Left is logical next. Vertical Up/Down and
                    // Home/End stay logical in both directions.
                    "right" if !key_vertical && !key_rtl => key_selection.move_next(),
                    "right" if !key_vertical && key_rtl => key_selection.move_previous(),
                    "down" if key_vertical => key_selection.move_next(),
                    "left" if !key_vertical && !key_rtl => key_selection.move_previous(),
                    "left" if !key_vertical && key_rtl => key_selection.move_next(),
                    "up" if key_vertical => key_selection.move_previous(),
                    "home" => key_selection.move_first(),
                    "end" => key_selection.move_last(),
                    _ if key_typeahead && key.chars().count() == 1 => {
                        let refs: Vec<&str> = key_labels.iter().map(String::as_str).collect();
                        key_selection.typeahead(&refs, key)
                    }
                    _ => None,
                };
                if let Some(next) = next {
                    if let Some(handle) = &key_handle {
                        handle.set(next);
                    }
                    if let Some(peer) = &key_peer {
                        crate::responsive::update_peer_state(window, peer, |peer| {
                            peer.selected = true;
                        });
                    }
                    if let Some(handler) = &handler {
                        handler(next, window, cx);
                    }
                }
            });
        }

        let mut root = div().flex().gap(tokens.spacing(4.0)).child(header);
        root = if vertical {
            root.flex_row()
        } else {
            root.flex_col()
        };
        if vertical && layout_direction.is_rtl() {
            // Inline-start edge is the right: tab list right of
            // the panel. Logical tab order is unchanged.
            root = root.flex_row_reverse();
        }
        if let Some(panel) = self.panel {
            root = if vertical {
                root.child(div().flex_1().child(panel))
            } else {
                root.child(panel)
            };
        }
        let styled = StyleProps {
            style: self
                .custom_variant_style
                .unwrap_or_default()
                .merge(self.styles.style),
            ..self.styles
        }
        .apply_all(root, &theme, false);
        wrap_responsive_rules(
            crate::accessibility::wrap_accessible(
                crate::motion::wrap_config_motion_effect(
                    styled.into_any_element(),
                    comp_id.as_ref(),
                    motion_cfg,
                    effect_cfg,
                    comp_theme.clone(),
                ),
                a11y_info,
                a11y_focus,
            ),
            comp_theme,
            self.responsive_rules.clone(),
        )
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for TabsConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for TabsConfig {
    fn merged(self, other: TabsConfig) -> TabsConfig {
        TabsConfig {
            variant: other.variant.or(self.variant),
            custom_variant: other.custom_variant.or(self.custom_variant),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            motion: other.motion.or(self.motion),
            motion_trigger: if other.motion.is_some() {
                other.motion_trigger
            } else {
                self.motion_trigger
            },
            effect: other.effect.or(self.effect),
            direction: other.direction.or(self.direction),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{ParentElement, TestAppContext, point, px};
    use std::cell::Cell;
    use std::rc::Rc;

    struct Root {
        seen: Rc<Cell<Option<usize>>>,
    }

    impl gpui::Render for Root {
        fn render(
            &mut self,
            _window: &mut Window,
            _cx: &mut gpui::Context<Self>,
        ) -> impl IntoElement {
            let seen = self.seen.clone();
            div().size_full().child(
                Tabs::new(0)
                    .tab("t-first", "First")
                    .tab("t-second", "Second")
                    .on_change(move |index, _window, _cx| {
                        seen.set(Some(index));
                    }),
            )
        }
    }

    #[gpui::test]
    fn clicking_second_tab_reports_index(cx: &mut TestAppContext) {
        let seen = Rc::new(Cell::new(None));
        let (_root, cx) = cx.add_window_view(|_window, _cx| Root { seen: seen.clone() });
        cx.simulate_click(point(px(110.0), px(18.0)), gpui::Modifiers::default());
        assert_eq!(seen.get(), Some(1));
    }
}
