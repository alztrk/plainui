//! Collapsible & Accordion: expandable sections on the shared
//! headless `ExpandableBehavior`.
//!
//! A [`Collapsible`] is one disclosure unit (ghost header button
//! with a chevron + conditional content). An [`Accordion`] groups
//! items with single-open (default) or multiple-open semantics.
//! Both are controlled or uncontrolled (shared handle), expose
//! Expand/Collapse/Invoke through the Semantic Action Engine,
//! and reuse `Button` for the header so keyboard activation,
//! focus rings and disabled gating come from the one button
//! contract rather than a second implementation.

use crate::icons::{Icon, IconKind};
use crate::responsive::{TextLayoutDirection, resolve_layout_direction};
use crate::style::{Style, StyleProps};
use crate::text_engine::ParagraphDirection;
use crate::theme::{Theme, resolve_theme};
use gpui::{AnyElement, App, ElementId, IntoElement, ParentElement, Styled, Window, div};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Toggle handler receiving the requested open state.
pub type ToggleHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// Shared uncontrolled state for [`Collapsible::uncontrolled`].
#[derive(Clone, Debug)]
pub struct CollapsibleHandle(pub Rc<Cell<bool>>);

impl CollapsibleHandle {
    /// New handle with initial open state.
    #[must_use]
    pub fn new(open: bool) -> CollapsibleHandle {
        CollapsibleHandle(Rc::new(Cell::new(open)))
    }

    /// Current open state.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.0.get()
    }

    /// Set open state.
    pub fn set_open(&self, open: bool) {
        self.0.set(open);
    }
}

/// Reusable collapsible configuration (static data only).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CollapsibleConfig {
    /// Disabled state.
    pub disabled: Option<bool>,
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
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<Style>,
    /// Requested writing direction (`None` keeps the builder's).
    pub direction: Option<ParagraphDirection>,
}

impl CollapsibleConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> CollapsibleConfig {
        CollapsibleConfig {
            disabled: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
            direction: None,
        }
    }

    /// Set requested writing direction.
    #[must_use]
    pub const fn direction(mut self, value: ParagraphDirection) -> CollapsibleConfig {
        self.direction = Some(value);
        self
    }

    /// Set disabled.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> CollapsibleConfig {
        self.disabled = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> CollapsibleConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> CollapsibleConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> CollapsibleConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> CollapsibleConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config.
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> CollapsibleConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config.
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> CollapsibleConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }

    /// Custom visual variant style.
    #[must_use]
    pub const fn custom_variant(mut self, style: Style) -> CollapsibleConfig {
        self.custom_variant = Some(style);
        self
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for CollapsibleConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for CollapsibleConfig {
    fn merged(self, other: CollapsibleConfig) -> CollapsibleConfig {
        CollapsibleConfig {
            disabled: other.disabled.or(self.disabled),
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
            direction: other.direction.or(self.direction),
        }
    }
}

/// One disclosure unit: header button + conditional content.
pub struct Collapsible {
    id: ElementId,
    label: String,
    content: Option<AnyElement>,
    open: bool,
    handle: Option<CollapsibleHandle>,
    on_toggle: Option<ToggleHandler>,
    disabled: bool,
    theme: Option<Theme>,
    styles: StyleProps,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: crate::accessibility::AccessibilityInfo,
    direction: ParagraphDirection,
}

impl std::fmt::Debug for Collapsible {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Collapsible")
            .field("label", &self.label)
            .field("open", &self.effective_open())
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl Collapsible {
    /// New controlled collapsible (closed unless `.open(..)`).
    #[must_use]
    pub fn new(id: impl Into<ElementId>, label: impl Into<String>) -> Collapsible {
        let mut collapsible = Collapsible {
            id: id.into(),
            label: label.into(),
            content: None,
            open: false,
            handle: None,
            on_toggle: None,
            disabled: false,
            theme: None,
            styles: StyleProps::default(),
            motion: None,
            effect: None,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Group,
            ),
            direction: ParagraphDirection::Auto,
        };
        let defaults = crate::config::current().collapsible.clone();
        if let Some(v) = defaults.disabled {
            collapsible.disabled = v;
        }
        if let Some(motion) = defaults.motion {
            collapsible.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            collapsible.effect = Some(*effect);
        }
        // Auto-apply global/scoped styles/accessibility/custom
        // variant (precedence: built-in → global/scoped → explicit
        // .config(..) → instance builders).
        collapsible.config((*crate::config::current().collapsible).clone())
    }

    /// Uncontrolled collapsible backed by a shared handle.
    #[must_use]
    pub fn uncontrolled(
        id: impl Into<ElementId>,
        label: impl Into<String>,
        handle: CollapsibleHandle,
    ) -> Collapsible {
        Collapsible {
            handle: Some(handle),
            ..Collapsible::new(id, label)
        }
    }

    /// Controlled open state.
    #[must_use]
    pub fn open(mut self, open: bool) -> Collapsible {
        self.open = open;
        self
    }

    /// Content shown while open.
    #[must_use]
    pub fn child(mut self, content: impl IntoElement) -> Collapsible {
        self.content = Some(content.into_any_element());
        self
    }

    /// Requested writing direction. Under resolved RTL the closed
    /// chevron points the other way and the content indent flips
    /// to the right side; open-state chevron and semantics are
    /// unchanged.
    #[must_use]
    pub fn direction(mut self, direction: ParagraphDirection) -> Collapsible {
        self.direction = direction;
        self
    }

    /// Resolved writing direction for the current label.
    #[must_use]
    pub fn resolved_direction(&self) -> TextLayoutDirection {
        resolve_layout_direction(self.direction, Some(&self.label))
    }

    /// Disabled state (header inert, content forced closed
    /// visually by the behaviour contract — the requested state
    /// is simply never applied).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Collapsible {
        self.disabled = disabled;
        self
    }

    /// Toggle handler receiving the requested open state
    /// (fires for header clicks and semantic actions).
    #[must_use]
    pub fn on_toggle(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Collapsible {
        self.on_toggle = Some(Rc::new(handler));
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Collapsible {
        self.theme = Some(theme);
        self
    }

    /// Reusable style overrides (merged over component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> Collapsible {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Apply a reusable [`CollapsibleConfig`].
    #[must_use]
    pub fn config(mut self, config: CollapsibleConfig) -> Collapsible {
        if let Some(v) = config.disabled {
            self.disabled = v;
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
            self.effect = Some(*effect);
        }
        if let Some(direction) = config.direction {
            self.direction = direction;
        }
        self
    }

    /// Accessibility semantics.
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> Collapsible {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (defaults to the header label).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Collapsible {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> Collapsible {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style for the header.
    #[must_use]
    pub fn focus_visible(mut self, build: impl FnOnce(Style) -> Style) -> Collapsible {
        self.accessibility.focus_visible_style = Some(build(Style::new()));
        self
    }

    /// Custom visual variant style.
    #[must_use]
    pub fn custom_variant(mut self, style: Style) -> Collapsible {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    fn effective_open(&self) -> bool {
        self.handle
            .as_ref()
            .map_or(self.open, CollapsibleHandle::is_open)
    }

    fn behavior(&self) -> crate::interaction::ExpandableBehavior {
        let mut behavior = if self.handle.is_some() {
            let mut behavior = crate::interaction::ExpandableBehavior::new();
            if self.effective_open() {
                let _ = behavior.open();
            }
            behavior
        } else {
            crate::interaction::ExpandableBehavior::controlled(self.open)
        };
        behavior.set_disabled(self.disabled);
        behavior
    }
}

impl IntoElement for Collapsible {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let comp_id = self.id.clone();
        let open = self.effective_open();
        let behavior = self.behavior();
        let handle = self.handle.clone();
        let on_toggle = self.on_toggle.clone();
        let apply = {
            let handle = handle.clone();
            let on_toggle = on_toggle.clone();
            move |next: bool, window: &mut Window, cx: &mut App| {
                if let Some(handle) = &handle {
                    handle.set_open(next);
                }
                if let Some(handler) = &on_toggle {
                    handler(next, window, cx);
                }
            }
        };
        let mut a11y_info = self.accessibility.clone();
        if a11y_info.name.is_none() {
            a11y_info.name = Some(self.label.clone().into());
        }
        a11y_info.expanded = Some(open);
        a11y_info.disabled = self.disabled;
        let semantic_handler: crate::semantic_actions::SemanticActionHandler = {
            let handle = handle.clone();
            let on_toggle = on_toggle.clone();
            Rc::new(
                move |action: crate::semantic_actions::SemanticAction,
                      _bounds: gpui::Bounds<gpui::Pixels>,
                      window: &mut Window,
                      cx: &mut App|
                      -> Result<(), crate::semantic_actions::ActionError> {
                    let mut behavior = behavior;
                    let next = behavior.handle_action(action)?;
                    if let Some(handle) = &handle {
                        handle.set_open(next);
                    }
                    if let Some(handler) = &on_toggle {
                        handler(next, window, cx);
                    }
                    Ok(())
                },
            )
        };
        let rtl = self.resolved_direction().is_rtl();
        let header = {
            let apply_click = apply;
            let mut button = crate::components::button::Button::with_id(
                (comp_id.clone(), "header"),
                self.label.clone(),
            )
            .variant(crate::components::button::ButtonVariant::Ghost)
            .disabled(self.disabled)
            .icon(Icon::new(if open {
                IconKind::ChevronDown
            } else if rtl {
                IconKind::ChevronLeft
            } else {
                IconKind::ChevronRight
            }))
            .on_click(move |_event, window, cx| {
                apply_click(!open, window, cx);
            });
            if let Some(theme) = &self.theme {
                button = button.theme(theme.clone());
            }
            button
        };
        let theme = resolve_theme(self.theme.clone());
        let mut column = div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(2.0))
            .child(header);
        if open {
            if let Some(content) = self.content {
                let indent = theme.tokens.spacing(4.0);
                let indented = if rtl {
                    div().pr(indent).child(content)
                } else {
                    div().pl(indent).child(content)
                };
                column = column.child(indented);
            }
        }
        let element = self
            .styles
            .apply_all(column, &theme, self.disabled)
            .into_any_element();
        crate::accessibility::wrap_accessible_with_actions(
            crate::motion::wrap_config_motion_effect(
                element,
                Some(&comp_id),
                self.motion,
                self.effect,
                self.theme.clone(),
            ),
            a11y_info,
            None,
            semantic_handler,
        )
    }
}

/// Accordion open semantics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AccordionMode {
    /// Opening one item closes the others (default).
    #[default]
    Single,
    /// Items open/close independently.
    Multiple,
}

impl AccordionMode {
    /// Parse a TOML/config name (`single`, `multiple`).
    #[must_use]
    pub fn from_name(name: &str) -> Option<AccordionMode> {
        Some(match name.trim().to_lowercase().as_str() {
            "single" => AccordionMode::Single,
            "multiple" => AccordionMode::Multiple,
            _ => return None,
        })
    }
}

/// Shared uncontrolled state for [`Accordion::uncontrolled`]
/// (per-item open flags, index-aligned with the item list).
#[derive(Clone, Debug, Default)]
pub struct AccordionHandle(pub Rc<RefCell<Vec<bool>>>);

impl AccordionHandle {
    /// New handle (all closed unless `open` is given).
    #[must_use]
    pub fn new() -> AccordionHandle {
        AccordionHandle(Rc::new(RefCell::new(Vec::new())))
    }

    /// Whether item `index` is open.
    #[must_use]
    pub fn is_open(&self, index: usize) -> bool {
        self.0.borrow().get(index).copied().unwrap_or(false)
    }

    /// Open item indices, in order.
    #[must_use]
    pub fn open_indices(&self) -> Vec<usize> {
        self.0
            .borrow()
            .iter()
            .enumerate()
            .filter_map(|(ix, on)| (*on).then_some(ix))
            .collect()
    }

    /// Replace all open flags.
    pub fn set_open(&self, flags: Vec<bool>) {
        *self.0.borrow_mut() = flags;
    }
}

/// One accordion item (label + content + disabled flag).
pub struct AccordionItem {
    id: ElementId,
    label: String,
    content: AnyElement,
    disabled: bool,
}

impl AccordionItem {
    /// New item.
    #[must_use]
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<String>,
        content: impl IntoElement,
    ) -> AccordionItem {
        AccordionItem {
            id: id.into(),
            label: label.into(),
            content: content.into_any_element(),
            disabled: false,
        }
    }

    /// Disabled item (header inert).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> AccordionItem {
        self.disabled = disabled;
        self
    }
}

/// Reusable accordion configuration (static data only).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AccordionConfig {
    /// Disabled state (whole group).
    pub disabled: Option<bool>,
    /// Open semantics.
    pub mode: Option<AccordionMode>,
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
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<Style>,
    /// Requested writing direction forwarded to items.
    pub direction: Option<ParagraphDirection>,
}

impl AccordionConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> AccordionConfig {
        AccordionConfig {
            disabled: None,
            direction: None,
            mode: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set disabled.
    #[must_use]
    /// Set requested writing direction.
    #[must_use]
    pub const fn direction(mut self, value: ParagraphDirection) -> AccordionConfig {
        self.direction = Some(value);
        self
    }

    pub const fn disabled(mut self, value: bool) -> AccordionConfig {
        self.disabled = Some(value);
        self
    }

    /// Set open semantics.
    #[must_use]
    pub const fn mode(mut self, value: AccordionMode) -> AccordionConfig {
        self.mode = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> AccordionConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> AccordionConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> AccordionConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> AccordionConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config.
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> AccordionConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config.
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> AccordionConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }

    /// Custom visual variant style.
    #[must_use]
    pub const fn custom_variant(mut self, style: Style) -> AccordionConfig {
        self.custom_variant = Some(style);
        self
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for AccordionConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for AccordionConfig {
    fn merged(self, other: AccordionConfig) -> AccordionConfig {
        AccordionConfig {
            disabled: other.disabled.or(self.disabled),
            mode: other.mode.or(self.mode),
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
            direction: other.direction.or(self.direction),
        }
    }
}

/// Accordion change handler receiving the new open indices.
pub type AccordionHandler = Rc<dyn Fn(Vec<usize>, &mut Window, &mut App) + 'static>;

/// Grouped disclosure sections.
pub struct Accordion {
    id: ElementId,
    items: Vec<AccordionItem>,
    mode: AccordionMode,
    controlled_open: Option<Vec<bool>>,
    handle: Option<AccordionHandle>,
    on_change: Option<AccordionHandler>,
    disabled: bool,
    theme: Option<Theme>,
    styles: StyleProps,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: crate::accessibility::AccessibilityInfo,
    direction: ParagraphDirection,
}

impl std::fmt::Debug for Accordion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Accordion")
            .field("items", &self.items.len())
            .field("mode", &self.mode)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl Accordion {
    /// New empty accordion (add items with `.item(..)`).
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Accordion {
        let mut accordion = Accordion {
            id: id.into(),
            items: Vec::new(),
            mode: AccordionMode::Single,
            controlled_open: None,
            handle: None,
            on_change: None,
            disabled: false,
            theme: None,
            styles: StyleProps::default(),
            motion: None,
            effect: None,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Group,
            ),
            direction: ParagraphDirection::Auto,
        };
        let defaults = crate::config::current().accordion.clone();
        if let Some(v) = defaults.disabled {
            accordion.disabled = v;
        }
        if let Some(v) = defaults.mode {
            accordion.mode = v;
        }
        if let Some(motion) = defaults.motion {
            accordion.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            accordion.effect = Some(*effect);
        }
        accordion
    }

    /// Uncontrolled accordion backed by a shared handle.
    #[must_use]
    pub fn uncontrolled(id: impl Into<ElementId>, handle: AccordionHandle) -> Accordion {
        Accordion {
            handle: Some(handle),
            ..Accordion::new(id)
        }
    }

    /// Append an item.
    #[must_use]
    pub fn item(mut self, item: AccordionItem) -> Accordion {
        self.items.push(item);
        self
    }

    /// Open semantics.
    #[must_use]
    pub fn mode(mut self, mode: AccordionMode) -> Accordion {
        self.mode = mode;
        self
    }

    /// Controlled open flags (index-aligned; missing = closed).
    #[must_use]
    pub fn open_flags(mut self, flags: Vec<bool>) -> Accordion {
        self.controlled_open = Some(flags);
        self
    }

    /// Controlled open indices.
    #[must_use]
    pub fn open_indices(mut self, indices: &[usize]) -> Accordion {
        let mut flags = vec![
            false;
            self.items.len().max(
                indices.iter().max().copied().unwrap_or(0) + usize::from(!indices.is_empty())
            )
        ];
        for &ix in indices {
            if ix >= flags.len() {
                flags.resize(ix + 1, false);
            }
            flags[ix] = true;
        }
        self.controlled_open = Some(flags);
        self
    }

    /// Disabled state (whole group).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Accordion {
        self.disabled = disabled;
        self
    }

    /// Change handler receiving the new open indices.
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(Vec<usize>, &mut Window, &mut App) + 'static,
    ) -> Accordion {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Accordion {
        self.theme = Some(theme);
        self
    }

    /// Reusable style overrides.
    #[must_use]
    pub fn style(mut self, style: Style) -> Accordion {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Apply a reusable [`AccordionConfig`].
    #[must_use]
    pub fn config(mut self, config: AccordionConfig) -> Accordion {
        if let Some(v) = config.disabled {
            self.disabled = v;
        }
        if let Some(v) = config.mode {
            self.mode = v;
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
            self.effect = Some(*effect);
        }
        if let Some(direction) = config.direction {
            self.direction = direction;
        }
        self
    }

    /// Requested writing direction (forwarded to every item).
    #[must_use]
    pub fn direction(mut self, direction: ParagraphDirection) -> Accordion {
        self.direction = direction;
        self
    }

    /// Accessibility semantics.
    #[must_use]
    pub fn accessibility(mut self, config: crate::accessibility::AccessibilityConfig) -> Accordion {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Accordion {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> Accordion {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style.
    #[must_use]
    pub fn focus_visible(mut self, build: impl FnOnce(Style) -> Style) -> Accordion {
        self.accessibility.focus_visible_style = Some(build(Style::new()));
        self
    }

    /// Custom visual variant style.
    #[must_use]
    pub fn custom_variant(mut self, style: Style) -> Accordion {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    fn current_flags(&self) -> Vec<bool> {
        let count = self.items.len();
        let mut flags = vec![false; count];
        if let Some(handle) = &self.handle {
            let stored = handle.0.borrow();
            for (ix, flag) in flags.iter_mut().enumerate() {
                *flag = stored.get(ix).copied().unwrap_or(false);
            }
        } else if let Some(controlled) = &self.controlled_open {
            for (ix, flag) in flags.iter_mut().enumerate() {
                *flag = controlled.get(ix).copied().unwrap_or(false);
            }
        }
        flags
    }
}

impl IntoElement for Accordion {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let comp_id = self.id.clone();
        let theme = resolve_theme(self.theme.clone());
        let flags = self.current_flags();
        let handle = self.handle.clone();
        let on_change = self.on_change.clone();
        let mode = self.mode;
        let mut column = div().flex().flex_col().gap(theme.tokens.spacing(2.0));
        for (index, item) in self.items.into_iter().enumerate() {
            let open = flags.get(index).copied().unwrap_or(false);
            let AccordionItem {
                id: item_id,
                label: item_label,
                content: item_content,
                disabled: item_flag_disabled,
            } = item;
            let item_disabled = self.disabled || item_flag_disabled;
            let current = flags.clone();
            let item_handle = handle.clone();
            let item_on_change = on_change.clone();
            let collapsible = Collapsible::new(item_id, item_label)
                .direction(self.direction)
                .open(open)
                .disabled(item_disabled)
                .child(item_content)
                .on_toggle(move |requested, window, cx| {
                    let mut next = current.clone();
                    if index >= next.len() {
                        next.resize(index + 1, false);
                    }
                    match mode {
                        AccordionMode::Single => {
                            next.iter_mut().for_each(|flag| *flag = false);
                            next[index] = requested;
                        }
                        AccordionMode::Multiple => {
                            next[index] = requested;
                        }
                    }
                    if let Some(handle) = &item_handle {
                        handle.set_open(next.clone());
                    }
                    if let Some(handler) = &item_on_change {
                        let indices = next
                            .iter()
                            .enumerate()
                            .filter_map(|(ix, on)| (*on).then_some(ix))
                            .collect();
                        handler(indices, window, cx);
                    }
                });
            let collapsible = match &self.theme {
                Some(theme) => collapsible.theme(theme.clone()),
                None => collapsible,
            };
            column = column.child(collapsible);
        }
        let element = self
            .styles
            .apply_all(column, &theme, self.disabled)
            .into_any_element();
        crate::accessibility::wrap_accessible(
            crate::motion::wrap_config_motion_effect(
                element,
                Some(&comp_id),
                self.motion,
                self.effect,
                self.theme.clone(),
            ),
            self.accessibility.clone(),
            None,
        )
    }
}
