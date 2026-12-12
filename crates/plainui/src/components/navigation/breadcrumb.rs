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
//! Overflow collapsing is count-based (no width measurement):
//! with `.max_visible(Some(n))` set and more items than the
//! effective cap, rendering shows the first item, an ellipsis
//! item, and the last `n - 1` items (the ellipsis is an extra
//! slot beyond the `n` real items shown); the items between are
//! not rendered. See [`Breadcrumb::max_visible`] for the exact
//! semantics, including the clamp for caps below 2. The ellipsis
//! is a [`crate::components::button::Button`] named
//! `"<N> more item(s)"` (N = hidden count); it fires the
//! `.on_overflow_click(..)` handler when one is set and is
//! otherwise inert (semantic `Invoke` returns `Unsupported`,
//! existing `Button` semantics).

use crate::components::button::{Button, ButtonSize, ButtonVariant};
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
    AnyElement, App, ClickEvent, CursorStyle, ElementId, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, SharedString, StatefulInteractiveElement, Styled, Window, div,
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
    /// Maximum number of real breadcrumb items shown before the
    /// middle items collapse behind an ellipsis item
    /// (`None` = unlimited, every item renders). Values below 2
    /// are treated as 2 when applied (first item + ellipsis +
    /// last item is the smallest honest collapse). TOML:
    /// `[components.breadcrumb] max_visible = 4`.
    pub max_visible: Option<usize>,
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
            max_visible: None,
        }
    }

    /// Set the maximum number of real items shown before middle
    /// items collapse behind an ellipsis item (`None` =
    /// unlimited). Values below 2 are treated as 2 when applied.
    #[must_use]
    pub const fn max_visible(mut self, value: Option<usize>) -> BreadcrumbConfig {
        self.max_visible = value;
        self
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
            max_visible: other.max_visible.or(self.max_visible),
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
    max_visible: Option<usize>,
    on_overflow_click: Option<BreadcrumbClickHandler>,
    overflow_focus_handle: Option<FocusHandle>,
}

impl std::fmt::Debug for Breadcrumb {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Breadcrumb")
            .field("items", &self.items.len())
            .field("max_visible", &self.max_visible)
            .field("has_overflow_handler", &self.on_overflow_click.is_some())
            .finish_non_exhaustive()
    }
}

impl Breadcrumb {
    /// New empty breadcrumb (add items with `.item(..)`).
    ///
    /// Auto-applies the active global/scoped
    /// `[components.breadcrumb]` config (`current().breadcrumb`),
    /// including `max_visible`; precedence: built-in defaults →
    /// global/scoped config → explicit `.config(..)` → builders.
    /// (This constructor previously did not auto-apply, unlike
    /// `Switch::new`; the auto-apply is now wired so the config
    /// `max_visible` flows through construction like every other
    /// config field.)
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
            max_visible: None,
            on_overflow_click: None,
            overflow_focus_handle: None,
        }
        .config((*crate::config::current().breadcrumb).clone())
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
        let samples: Vec<&str> = self.items.iter().map(|item| &*item.label).collect();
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

    /// Maximum number of real items shown before middle items
    /// collapse behind an ellipsis item (`None` = unlimited;
    /// default). Exact semantics:
    ///
    /// - Let `effective = max(n, 2)` for `Some(n)` (values 0 and
    ///   1 clamp to 2: first item + ellipsis + last item is the
    ///   smallest collapse that keeps both ends visible).
    /// - Collapsing happens only when `items.len() > effective`.
    /// - When it collapses, the rendered slots are exactly: the
    ///   first item, the ellipsis item, then the last
    ///   `effective - 1` items — i.e. `effective` real items plus
    ///   the ellipsis slot. The hidden count is
    ///   `items.len() - effective` (always ≥ 1 when collapsed).
    /// - The ellipsis is a `Button` (Ghost, extra-small) labelled
    ///   `…` with accessible name `"<hidden> more item"` /
    ///   `"<hidden> more items"`; the configured separator is
    ///   rendered around it exactly as around real items, and
    ///   under RTL the ellipsis keeps its logical position
    ///   (second slot) while the row reversal mirrors the whole
    ///   trail, separator flipping included.
    /// - A current-page item inside the hidden range is not
    ///   rendered (and so loses its "current page" marking);
    ///   keep the current item first/last, or raise the cap, when
    ///   that matters.
    ///
    /// This is a count-based cap, not a width measurement: GPUI
    /// div trees have no build-time width measurement here.
    #[must_use]
    pub fn max_visible(mut self, max: Option<usize>) -> Breadcrumb {
        self.max_visible = max;
        self
    }

    /// Handler fired when the overflow ellipsis item is activated
    /// (mouse click, and semantic `Invoke` — e.g. assistive-tech
    /// or programmatic activation, which funnels through the same
    /// `Button` handler). For keyboard Enter/Space the ellipsis
    /// additionally needs a focus handle (see
    /// `.overflow_focus_handle(..)`); GPUI then delivers the same
    /// click handler for keyboard activation.
    ///
    /// Without a handler the ellipsis is inert but still
    /// registered: mouse clicks do nothing and semantic `Invoke`
    /// returns `ActionError::Unsupported` (existing `Button`
    /// semantics for a handler-less button). Callbacks stay on
    /// the builder (config carries only `max_visible` data).
    #[must_use]
    pub fn on_overflow_click(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Breadcrumb {
        self.on_overflow_click = Some(Rc::new(handler));
        self
    }

    /// Focus handle for the overflow ellipsis item, making it a
    /// keyboard tab stop (create it in the owning view via
    /// `cx.focus_handle()`, the `Button` convention). Without a
    /// handle the ellipsis is not tabbable — the same posture as
    /// the breadcrumb items themselves today and as embedded
    /// `Button`s elsewhere (pagination/calendar) when no handle
    /// is supplied; it remains mouse-activatable (when a handler
    /// is set) and present in the accessibility tree. There is
    /// no item roving/tab-index management: the ellipsis simply
    /// joins the tab order at its trail position when focused.
    #[must_use]
    pub fn overflow_focus_handle(mut self, handle: FocusHandle) -> Breadcrumb {
        self.overflow_focus_handle = Some(handle);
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
        if let Some(max_visible) = config.max_visible {
            self.max_visible = Some(max_visible);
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

    #[allow(clippy::too_many_lines)] // item/overflow assembly + keyboard wiring in one pass
    fn into_element(self) -> AnyElement {
        enum BreadcrumbSlot {
            Item(usize),
            Overflow,
        }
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
        // Overflow plan (count-based; see `max_visible` docs):
        // first item + ellipsis slot + last `effective - 1` items.
        let total = self.items.len();
        let effective_max = self.max_visible.map(|n| n.max(2));
        let (slots, hidden_count): (Vec<BreadcrumbSlot>, usize) = match effective_max {
            Some(effective) if total > effective => {
                let tail_start = total - (effective - 1);
                let mut slots = vec![BreadcrumbSlot::Item(0), BreadcrumbSlot::Overflow];
                slots.extend((tail_start..total).map(BreadcrumbSlot::Item));
                (slots, total - effective)
            }
            _ => ((0..total).map(BreadcrumbSlot::Item).collect(), 0),
        };
        for (position, slot) in slots.into_iter().enumerate() {
            if position > 0 {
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
                        let text = if rtl && text == "\u{203a}" {
                            SharedString::from("\u{2039}")
                        } else if rtl && text == ">" {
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
            let index = match slot {
                BreadcrumbSlot::Overflow => {
                    // Ellipsis item: a real `Button` (semantic
                    // `Invoke` + mouse click funnel into
                    // `on_overflow_click` when set; handler-less
                    // `Invoke` is `Unsupported` — existing `Button`
                    // semantics). Accessible name carries the
                    // hidden count; the visible label is `…`.
                    let accessible_name = if hidden_count == 1 {
                        SharedString::from("1 more item")
                    } else {
                        SharedString::from(format!("{hidden_count} more items"))
                    };
                    let mut overflow_button =
                        Button::with_id((base_id.clone(), "overflow"), "\u{2026}")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Xs)
                            .accessible_label(accessible_name);
                    if let Some(theme) = &self.theme {
                        overflow_button = overflow_button.theme(theme.clone());
                    }
                    if let Some(handle) = &self.overflow_focus_handle {
                        overflow_button = overflow_button.focus_handle(handle.clone());
                    }
                    if let Some(handler) = &self.on_overflow_click {
                        let handler = handler.clone();
                        overflow_button = overflow_button.on_click(move |_event, window, cx| {
                            handler(window, cx);
                        });
                    }
                    row = row.child(overflow_button);
                    continue;
                }
                BreadcrumbSlot::Item(index) => index,
            };
            let item = &self.items[index];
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
            info.name = Some(item.label.clone());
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
