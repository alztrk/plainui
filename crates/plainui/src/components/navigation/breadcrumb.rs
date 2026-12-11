//! Breadcrumb: an ordered trail of link-style items separated by a
//! separator icon/text, with one optional current-page item.
//!
//! Items are plain [`BreadcrumbItem`]s (label + optional click
//! handler); the current-page item is rendered non-interactively
//! and exposed to assistive technology as a selected link whose
//! description defaults to "current page"
//! (`AccessibilityInfo` has no dedicated `aria-current` field yet —
//! see the module note in `into_element`).
//!
//! Overflow collapsing is intentionally not implemented: GPUI div
//! trees have no build-time width measurement here, so collapsing
//! middle items would need element-state/prepaint plumbing. All
//! items always render.

use crate::icons::{Icon, IconKind};
use crate::responsive::{
    ResponsiveCondition, TextLayoutDirection, resolve_layout_direction_for_texts,
    wrap_responsive_rules,
};
use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::text_engine::ParagraphDirection;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, TextSize, Weight};
use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, ElementId, InteractiveElement, IntoElement,
    ParentElement, SharedString, StatefulInteractiveElement, Styled, Window, div,
};
use std::rc::Rc;

/// Breadcrumb item click handler.
pub type BreadcrumbClickHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// Separator between breadcrumb items.
#[derive(Clone, Debug)]
enum Separator {
    Icon(Icon),
    Text(SharedString),
}

impl Default for Separator {
    fn default() -> Separator {
        Separator::Icon(Icon::new(IconKind::ChevronRight))
    }
}

/// One breadcrumb entry: a label, an optional click handler, and an
/// optional current-page flag.
#[derive(Clone)]
pub struct BreadcrumbItem {
    label: SharedString,
    on_click: Option<BreadcrumbClickHandler>,
    current: bool,
}

impl std::fmt::Debug for BreadcrumbItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BreadcrumbItem")
            .field("label", &self.label)
            .field("current", &self.current)
            .field("clickable", &self.on_click.is_some())
            .finish_non_exhaustive()
    }
}

impl BreadcrumbItem {
    /// New (non-current) item.
    #[must_use]
    pub fn new(label: impl Into<SharedString>) -> BreadcrumbItem {
        BreadcrumbItem {
            label: label.into(),
            on_click: None,
            current: false,
        }
    }

    /// New current-page item (rendered non-interactively, whatever
    /// click handler is later attached).
    #[must_use]
    pub fn current(label: impl Into<SharedString>) -> BreadcrumbItem {
        BreadcrumbItem {
            label: label.into(),
            on_click: None,
            current: true,
        }
    }

    /// Mark/unmark this item as the current page.
    #[must_use]
    pub fn current_page(mut self, current: bool) -> BreadcrumbItem {
        self.current = current;
        self
    }

    /// Click handler (ignored while the item is current).
    #[must_use]
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> BreadcrumbItem {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Item label.
    #[must_use]
    pub fn label(&self) -> &SharedString {
        &self.label
    }

    /// Whether this item is the current page.
    #[must_use]
    pub const fn is_current(&self) -> bool {
        self.current
    }
}

/// Reusable breadcrumb configuration (static data only; callbacks
/// stay on the builder). Apply with `.config(..)`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BreadcrumbConfig {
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

impl BreadcrumbConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> BreadcrumbConfig {
        BreadcrumbConfig {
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
    pub const fn direction(mut self, value: ParagraphDirection) -> BreadcrumbConfig {
        self.direction = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> BreadcrumbConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> BreadcrumbConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> BreadcrumbConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> BreadcrumbConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config.
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> BreadcrumbConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config.
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> BreadcrumbConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }

    /// Custom visual variant style.
    #[must_use]
    pub const fn custom_variant(mut self, style: Style) -> BreadcrumbConfig {
        self.custom_variant = Some(style);
        self
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for BreadcrumbConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for BreadcrumbConfig {
    fn merged(self, other: BreadcrumbConfig) -> BreadcrumbConfig {
        BreadcrumbConfig {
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

/// Ordered breadcrumb trail.
pub struct Breadcrumb {
    theme: Option<Theme>,
    items: Vec<BreadcrumbItem>,
    separator: Separator,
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

impl std::fmt::Debug for Breadcrumb {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Breadcrumb")
            .field("items", &self.items.len())
            .finish_non_exhaustive()
    }
}

impl Breadcrumb {
    /// New empty breadcrumb (add items with `.item(..)`).
    #[must_use]
    pub fn new() -> Breadcrumb {
        Breadcrumb {
            theme: None,
            items: Vec::new(),
            separator: Separator::default(),
            styles: StyleProps::default(),
            custom_variant_style: None,
            identity: None,
            motion: None,
            effect: None,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Group,
            ),
            direction: ParagraphDirection::Auto,
            responsive_rules: Vec::new(),
        }
    }

    /// Requested writing direction (default `Auto`).
    ///
    /// Resolution samples the item labels in trail order under
    /// `Auto`. Under a resolved RTL direction the trail row is
    /// visually reversed (current page at the left) while
    /// logical trail order is retained, and the separator is
    /// flipped: icon separators use the existing
    /// `Icon::flip_horizontal` mirror; a text separator of
    /// `›`/`>` becomes `‹`/`<` (any other text is left as-is).
    #[must_use]
    pub fn direction(mut self, direction: ParagraphDirection) -> Breadcrumb {
        self.direction = direction;
        self
    }

    /// Resolved writing direction for the current items.
    #[must_use]
    pub fn resolved_direction(&self) -> TextLayoutDirection {
        let samples: Vec<&str> = self.items.iter().map(|item| &**item.label).collect();
        resolve_layout_direction_for_texts(self.direction, &samples)
    }

    /// Viewport responsive rule applied to the whole component
    /// via the shared `Responsive` wrapper (rules apply in
    /// registration order).
    #[must_use]
    pub fn responsive(mut self, condition: ResponsiveCondition, style: Style) -> Breadcrumb {
        self.responsive_rules.push((condition, style));
        self
    }

    /// Append an item.
    #[must_use]
    pub fn item(mut self, item: BreadcrumbItem) -> Breadcrumb {
        self.items.push(item);
        self
    }

    /// Append every item from an iterator, in order.
    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = BreadcrumbItem>) -> Breadcrumb {
        self.items.extend(items);
        self
    }

    /// Separator icon (default: chevron-right).
    #[must_use]
    pub fn separator_icon(mut self, icon: Icon) -> Breadcrumb {
        self.separator = Separator::Icon(icon);
        self
    }

    /// Separator text (e.g. `"/"`), replacing the separator icon.
    #[must_use]
    pub fn separator_text(mut self, text: impl Into<SharedString>) -> Breadcrumb {
        self.separator = Separator::Text(text.into());
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Breadcrumb {
        self.theme = Some(theme);
        self
    }

    /// Reusable style overrides (merged over component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> Breadcrumb {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> Breadcrumb {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> Breadcrumb {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> Breadcrumb {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> Breadcrumb {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Apply a reusable [`BreadcrumbConfig`]: only set fields are
    /// applied; later builders override the config.
    #[must_use]
    pub fn config(mut self, config: BreadcrumbConfig) -> Breadcrumb {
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
    pub fn custom_variant(mut self, style: Style) -> Breadcrumb {
        self.custom_variant_style = Some(style);
        self
    }

    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> Breadcrumb {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<SharedString>) -> Breadcrumb {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(mut self, description: impl Into<SharedString>) -> Breadcrumb {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style.
    #[must_use]
    pub fn focus_visible(mut self, build: impl FnOnce(Style) -> Style) -> Breadcrumb {
        self.accessibility.focus_visible_style = Some(build(Style::new()));
        self
    }

    /// Explicit element identity (item element ids derive from it;
    /// set this when several breadcrumbs share a page).
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Breadcrumb {
        self.identity = Some(id.into());
        self
    }

    /// Stable list key (alias of `.id(..)`).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> Breadcrumb {
        self.identity = Some(key.into());
        self
    }
}

impl Default for Breadcrumb {
    fn default() -> Breadcrumb {
        Breadcrumb::new()
    }
}

impl IntoElement for Breadcrumb {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let comp_id = self.identity.clone();
        let base_id = comp_id
            .clone()
            .unwrap_or_else(|| ElementId::Name(SharedString::from("breadcrumb")));
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let colors = &theme.colors;

        let layout_direction = self.resolved_direction();
        let rtl = layout_direction.is_rtl();
        let mut row = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(tokens.spacing(2.0));
        if rtl {
            // Visual order only; logical trail order is retained.
            row = row.flex_row_reverse();
        }
        for (index, item) in self.items.into_iter().enumerate() {
            if index > 0 {
                // Decorative separator (never registered).
                let separator = match &self.separator {
                    Separator::Icon(icon) => {
                        // Existing mirror mechanism: flip the
                        // (default chevron-right, or any custom)
                        // separator icon horizontally under RTL.
                        let icon = if rtl {
                            (*icon).flip_horizontal()
                        } else {
                            *icon
                        };
                        div()
                            .flex()
                            .items_center()
                            .text_color(colors.get(SemanticColor::MutedForeground))
                            .child(
                                icon.size_px(tokens.spacing(3.5))
                                    .semantic_color(SemanticColor::MutedForeground),
                            )
                            .into_any_element()
                    }
                    Separator::Text(text) => {
                        let text = if rtl && &*text == "\u{203a}" {
                            SharedString::from("\u{2039}")
                        } else if rtl && &*text == ">" {
                            SharedString::from("<")
                        } else {
                            text.clone()
                        };
                        div()
                            .flex()
                            .items_center()
                            .typography_token(
                                tokens,
                                TextSize::Sm,
                                Weight::Normal,
                                LineHeight::Snug,
                            )
                            .text_color(colors.get(SemanticColor::MutedForeground))
                            .child(text)
                            .into_any_element()
                    }
                };
                row = row.child(separator);
            }
            let is_current = item.current;
            let clickable = !is_current && item.on_click.is_some();
            let mut entry = div()
                .id((base_id.clone(), index.to_string()))
                .flex()
                .items_center()
                .typography_token(tokens, TextSize::Sm, Weight::Medium, LineHeight::Snug)
                .cursor(if clickable {
                    CursorStyle::PointingHand
                } else {
                    CursorStyle::Arrow
                })
                .text_color(if is_current {
                    colors.get(SemanticColor::Foreground)
                } else {
                    colors.get(SemanticColor::Link)
                })
                .child(item.label.clone());
            let handler = item.on_click.clone();
            if clickable {
                entry = entry.on_click(move |_event: &ClickEvent, window, cx| {
                    if let Some(handler) = &handler {
                        handler(window, cx);
                    }
                });
            }
            // `AccessibilityInfo` has no `aria-current` field (and no
            // `Navigation`/`Breadcrumb` role) in this crate version:
            // the current item is a Link with `selected` set and a
            // default "current page" description as the closest
            // supported approximation. A dedicated field/role is a
            // registration TODO for the integrator.
            let mut info = crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Link,
            );
            info.name = Some(item.label.clone().into());
            if is_current {
                info.selected = Some(true);
                if info.description.is_none() {
                    info.description = Some(SharedString::from("current page"));
                }
            }
            let semantic_handler: crate::semantic_actions::SemanticActionHandler = {
                let handler = item.on_click.clone();
                Rc::new(move |action, _bounds, window, cx| {
                    use crate::semantic_actions::{ActionError, SemanticAction};
                    if is_current {
                        return Err(ActionError::Unsupported);
                    }
                    match action {
                        SemanticAction::Invoke | SemanticAction::Select => match &handler {
                            Some(handler) => {
                                handler(window, cx);
                                Ok(())
                            }
                            None => Err(ActionError::Unsupported),
                        },
                        _ => Err(ActionError::Unsupported),
                    }
                })
            };
            row = row.child(crate::accessibility::wrap_accessible_with_actions(
                entry.into_any_element(),
                info,
                None,
                semantic_handler,
            ));
        }

        let styled = StyleProps {
            style: self
                .custom_variant_style
                .unwrap_or_default()
                .merge(self.styles.style),
            ..self.styles
        }
        .apply_all(row, &theme, false);
        wrap_responsive_rules(
            crate::accessibility::wrap_accessible(
                crate::motion::wrap_config_motion_effect(
                    styled.into_any_element(),
                    comp_id.as_ref(),
                    motion_cfg,
                    effect_cfg,
                    comp_theme.clone(),
                ),
                self.accessibility.clone(),
                None,
            ),
            comp_theme,
            self.responsive_rules.clone(),
        )
    }
}
