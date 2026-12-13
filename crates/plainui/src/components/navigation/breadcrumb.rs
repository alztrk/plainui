//! Breadcrumb: an ordered trail of link-style items separated by a
//! separator icon/text, with one optional current-page item.
//!
//! Items are plain [`BreadcrumbItem`]s (label + optional click
//! handler); the current-page item is rendered non-interactively
//! and exposed to assistive technology as a link carrying
//! `aria-current="page"` (see [`crate::accessibility::AriaCurrent`]).
//! The root container registers with the
//! [`crate::accessibility::SemanticRole::Navigation`] role and a
//! default `"Breadcrumb"` accessible name (both overridable via the
//! accessibility builders/config).
//!
//! Overflow collapsing has two modes ([`BreadcrumbOverflow`]):
//!
//! - `Count` (default): the existing behaviour — with
//!   `.max_visible(Some(n))` set and more items than the effective
//!   cap, rendering shows the first item, an ellipsis item, and the
//!   last `n - 1` items. See [`Breadcrumb::max_visible`] for the
//!   exact semantics, including the clamp for caps below 2.
//! - `Responsive`: additionally collapses middle items based on the
//!   *measured* container width (item labels are measured with the
//!   window text system via `shape_line`, plus the separator/gap
//!   budget), converging within one extra frame and stable while the
//!   width stays within a 1 px deadband. `max_visible` applies as an
//!   additional cap on the number of visible items.
//!
//! The ellipsis is a [`crate::components::button::Button`] named
//! `"<N> more item(s)"` (N = hidden count). When a custom
//! `.on_overflow_click(..)` handler is registered it wins (the
//! button fires it directly). Otherwise — with collapsing active —
//! the ellipsis doubles as the trigger of a built-in
//! `DropdownMenu<usize>` listing the hidden items in logical trail
//! order; selecting an entry invokes that item's click handler
//! (hidden current-page or handler-less items are listed disabled).
//! `.overflow_menu(false)` disables the built-in menu, restoring a
//! plain inert ellipsis.

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::overlay_components::{DropdownMenu, DropdownMenuHandle, MenuItem};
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
    AnyElement, App, Bounds, ClickEvent, CursorStyle, DefiniteLength, Element, ElementId,
    FocusHandle, GlobalElementId, Hsla, InspectorElementId, InteractiveElement, IntoElement,
    LayoutId, Length, ParentElement, Pixels, SharedString, StatefulInteractiveElement, Styled,
    TextRun, Window, div, px,
};
use std::ops::Range;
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

/// Overflow collapsing mode.
///
/// `Count` (default) keeps the historical count-based cap
/// (`.max_visible`); `Responsive` additionally collapses middle
/// items that do not fit the measured container width (with
/// `max_visible` applied as an extra upper bound).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BreadcrumbOverflow {
    /// Count-based collapsing only (`max_visible`).
    #[default]
    Count,
    /// Width-aware collapsing against the measured container
    /// (`max_visible` still caps the visible item count).
    Responsive,
}

impl BreadcrumbOverflow {
    /// All modes.
    pub const ALL: [BreadcrumbOverflow; 2] =
        [BreadcrumbOverflow::Count, BreadcrumbOverflow::Responsive];

    /// Stable machine name (config/TOML).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            BreadcrumbOverflow::Count => "count",
            BreadcrumbOverflow::Responsive => "responsive",
        }
    }

    /// Parse a machine name (`count`, `responsive`).
    #[must_use]
    pub fn from_name(name: &str) -> Option<BreadcrumbOverflow> {
        Some(match name.trim().to_lowercase().as_str() {
            "count" => BreadcrumbOverflow::Count,
            "responsive" => BreadcrumbOverflow::Responsive,
            _ => return None,
        })
    }
}

/// Pure overflow plan produced by [`compute_width_overflow`]:
/// which middle items collapse behind the ellipsis slot.
///
/// Visible items are `0..visible_prefix`, then (when
/// `hidden_range` is non-empty) the ellipsis slot, then
/// `tail_start..items.len()`. An empty `hidden_range` means no
/// collapsing at all (every item renders).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct WidthOverflowPlan {
    /// Leading always-visible items (0, or 1 when collapsing).
    pub visible_prefix: usize,
    /// Collapsed middle range (empty = no collapsing).
    pub hidden_range: Range<usize>,
    /// First index of the visible tail (when collapsing).
    pub tail_start: usize,
}

impl WidthOverflowPlan {
    /// Plan for a collapsed layout: first item + ellipsis + the
    /// visible tail `tail_start..`.
    fn collapsed(tail_start: usize) -> WidthOverflowPlan {
        WidthOverflowPlan {
            visible_prefix: 1,
            hidden_range: 1..tail_start,
            tail_start,
        }
    }

    /// Whether any items collapse behind the ellipsis.
    pub(crate) fn is_collapsed(&self) -> bool {
        !self.hidden_range.is_empty()
    }
}

/// Count-based overflow plan (the historical `max_visible`
/// semantics): first item + ellipsis + last `effective - 1` items.
pub(crate) fn count_overflow_plan(total: usize, max_visible: Option<usize>) -> WidthOverflowPlan {
    match max_visible.map(|n| n.max(2)) {
        Some(effective) if total > effective => {
            WidthOverflowPlan::collapsed(total - (effective - 1))
        }
        _ => WidthOverflowPlan::default(),
    }
}

/// Pure width-budget solver: which middle items collapse so the
/// trail fits `available_width`.
///
/// - Everything fits (`items.len() <= 2` or the full row budget
///   fits): no collapsing.
/// - Otherwise the mandatory core is item `0`, the ellipsis button,
///   and item `n - 1`; the tail then grows backwards from `n - 2`
///   towards `1` while each `item_width + separator + 2*gap` fits
///   the remaining budget (later items — closest to the current
///   page — keep priority).
/// - A `max_visible` cap (min 2) additionally bounds the number of
///   *real* visible items, even when the width budget would allow
///   more.
/// - Very narrow containers keep the mandatory core (no
///   zero-item plan); rendering clips the first/last labels.
#[must_use]
pub(crate) fn compute_width_overflow(
    item_widths: &[f32],
    available_width: f32,
    ellipsis_width: f32,
    separator_width: f32,
    gap: f32,
    max_visible: Option<usize>,
) -> WidthOverflowPlan {
    let count = item_widths.len();
    if count <= 2 {
        return WidthOverflowPlan::default();
    }
    let unit = separator_width + 2.0 * gap;
    let cap = max_visible.map_or(usize::MAX, |n| n.max(2));
    let full_width = item_widths.iter().sum::<f32>() + (count - 1) as f32 * unit;
    if full_width <= available_width {
        if count <= cap {
            return WidthOverflowPlan::default();
        }
        // Width allows everything, but the count cap still applies.
        return WidthOverflowPlan::collapsed(count - (cap - 1));
    }
    // Mandatory core: first item + ellipsis + last item, each
    // separated by (separator + 2 gaps).
    let core = item_widths[0] + ellipsis_width + item_widths[count - 1] + 2.0 * unit;
    let mut used = core;
    let mut tail_start = count - 1;
    let mut visible = 2_usize;
    for index in (1..count - 1).rev() {
        if visible >= cap {
            break;
        }
        let cost = item_widths[index] + unit;
        if used + cost <= available_width {
            used += cost;
            tail_start = index;
            visible += 1;
        } else {
            break;
        }
    }
    WidthOverflowPlan::collapsed(tail_start)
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
    /// Overflow collapsing mode (`None` keeps the builder's).
    /// TOML: `[components.breadcrumb] overflow = "responsive"`.
    pub overflow: Option<BreadcrumbOverflow>,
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
            overflow: None,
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

    /// Set the overflow collapsing mode (see [`BreadcrumbOverflow`]).
    #[must_use]
    pub const fn overflow(mut self, value: BreadcrumbOverflow) -> BreadcrumbConfig {
        self.overflow = Some(value);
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
            overflow: other.overflow.or(self.overflow),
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
    overflow: BreadcrumbOverflow,
    on_overflow_click: Option<BreadcrumbClickHandler>,
    overflow_focus_handle: Option<FocusHandle>,
    overflow_menu: bool,
    overflow_menu_handle: Option<DropdownMenuHandle>,
}

impl std::fmt::Debug for Breadcrumb {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Breadcrumb")
            .field("items", &self.items.len())
            .field("max_visible", &self.max_visible)
            .field("overflow", &self.overflow)
            .field("has_overflow_handler", &self.on_overflow_click.is_some())
            .finish_non_exhaustive()
    }
}

impl Breadcrumb {
    /// New empty breadcrumb (add items with `.item(..)`).
    ///
    /// Auto-applies the active global/scoped
    /// `[components.breadcrumb]` config (`current().breadcrumb`),
    /// including `max_visible` and `overflow`; precedence:
    /// built-in defaults → global/scoped config → explicit
    /// `.config(..)` → builders. The root registers with the
    /// `Navigation` semantic role and a default `"Breadcrumb"`
    /// accessible name (both overridable).
    #[must_use]
    pub fn new() -> Breadcrumb {
        let mut accessibility = crate::accessibility::AccessibilityInfo::for_role(
            crate::accessibility::SemanticRole::Navigation,
        );
        accessibility.name = Some(SharedString::from("Breadcrumb"));
        Breadcrumb {
            theme: None,
            items: Vec::new(),
            separator: Separator::default(),
            styles: StyleProps::default(),
            custom_variant_style: None,
            identity: None,
            motion: None,
            effect: None,
            accessibility,
            direction: ParagraphDirection::Auto,
            responsive_rules: Vec::new(),
            max_visible: None,
            overflow: BreadcrumbOverflow::Count,
            on_overflow_click: None,
            overflow_focus_handle: None,
            overflow_menu: true,
            overflow_menu_handle: None,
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
    ///   rendered (and so loses its `aria-current` marking);
    ///   keep the current item first/last, or raise the cap, when
    ///   that matters.
    ///
    /// Under [`BreadcrumbOverflow::Responsive`] this is a cap on
    /// the number of visible items in addition to the width
    /// budget; under `Count` (default) it is the only collapsing
    /// trigger (count-based, no width measurement).
    #[must_use]
    pub fn max_visible(mut self, max: Option<usize>) -> Breadcrumb {
        self.max_visible = max;
        self
    }

    /// Overflow collapsing mode (see [`BreadcrumbOverflow`]).
    ///
    /// `Count` (default) collapses by `.max_visible` only.
    /// `Responsive` wraps the trail in a measuring element that
    /// collapses middle items which do not fit the container
    /// width (see the module docs for the convergence and
    /// deadband behaviour).
    #[must_use]
    pub fn overflow(mut self, mode: BreadcrumbOverflow) -> Breadcrumb {
        self.overflow = mode;
        self
    }

    /// Shortcut for [`Breadcrumb::overflow`]: `true` enables
    /// width-aware collapsing, `false` restores count-based only.
    #[must_use]
    pub fn responsive_overflow(mut self, enabled: bool) -> Breadcrumb {
        self.overflow = if enabled {
            BreadcrumbOverflow::Responsive
        } else {
            BreadcrumbOverflow::Count
        };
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
    /// Registering a handler takes priority over the built-in
    /// overflow menu (see the module docs): the ellipsis fires the
    /// handler directly and no `DropdownMenu` is mounted. Without
    /// a handler the ellipsis opens the built-in overflow menu
    /// listing the hidden items (or is inert when
    /// `.overflow_menu(false)` is set). Callbacks stay on the
    /// builder (config carries only `max_visible`/`overflow`
    /// data).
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
    /// is set or the built-in menu is enabled) and present in the
    /// accessibility tree. When the built-in overflow menu is
    /// active, the handle is wired both into the trigger button
    /// and the menu's trigger focus.
    #[must_use]
    pub fn overflow_focus_handle(mut self, handle: FocusHandle) -> Breadcrumb {
        self.overflow_focus_handle = Some(handle);
        self
    }

    /// Enable/disable the built-in overflow `DropdownMenu`
    /// (default enabled). Disabling restores a plain ellipsis
    /// button: a custom `.on_overflow_click` handler (when set)
    /// still fires; otherwise the ellipsis is inert.
    #[must_use]
    pub fn overflow_menu(mut self, enabled: bool) -> Breadcrumb {
        self.overflow_menu = enabled;
        self
    }

    /// Shared open/close handle for the built-in overflow menu
    /// (uncontrolled mode: the handle value wins over internal
    /// state, layer-driven changes are written back to it).
    /// Ignored when a custom `.on_overflow_click` handler is
    /// registered or the menu is disabled.
    #[must_use]
    pub fn overflow_menu_handle(mut self, handle: DropdownMenuHandle) -> Breadcrumb {
        self.overflow_menu_handle = Some(handle);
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
        if let Some(overflow) = config.overflow {
            self.overflow = overflow;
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

/// Everything needed to (re)build the breadcrumb row for a plan.
/// Ownership moves into [`BreadcrumbResponsiveElement`], which
/// rebuilds the row per frame against the current overflow plan.
struct BreadcrumbParts {
    items: Vec<BreadcrumbItem>,
    separator: Separator,
    styles: StyleProps,
    custom_variant_style: Option<Style>,
    identity: Option<ElementId>,
    base_id: ElementId,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: crate::accessibility::AccessibilityInfo,
    responsive_rules: Vec<(ResponsiveCondition, Style)>,
    max_visible: Option<usize>,
    overflow: BreadcrumbOverflow,
    on_overflow_click: Option<BreadcrumbClickHandler>,
    overflow_focus_handle: Option<FocusHandle>,
    overflow_menu: bool,
    overflow_menu_handle: Option<DropdownMenuHandle>,
    theme: Option<Theme>,
    rtl: bool,
}

/// One rendered trail slot.
enum BreadcrumbSlot {
    Item(usize),
    Overflow,
}

/// Visible slots for a plan (logical trail order; RTL only
/// reverses the visual row, never this order).
fn slots_from_plan(total: usize, plan: &WidthOverflowPlan) -> Vec<BreadcrumbSlot> {
    if plan.hidden_range.is_empty() {
        (0..total).map(BreadcrumbSlot::Item).collect()
    } else {
        let mut slots = vec![BreadcrumbSlot::Item(0), BreadcrumbSlot::Overflow];
        slots.extend((plan.tail_start..total).map(BreadcrumbSlot::Item));
        slots
    }
}

/// Decorative separator element (never registered).
fn separator_element(separator: &Separator, rtl: bool, theme: &Theme) -> AnyElement {
    let tokens = &theme.tokens;
    let colors = &theme.colors;
    match separator {
        Separator::Icon(icon) => {
            // Existing mirror mechanism: flip the (default
            // chevron-right, or any custom) separator icon
            // horizontally under RTL.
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
                .typography_token(tokens, TextSize::Sm, Weight::Normal, LineHeight::Snug)
                .text_color(colors.get(SemanticColor::MutedForeground))
                .child(text)
                .into_any_element()
        }
    }
}

/// One trail item entry (styled div + link semantics + actions).
fn item_element(
    parts: &BreadcrumbParts,
    index: usize,
    collapsed: bool,
    theme: &Theme,
) -> AnyElement {
    let item = &parts.items[index];
    let is_current = item.current;
    let clickable = !is_current && item.on_click.is_some();
    let mut entry = div()
        .id((parts.base_id.clone(), index.to_string()))
        .flex()
        .items_center()
        .typography_token(
            &theme.tokens,
            TextSize::Sm,
            Weight::Medium,
            LineHeight::Snug,
        )
        .cursor(if clickable {
            CursorStyle::PointingHand
        } else {
            CursorStyle::Arrow
        })
        .text_color(if is_current {
            theme.colors.get(SemanticColor::Foreground)
        } else {
            theme.colors.get(SemanticColor::Link)
        })
        .child(item.label.clone());
    // Very narrow containers keep the mandatory core
    // (first/last item); their labels may exceed the budget, so
    // they clip instead of forcing the row wider.
    if collapsed && (index == 0 || index == parts.items.len() - 1) {
        entry = entry.min_w(px(0.0)).overflow_hidden();
    }
    let handler = item.on_click.clone();
    if clickable {
        entry = entry.on_click(move |_event: &ClickEvent, window, cx| {
            if let Some(handler) = &handler {
                handler(window, cx);
            }
        });
    }
    // `aria-current="page"` on the current item (the standard
    // semantic; no synthetic selected state or description).
    let mut info =
        crate::accessibility::AccessibilityInfo::for_role(crate::accessibility::SemanticRole::Link);
    info.name = Some(item.label.clone());
    if is_current {
        info.current = Some(crate::accessibility::AriaCurrent::Page);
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
    crate::accessibility::wrap_accessible_with_actions(
        entry.into_any_element(),
        info,
        None,
        semantic_handler,
    )
}

/// Ellipsis slot: plain button (custom handler), or the trigger
/// of the built-in overflow `DropdownMenu<usize>`.
fn overflow_element(parts: &BreadcrumbParts, plan: &WidthOverflowPlan) -> AnyElement {
    let hidden_count = plan.hidden_range.len();
    let accessible_name = if hidden_count == 1 {
        SharedString::from("1 more item")
    } else {
        SharedString::from(format!("{hidden_count} more items"))
    };
    let mut overflow_button = Button::with_id((parts.base_id.clone(), "overflow"), "\u{2026}")
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::Xs)
        .accessible_label(accessible_name);
    if let Some(theme) = &parts.theme {
        overflow_button = overflow_button.theme(theme.clone());
    }
    if let Some(handle) = &parts.overflow_focus_handle {
        overflow_button = overflow_button.focus_handle(handle.clone());
    }
    // Priority rule: an explicitly registered handler restores
    // the historical single-button behaviour.
    if let Some(handler) = &parts.on_overflow_click {
        let handler = handler.clone();
        return overflow_button
            .on_click(move |_event, window, cx| {
                handler(window, cx);
            })
            .into_any_element();
    }
    if !parts.overflow_menu {
        return overflow_button.into_any_element();
    }
    // Built-in overflow menu over the hidden items.
    let mut menu = match &parts.overflow_menu_handle {
        Some(handle) => DropdownMenu::uncontrolled(handle.clone()),
        None => DropdownMenu::new(),
    };
    menu = menu
        .trigger(overflow_button)
        .id((parts.base_id.clone(), "overflow-menu"));
    if let Some(theme) = &parts.theme {
        menu = menu.theme(theme.clone());
    }
    if let Some(handle) = &parts.overflow_focus_handle {
        menu = menu.trigger_focus(handle.clone());
    }
    let hidden_items = parts.items.clone();
    menu = menu.on_select(move |index: usize, window, cx| {
        if let Some(item) = hidden_items.get(index)
            && let Some(handler) = &item.on_click
        {
            handler(window, cx);
        }
    });
    for index in plan.hidden_range.clone() {
        let item = &parts.items[index];
        let mut menu_item = MenuItem::new(index, item.label.clone());
        // Current-page and handler-less entries are informational
        // only; the menu lists them disabled instead of hiding.
        if item.current || item.on_click.is_none() {
            menu_item = menu_item.disabled(true);
        }
        menu = menu.item(menu_item);
    }
    menu.into_any_element()
}

/// Build the fully styled breadcrumb row (styling, motion/effect,
/// accessibility and responsive wrappers included) for a plan.
#[allow(clippy::too_many_lines)] // slot assembly + styling pipeline in one pass
fn breadcrumb_row(parts: &BreadcrumbParts, plan: &WidthOverflowPlan) -> AnyElement {
    let theme = resolve_theme(parts.theme.clone());
    let tokens = &theme.tokens;
    let collapsed = plan.is_collapsed();
    let mut row = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(tokens.spacing(2.0));
    if parts.rtl {
        // Visual order only; logical trail order is retained.
        row = row.flex_row_reverse();
    }
    let total = parts.items.len();
    for (position, slot) in slots_from_plan(total, plan).into_iter().enumerate() {
        if position > 0 {
            row = row.child(separator_element(&parts.separator, parts.rtl, &theme));
        }
        match slot {
            BreadcrumbSlot::Overflow => {
                row = row.child(overflow_element(parts, plan));
            }
            BreadcrumbSlot::Item(index) => {
                row = row.child(item_element(parts, index, collapsed, &theme));
            }
        }
    }

    let styled = StyleProps {
        style: parts
            .custom_variant_style
            .unwrap_or_default()
            .merge(parts.styles.style),
        ..parts.styles
    }
    .apply_all(row, &theme, false);
    wrap_responsive_rules(
        crate::accessibility::wrap_accessible(
            crate::motion::wrap_config_motion_effect(
                styled.into_any_element(),
                parts.identity.as_ref(),
                parts.motion,
                parts.effect,
                parts.theme.clone(),
            ),
            parts.accessibility.clone(),
            None,
        ),
        parts.theme.clone(),
        parts.responsive_rules.clone(),
    )
}

impl IntoElement for Breadcrumb {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let rtl = self.resolved_direction().is_rtl();
        let base_id = self
            .identity
            .clone()
            .unwrap_or_else(|| ElementId::Name(SharedString::from("breadcrumb")));
        let parts = BreadcrumbParts {
            items: self.items,
            separator: self.separator,
            styles: self.styles,
            custom_variant_style: self.custom_variant_style,
            identity: self.identity,
            base_id,
            motion: self.motion,
            effect: self.effect,
            accessibility: self.accessibility,
            responsive_rules: self.responsive_rules,
            max_visible: self.max_visible,
            overflow: self.overflow,
            on_overflow_click: self.on_overflow_click,
            overflow_focus_handle: self.overflow_focus_handle,
            overflow_menu: self.overflow_menu,
            overflow_menu_handle: self.overflow_menu_handle,
            theme: self.theme,
            rtl,
        };
        match parts.overflow {
            BreadcrumbOverflow::Count => {
                let plan = count_overflow_plan(parts.items.len(), parts.max_visible);
                breadcrumb_row(&parts, &plan)
            }
            BreadcrumbOverflow::Responsive => {
                BreadcrumbResponsiveElement::new(parts).into_any_element()
            }
        }
    }
}

/// Text measurement for the width budget: shaped width of one
/// label in the theme's item typography (size, weight, family).
fn shaped_text_width(
    window: &Window,
    theme: &Theme,
    text: &SharedString,
    size: TextSize,
    weight: Weight,
) -> f32 {
    let font_size = theme.tokens.font_size(size);
    let mut font = window.text_style().font();
    if let Some(family) = &theme.tokens.typography.font_family {
        font.family = family.clone();
    }
    font.weight = weight.to_gpui();
    let run = TextRun {
        len: text.len(),
        font,
        color: Hsla::default(),
        background_color: None,
        underline: None,
        strikethrough: None,
        letter_spacing: px(0.0),
        word_spacing: px(0.0),
        overline: None,
        text_shadow: None,
    };
    f32::from(
        window
            .text_system()
            .shape_line(text.clone(), font_size, &[run], None)
            .width,
    )
}

/// Separator width for the budget: icon separators are
/// token-sized (3.5 spacing steps); text separators shape their
/// text at the separator typography.
fn measured_separator_width(window: &Window, theme: &Theme, separator: &Separator) -> f32 {
    match separator {
        Separator::Icon(_) => f32::from(theme.tokens.spacing(3.5)),
        Separator::Text(text) => {
            shaped_text_width(window, theme, text, TextSize::Sm, Weight::Normal)
        }
    }
}

/// Ellipsis button width for the budget: shaped `…` at the Xs
/// button typography plus its horizontal padding and 1px borders
/// on both sides.
fn measured_ellipsis_width(window: &Window, theme: &Theme) -> f32 {
    let label = SharedString::from("\u{2026}");
    let text = shaped_text_width(window, theme, &label, TextSize::Xs, Weight::Medium);
    text + 2.0 * f32::from(theme.tokens.spacing(2.0)) + 2.0
}

/// Row gap (one `tokens.spacing(2.0)` between adjacent slots).
fn breadcrumb_gap(theme: &Theme) -> f32 {
    f32::from(theme.tokens.spacing(2.0))
}

/// Horizontal chrome (padding + border) of the component's own
/// resolved style; subtracted from the measured container width
/// before solving the budget.
fn horizontal_style_chrome(parts: &BreadcrumbParts) -> f32 {
    let style = parts
        .custom_variant_style
        .unwrap_or_default()
        .merge(parts.styles.style);
    let side = |all: Option<Pixels>, x: Option<Pixels>, one: Option<Pixels>| -> f32 {
        one.or(x).or(all).map_or(0.0, f32::from)
    };
    let padding = side(style.padding, style.padding_x, style.padding_left)
        + side(style.padding, style.padding_x, style.padding_right);
    let border = style
        .border_left
        .or(style.border_width)
        .map_or(0.0, f32::from)
        + style
            .border_right
            .or(style.border_width)
            .map_or(0.0, f32::from);
    padding + border
}

/// Signature invalidating cached measurements when labels or the
/// item font size change.
fn measurement_signature(parts: &BreadcrumbParts, font_size: Pixels) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    for item in &parts.items {
        item.label.hash(&mut hasher);
    }
    match &parts.separator {
        Separator::Icon(_) => hasher.write_u8(1),
        Separator::Text(text) => {
            hasher.write_u8(2);
            text.hash(&mut hasher);
        }
    }
    f32::from(font_size).to_bits().hash(&mut hasher);
    hasher.finish()
}

/// Per-instance responsive overflow state, stored via
/// `Window::with_element_state` keyed by the element's global id.
#[derive(Debug, Default)]
struct BreadcrumbResponsiveState {
    /// Last measured container width (1 px deadband on updates).
    last_container_width: Option<f32>,
    /// Measurement signature (labels + font size); a change
    /// re-measures the cached widths below.
    signature: u64,
    /// Measured item label widths.
    item_widths: Vec<f32>,
    /// Measured separator width.
    separator_width: f32,
    /// Measured ellipsis button width.
    ellipsis_width: f32,
    /// Plan the state last converged on.
    last_plan: WidthOverflowPlan,
}

/// Measuring wrapper element for `BreadcrumbOverflow::Responsive`:
/// lays out the fully built row against the previous frame's
/// container width, measures the real width in prepaint, and
/// requests a follow-up frame only when the plan changes
/// (single-frame convergence, no idle refreshes — see the
/// `Observed`/`ContainerMeasure` wrappers for the same pattern).
pub(crate) struct BreadcrumbResponsiveElement {
    parts: BreadcrumbParts,
    id_hint: ElementId,
    child: AnyElement,
    drawn_plan: WidthOverflowPlan,
}

impl BreadcrumbResponsiveElement {
    /// Wrap the breadcrumb parts; the first frame renders the
    /// full trail (no container width known yet).
    #[must_use]
    fn new(parts: BreadcrumbParts) -> BreadcrumbResponsiveElement {
        let id_hint = (parts.base_id.clone(), "responsive").into();
        let plan = WidthOverflowPlan::default();
        let child = breadcrumb_row(&parts, &plan);
        BreadcrumbResponsiveElement {
            parts,
            id_hint,
            child,
            drawn_plan: plan,
        }
    }

    /// Re-measure the cached widths when the signature changed,
    /// then solve the plan for `width` (`None` = not yet
    /// measured; renders the full trail).
    fn plan_for_width(
        &self,
        state: &mut BreadcrumbResponsiveState,
        window: &Window,
        width: Option<f32>,
    ) -> WidthOverflowPlan {
        let theme = resolve_theme(self.parts.theme.clone());
        let font_size = theme.tokens.font_size(TextSize::Sm);
        let signature = measurement_signature(&self.parts, font_size);
        if state.signature != signature {
            state.item_widths = self
                .parts
                .items
                .iter()
                .map(|item| {
                    shaped_text_width(window, &theme, &item.label, TextSize::Sm, Weight::Medium)
                })
                .collect();
            state.separator_width = measured_separator_width(window, &theme, &self.parts.separator);
            state.ellipsis_width = measured_ellipsis_width(window, &theme);
            state.signature = signature;
        }
        width.map_or_else(WidthOverflowPlan::default, |w| {
            compute_width_overflow(
                &state.item_widths,
                (w - horizontal_style_chrome(&self.parts)).max(0.0),
                state.ellipsis_width,
                state.separator_width,
                breadcrumb_gap(&theme),
                self.parts.max_visible,
            )
        })
    }
}

impl Element for BreadcrumbResponsiveElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id_hint.clone())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        // Rebuild the row against the last measured width when
        // the converged plan differs from the drawn one.
        if let Some(global_id) = id {
            let plan = window.with_element_state::<BreadcrumbResponsiveState, WidthOverflowPlan>(
                global_id,
                |state, window| {
                    let mut state = state.unwrap_or_default();
                    let width = state.last_container_width;
                    let plan = self.plan_for_width(&mut state, window, width);
                    (plan, state)
                },
            );
            if plan != self.drawn_plan {
                self.child = breadcrumb_row(&self.parts, &plan);
                self.drawn_plan = plan;
            }
        }
        let child_layout = self.child.request_layout(window, cx);
        let style = gpui::Style {
            position: gpui::Position::Relative,
            display: gpui::Display::Flex,
            size: gpui::Size {
                width: Length::Definite(DefiniteLength::Fraction(1.0)),
                height: Length::Auto,
            },
            ..gpui::Style::default()
        };
        (window.request_layout(style, [child_layout], cx), ())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        crate::lifecycle::touch_frame(window);
        let width = f32::from(bounds.size.width);
        let mut schedule_frame = false;
        if let Some(global_id) = id {
            let needs_frame = window.with_element_state::<BreadcrumbResponsiveState, bool>(
                global_id,
                |state, window| {
                    let mut state = state.unwrap_or_default();
                    let plan = self.plan_for_width(&mut state, window, Some(width));
                    let plan_changed = plan != state.last_plan;
                    let width_changed = state
                        .last_container_width
                        .is_none_or(|last| (last - width).abs() > 1.0);
                    if width_changed {
                        state.last_container_width = Some(width);
                    }
                    if plan_changed {
                        state.last_plan = plan;
                    }
                    (width_changed || plan_changed, state)
                },
            );
            schedule_frame = needs_frame;
        }
        self.child.prepaint(window, cx);
        if schedule_frame {
            // request_animation_frame (coalesced), not refresh():
            // refresh() is a no-op while drawing in GPUI.
            crate::motion::request_frame_coalesced(window);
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
        self.child.paint(window, cx);
    }
}

#[cfg(test)]
mod tests;
