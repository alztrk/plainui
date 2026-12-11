//! NavigationMenu: a vertical/horizontal list of link-style items,
//! optionally grouped under section headers, with an active item.
//!
//! This is a container composition only — no dropdown/popup
//! behaviour (that lives in the overlay menu engine). Controlled
//! via an optional active index, or uncontrolled via a shared
//! [`NavigationMenuHandle`]. Indices are flat across sections, in
//! insertion order. Selection decisions go through the shared
//! `SelectionBehavior`.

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
    AnyElement, App, ClickEvent, CursorStyle, ElementId, FocusHandle, InteractiveElement,
    IntoElement, KeyDownEvent, ParentElement, SharedString, StatefulInteractiveElement, Styled,
    Window, div,
};
use std::cell::Cell;
use std::rc::Rc;

/// Navigation item click handler.
pub type NavigationItemHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// Navigation selection change handler receiving the new flat
/// active index (and `None` when cleared programmatically — only
/// fired for user selection, never for clearing).
pub type NavigationChangeHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

/// Shared uncontrolled state for [`NavigationMenu::uncontrolled`]:
/// stores the flat active index (or `None` for no active item).
#[derive(Clone, Debug)]
pub struct NavigationMenuHandle(pub Rc<Cell<Option<usize>>>);

impl NavigationMenuHandle {
    /// New handle with initial active index.
    #[must_use]
    pub fn new(active: Option<usize>) -> NavigationMenuHandle {
        NavigationMenuHandle(Rc::new(Cell::new(active)))
    }

    /// Current active flat index.
    #[must_use]
    pub fn get(&self) -> Option<usize> {
        self.0.get()
    }

    /// Set active flat index (`None` clears).
    pub fn set(&self, active: Option<usize>) {
        self.0.set(active);
    }

    /// Clear the active item.
    pub fn clear(&self) {
        self.0.set(None);
    }
}

/// Structural variant: menu orientation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum NavigationMenuOrientation {
    /// Items down the side (default) — sidebar style.
    #[default]
    Vertical,
    /// Items across the top — top-bar style.
    Horizontal,
}

/// One navigation entry: label, optional badge text, optional
/// click handler, optional disabled flag.
#[derive(Clone)]
pub struct NavigationMenuItem {
    label: SharedString,
    badge: Option<SharedString>,
    on_click: Option<NavigationItemHandler>,
    disabled: bool,
}

impl std::fmt::Debug for NavigationMenuItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NavigationMenuItem")
            .field("label", &self.label)
            .field("badge", &self.badge)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl NavigationMenuItem {
    /// New item with a label.
    #[must_use]
    pub fn new(label: impl Into<SharedString>) -> NavigationMenuItem {
        NavigationMenuItem {
            label: label.into(),
            badge: None,
            on_click: None,
            disabled: false,
        }
    }

    /// Trailing badge text (small pill, e.g. a count).
    #[must_use]
    pub fn badge(mut self, badge: impl Into<SharedString>) -> NavigationMenuItem {
        self.badge = Some(badge.into());
        self
    }

    /// Disabled item (inert, never selectable).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> NavigationMenuItem {
        self.disabled = disabled;
        self
    }

    /// Click handler (fires alongside the menu's `on_change`).
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> NavigationMenuItem {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Item label.
    #[must_use]
    pub fn label(&self) -> &SharedString {
        &self.label
    }

    /// Whether the item is disabled.
    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }
}

/// A group of items under an optional section header.
#[derive(Clone, Debug)]
pub struct NavigationSection {
    header: Option<SharedString>,
    items: Vec<NavigationMenuItem>,
}

impl NavigationSection {
    /// New section with a header (pass `""` via [`Self::items`] for
    /// none — prefer [`Self::unheaded`]).
    #[must_use]
    pub fn new(
        header: impl Into<SharedString>,
        items: impl IntoIterator<Item = NavigationMenuItem>,
    ) -> NavigationSection {
        NavigationSection {
            header: Some(header.into()),
            items: items.into_iter().collect(),
        }
    }

    /// New section without a header.
    #[must_use]
    pub fn unheaded(items: impl IntoIterator<Item = NavigationMenuItem>) -> NavigationSection {
        NavigationSection {
            header: None,
            items: items.into_iter().collect(),
        }
    }

    /// Section header text, when present.
    #[must_use]
    pub fn header(&self) -> Option<&SharedString> {
        self.header.as_ref()
    }

    /// Items in this section.
    #[must_use]
    pub fn items(&self) -> &[NavigationMenuItem] {
        &self.items
    }
}

/// Reusable navigation-menu configuration (static data only).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NavigationMenuConfig {
    /// Structural variant: orientation.
    pub orientation: Option<NavigationMenuOrientation>,
    /// Disabled state (whole menu).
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

impl NavigationMenuConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> NavigationMenuConfig {
        NavigationMenuConfig {
            orientation: None,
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
    pub const fn direction(mut self, value: ParagraphDirection) -> NavigationMenuConfig {
        self.direction = Some(value);
        self
    }

    /// Set orientation.
    #[must_use]
    pub const fn orientation(mut self, value: NavigationMenuOrientation) -> NavigationMenuConfig {
        self.orientation = Some(value);
        self
    }

    /// Set disabled.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> NavigationMenuConfig {
        self.disabled = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> NavigationMenuConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> NavigationMenuConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> NavigationMenuConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> NavigationMenuConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config.
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> NavigationMenuConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config.
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> NavigationMenuConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }

    /// Custom visual variant style.
    #[must_use]
    pub const fn custom_variant(mut self, style: Style) -> NavigationMenuConfig {
        self.custom_variant = Some(style);
        self
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for NavigationMenuConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for NavigationMenuConfig {
    fn merged(self, other: NavigationMenuConfig) -> NavigationMenuConfig {
        NavigationMenuConfig {
            orientation: other.orientation.or(self.orientation),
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

/// Grouped navigation list.
pub struct NavigationMenu {
    theme: Option<Theme>,
    sections: Vec<NavigationSection>,
    active: Option<usize>,
    handle: Option<NavigationMenuHandle>,
    orientation: NavigationMenuOrientation,
    disabled: bool,
    focus_handle: Option<FocusHandle>,
    on_change: Option<NavigationChangeHandler>,
    styles: StyleProps,
    custom_variant_style: Option<Style>,
    identity: Option<ElementId>,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: crate::accessibility::AccessibilityInfo,
    direction: ParagraphDirection,
    responsive_rules: Vec<(ResponsiveCondition, Style)>,
}

impl std::fmt::Debug for NavigationMenu {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NavigationMenu")
            .field("items", &self.item_count())
            .field("active", &self.effective_active())
            .field("uncontrolled", &self.handle.is_some())
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl NavigationMenu {
    /// New controlled menu with optional active flat index
    /// (`None` = no active item).
    #[must_use]
    pub fn new(active: Option<usize>) -> NavigationMenu {
        NavigationMenu {
            theme: None,
            sections: Vec::new(),
            active,
            handle: None,
            orientation: NavigationMenuOrientation::Vertical,
            disabled: false,
            focus_handle: None,
            on_change: None,
            styles: StyleProps::default(),
            custom_variant_style: None,
            identity: None,
            motion: None,
            effect: None,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Menu,
            ),
            direction: ParagraphDirection::Auto,
            responsive_rules: Vec::new(),
        }
    }

    /// Requested writing direction (default `Auto`).
    ///
    /// Resolution samples the item labels in flat insertion
    /// order under `Auto`. Under a resolved RTL direction a
    /// *horizontal* menu is visually reversed (sections and
    /// the items within each section run right-to-left) and
    /// physical Left/Right keys swap: Right is logical
    /// previous, Left is logical next. Vertical menus keep
    /// Up/Down logical navigation; under RTL each item row is
    /// mirrored (label text at the inline-start right edge,
    /// badge at the inline-end left edge) and section headers
    /// right-align. Home/End and LTR are unchanged.
    #[must_use]
    pub fn direction(mut self, direction: ParagraphDirection) -> NavigationMenu {
        self.direction = direction;
        self
    }

    /// Resolved writing direction for the current items.
    #[must_use]
    pub fn resolved_direction(&self) -> TextLayoutDirection {
        let samples: Vec<&str> = self
            .sections
            .iter()
            .flat_map(|section| section.items.iter())
            .map(|item| &**item.label)
            .collect();
        resolve_layout_direction_for_texts(self.direction, &samples)
    }

    /// Viewport responsive rule applied to the whole component
    /// via the shared `Responsive` wrapper (rules apply in
    /// registration order).
    #[must_use]
    pub fn responsive(mut self, condition: ResponsiveCondition, style: Style) -> NavigationMenu {
        self.responsive_rules.push((condition, style));
        self
    }

    /// Uncontrolled menu backed by a shared
    /// [`NavigationMenuHandle`].
    #[must_use]
    pub fn uncontrolled(handle: NavigationMenuHandle) -> NavigationMenu {
        NavigationMenu {
            handle: Some(handle),
            ..NavigationMenu::new(None)
        }
    }

    /// Append an item to the last section (creating an unheaded
    /// section when there is none).
    #[must_use]
    pub fn item(mut self, item: NavigationMenuItem) -> NavigationMenu {
        match self.sections.last_mut() {
            Some(section) => section.items.push(item),
            None => self.sections.push(NavigationSection::unheaded([item])),
        }
        self
    }

    /// Append a headed section.
    #[must_use]
    pub fn section(
        mut self,
        header: impl Into<SharedString>,
        items: impl IntoIterator<Item = NavigationMenuItem>,
    ) -> NavigationMenu {
        self.sections.push(NavigationSection::new(header, items));
        self
    }

    /// Append a prebuilt section.
    #[must_use]
    pub fn add_section(mut self, section: NavigationSection) -> NavigationMenu {
        self.sections.push(section);
        self
    }

    /// Controlled active flat index (ignored when uncontrolled).
    #[must_use]
    pub fn active(mut self, active: Option<usize>) -> NavigationMenu {
        self.active = active;
        self
    }

    /// Structural variant: vertical (default) or horizontal.
    #[must_use]
    pub fn orientation(mut self, orientation: NavigationMenuOrientation) -> NavigationMenu {
        self.orientation = orientation;
        self
    }

    /// Disabled state (whole menu inert).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> NavigationMenu {
        self.disabled = disabled;
        self
    }

    /// Focus handle enabling arrow/Home/End keys to move the
    /// active item (vertical: Up/Down, horizontal: Left/Right).
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> NavigationMenu {
        self.focus_handle = Some(handle);
        self
    }

    /// Change handler receiving the new flat active index.
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> NavigationMenu {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> NavigationMenu {
        self.theme = Some(theme);
        self
    }

    /// Reusable style overrides (merged over component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> NavigationMenu {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> NavigationMenu {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> NavigationMenu {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> NavigationMenu {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> NavigationMenu {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Apply a reusable [`NavigationMenuConfig`]: only set fields
    /// are applied; later builders override the config.
    #[must_use]
    pub fn config(mut self, config: NavigationMenuConfig) -> NavigationMenu {
        if let Some(v) = config.orientation {
            self.orientation = v;
        }
        if let Some(v) = config.disabled {
            self.disabled = v;
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(custom) = config.custom_variant {
            self.custom_variant_style = Some(custom);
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

    /// Custom variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub fn custom_variant(mut self, style: Style) -> NavigationMenu {
        self.custom_variant_style = Some(style);
        self
    }

    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> NavigationMenu {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<SharedString>) -> NavigationMenu {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<SharedString>,
    ) -> NavigationMenu {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style.
    #[must_use]
    pub fn focus_visible(mut self, build: impl FnOnce(Style) -> Style) -> NavigationMenu {
        self.accessibility.focus_visible_style = Some(build(Style::new()));
        self
    }

    /// Explicit element identity (item element ids derive from it;
    /// set this when several menus share a page).
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> NavigationMenu {
        self.identity = Some(id.into());
        self
    }

    /// Stable list key (alias of `.id(..)`).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> NavigationMenu {
        self.identity = Some(key.into());
        self
    }

    fn item_count(&self) -> usize {
        self.sections
            .iter()
            .map(|section| section.items.len())
            .sum()
    }

    fn effective_active(&self) -> Option<usize> {
        let raw = self
            .handle
            .as_ref()
            .map_or(self.active, NavigationMenuHandle::get);
        raw.filter(|index| *index < self.item_count())
    }
}

impl IntoElement for NavigationMenu {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // section/item assembly + keyboard wiring
    fn into_element(self) -> AnyElement {
        let comp_id = self.identity.clone();
        let base_id = comp_id
            .clone()
            .unwrap_or_else(|| ElementId::Name(SharedString::from("navigation-menu")));
        let a11y_focus = self.focus_handle.clone();
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let colors = &theme.colors;
        let horizontal = self.orientation == NavigationMenuOrientation::Horizontal;
        let layout_direction = self.resolved_direction();
        let rtl = layout_direction.is_rtl();
        let active = self.effective_active();
        let count = self.item_count();

        // Shared selection behaviour: optional single selection,
        // wrapping keyboard navigation; disabled items excluded.
        let mut selection = crate::interaction::SelectionBehavior::new(count).wrap(true);
        if count > 0 {
            selection.sync_selected(active);
        }
        let mut flat = 0usize;
        for section in &self.sections {
            for item in &section.items {
                if self.disabled || item.disabled {
                    selection.set_disabled(flat, true);
                }
                flat += 1;
            }
        }

        let handler = self.on_change.clone();
        let handle = self.handle.clone();
        let apply: Rc<dyn Fn(usize, &mut Window, &mut App)> = {
            let handler = handler.clone();
            let handle = handle.clone();
            let selection = selection.clone();
            Rc::new(move |index: usize, window: &mut Window, cx: &mut App| {
                let mut selection = selection.clone();
                if matches!(
                    selection.handle_select(index, crate::semantic_actions::SemanticAction::Select),
                    Ok(true)
                ) {
                    if let Some(handle) = &handle {
                        handle.set(Some(index));
                    }
                    if let Some(handler) = &handler {
                        handler(index, window, cx);
                    }
                }
            })
        };

        let mut root = if horizontal {
            div().flex().flex_row().gap(tokens.spacing(2.0))
        } else {
            div().flex().flex_col().gap(tokens.spacing(2.0))
        };
        if rtl && horizontal {
            // Visual order only; flat logical indices and
            // section order in the tree are retained.
            root = root.flex_row_reverse();
        }

        let mut flat_index = 0usize;
        for section in self.sections.into_iter() {
            let mut group = if horizontal {
                div().flex().flex_row().gap(tokens.spacing(1.0))
            } else {
                div().flex().flex_col().gap(tokens.spacing(1.0))
            };
            if rtl && horizontal {
                group = group.flex_row_reverse();
            }
            if let Some(header) = &section.header {
                if !header.is_empty() {
                    let mut header_info = crate::accessibility::AccessibilityInfo::for_role(
                        crate::accessibility::SemanticRole::Heading,
                    );
                    header_info.name = Some(header.clone().into());
                    let mut header_el = div()
                        .flex()
                        .px(tokens.spacing(3.0))
                        .pt(tokens.spacing(2.0))
                        .typography_token(tokens, TextSize::Xs, Weight::SemiBold, LineHeight::Snug)
                        .text_color(colors.get(SemanticColor::MutedForeground));
                    if rtl && !horizontal {
                        header_el = header_el.text_right();
                    }
                    let header_el = header_el.child(header.clone());
                    group = group.child(crate::accessibility::wrap_accessible(
                        header_el.into_any_element(),
                        header_info,
                        None,
                    ));
                }
            }
            for item in section.items.into_iter() {
                let index = flat_index;
                flat_index += 1;
                let is_active = active == Some(index);
                let item_disabled = self.disabled || item.disabled;
                let mut entry = div()
                    .id((base_id.clone(), index.to_string()))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(tokens.spacing(2.0))
                    .px(tokens.spacing(3.0))
                    .py(tokens.spacing(2.0))
                    .rounded_token(tokens, Radius::Sm)
                    .typography_token(tokens, TextSize::Base, Weight::Medium, LineHeight::Snug)
                    .cursor(if item_disabled {
                        CursorStyle::OperationNotAllowed
                    } else {
                        CursorStyle::PointingHand
                    })
                    .bg(if is_active && !item_disabled {
                        colors.get(SemanticColor::Selection)
                    } else {
                        colors.get(SemanticColor::Surface)
                    })
                    .text_color(if item_disabled {
                        colors.get(SemanticColor::DisabledForeground)
                    } else if is_active {
                        colors.get(SemanticColor::SelectionForeground)
                    } else {
                        colors.get(SemanticColor::Foreground)
                    })
                    .child(if rtl {
                        div().flex_1().text_right().child(item.label.clone())
                    } else {
                        div().flex_1().child(item.label.clone())
                    });
                if rtl {
                    // Badge at the inline-end edge, label text at
                    // the inline-start edge (all orientations).
                    entry = entry.flex_row_reverse();
                }
                if let Some(badge) = &item.badge {
                    entry = entry.child(
                        div()
                            .flex()
                            .items_center()
                            .px(tokens.spacing(2.0))
                            .py(tokens.spacing(0.5))
                            .rounded_token(tokens, Radius::Full)
                            .bg(colors.get(SemanticColor::Muted))
                            .typography_token(
                                tokens,
                                TextSize::Xs,
                                Weight::Medium,
                                LineHeight::Snug,
                            )
                            .text_color(colors.get(SemanticColor::MutedForeground))
                            .child(badge.clone()),
                    );
                }
                let item_handler = item.on_click.clone();
                if !item_disabled {
                    let apply = apply.clone();
                    entry = entry.on_click(move |_event: &ClickEvent, window, cx| {
                        apply(index, window, cx);
                        if let Some(handler) = &item_handler {
                            handler(window, cx);
                        }
                    });
                }
                let mut info = crate::accessibility::AccessibilityInfo::for_role(
                    crate::accessibility::SemanticRole::MenuItem,
                );
                info.name = Some(item.label.clone().into());
                info.selected = Some(is_active);
                info.disabled = item_disabled;
                let semantic_handler: crate::semantic_actions::SemanticActionHandler = {
                    let apply = apply.clone();
                    let item_handler = item.on_click.clone();
                    Rc::new(move |action, _bounds, window, cx| {
                        use crate::semantic_actions::{ActionError, SemanticAction};
                        if item_disabled {
                            return Err(ActionError::Disabled);
                        }
                        match action {
                            SemanticAction::Invoke | SemanticAction::Select => {
                                apply(index, window, cx);
                                if let Some(handler) = &item_handler {
                                    handler(window, cx);
                                }
                                Ok(())
                            }
                            _ => Err(ActionError::Unsupported),
                        }
                    })
                };
                group = group.child(crate::accessibility::wrap_accessible_with_actions(
                    entry.into_any_element(),
                    info,
                    None,
                    semantic_handler,
                ));
            }
            root = root.child(group);
        }

        if !self.disabled
            && count > 0
            && let Some(focus) = &self.focus_handle
        {
            root = root.track_focus(focus).tab_stop(true);
            let apply = apply.clone();
            let key_selection = selection.clone();
            let key_rtl = rtl;
            root = root.on_key_down(move |event: &KeyDownEvent, window, cx| {
                let mut key_selection = key_selection.clone();
                // Horizontal Left/Right already orientation-aware;
                // under RTL they follow the reversed visual row.
                // Vertical Up/Down and Home/End stay logical.
                let next = match event.keystroke.key.as_str() {
                    "down" if !horizontal => key_selection.move_next(),
                    "right" if horizontal && !key_rtl => key_selection.move_next(),
                    "right" if horizontal && key_rtl => key_selection.move_previous(),
                    "up" if !horizontal => key_selection.move_previous(),
                    "left" if horizontal && !key_rtl => key_selection.move_previous(),
                    "left" if horizontal && key_rtl => key_selection.move_next(),
                    "home" => key_selection.move_first(),
                    "end" => key_selection.move_last(),
                    _ => None,
                };
                if let Some(next) = next {
                    apply(next, window, cx);
                }
            });
        }

        let styled = StyleProps {
            style: self
                .custom_variant_style
                .unwrap_or_default()
                .merge(self.styles.style),
            ..self.styles
        }
        .apply_all(root, &theme, self.disabled);
        let mut a11y_info = self.accessibility.clone();
        if horizontal && a11y_info.role == crate::accessibility::SemanticRole::Menu {
            a11y_info.role = crate::accessibility::SemanticRole::MenuBar;
        }
        a11y_info.disabled = self.disabled;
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
