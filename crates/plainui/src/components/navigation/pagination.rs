//! Pagination: previous/next buttons plus a windowed run of page
//! buttons with ellipsis gaps, controlled or uncontrolled via a
//! shared [`PaginationHandle`].
//!
//! All page values are **0-based indices** (same convention as
//! [`super::tabs::Tabs`]); displayed page numbers are `index + 1`.
//! Selection decisions (disabled/clamping/navigation) go through
//! the shared `SelectionBehavior` with wrapping disabled, so
//! arrow keys stop at the first/last page instead of wrapping.

use crate::components::button::{Button, ButtonVariant};
use crate::icons::{Icon, IconKind};
use crate::responsive::{
    ResponsiveCondition, TextLayoutDirection, resolve_layout_direction, wrap_responsive_rules,
};
use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::text_engine::ParagraphDirection;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, TextSize, Weight};
use gpui::{
    AnyElement, App, ElementId, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, SharedString, Styled, Window, div,
};
use std::cell::Cell;
use std::rc::Rc;

/// Page change handler receiving the new 0-based page index.
pub type PageChangeHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

/// Shared uncontrolled state for [`Pagination::uncontrolled`]:
/// stores the 0-based current page index.
#[derive(Clone, Debug)]
pub struct PaginationHandle(pub Rc<Cell<usize>>);

impl PaginationHandle {
    /// New handle at `page` (0-based, clamped when rendered).
    #[must_use]
    pub fn new(page: usize) -> PaginationHandle {
        PaginationHandle(Rc::new(Cell::new(page)))
    }

    /// Current 0-based page index.
    #[must_use]
    pub fn get(&self) -> usize {
        self.0.get()
    }

    /// Set current 0-based page index.
    pub fn set(&self, page: usize) {
        self.0.set(page);
    }
}

/// One slot in the rendered page run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageSlot {
    /// A page button (0-based index).
    Page(usize),
    /// An ellipsis gap (left or right, by position).
    Ellipsis,
}

/// Centered windowing: `boundaries` pages at each end plus a window
/// of `2 * siblings + 1` pages centred on `current` (expanded at
/// the edges so the window keeps its width), with single missing
/// pages shown instead of an ellipsis. Pure data — no rendering.
#[must_use]
pub fn page_window(
    total: usize,
    current: usize,
    siblings: usize,
    boundaries: usize,
) -> Vec<PageSlot> {
    if total == 0 {
        return Vec::new();
    }
    let current = current.min(total - 1);
    let siblings = siblings.max(1);
    let boundaries = boundaries.max(1);
    let width = (2 * siblings + 1).min(total);
    let mut start = current.saturating_sub(siblings);
    let mut end = (current + siblings).min(total - 1);
    if start == 0 {
        end = end.max(width - 1);
    }
    if end == total - 1 {
        start = start.min(total.saturating_sub(width));
    }
    let mut pages: Vec<usize> = Vec::new();
    for page in 0..boundaries.min(total) {
        pages.push(page);
    }
    for page in start..=end {
        if !pages.contains(&page) {
            pages.push(page);
        }
    }
    for page in total.saturating_sub(boundaries)..total {
        if !pages.contains(&page) {
            pages.push(page);
        }
    }
    pages.sort_unstable();
    pages.dedup();
    let mut slots: Vec<PageSlot> = Vec::new();
    let mut prev: Option<usize> = None;
    for page in pages {
        if let Some(prev_page) = prev {
            let gap = page - prev_page;
            if gap == 2 {
                slots.push(PageSlot::Page(prev_page + 1));
            } else if gap > 2 {
                slots.push(PageSlot::Ellipsis);
            }
        }
        slots.push(PageSlot::Page(page));
        prev = Some(page);
    }
    slots
}

/// Reusable pagination configuration (static data only).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PaginationConfig {
    /// Pages shown on each side of the current page.
    pub siblings: Option<usize>,
    /// Pages pinned at each end of the run.
    pub boundaries: Option<usize>,
    /// Disabled state (whole control).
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
    /// Hide the page-number run at/below the `sm` breakpoint.
    pub responsive_collapse: Option<bool>,
}

impl PaginationConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> PaginationConfig {
        PaginationConfig {
            siblings: None,
            boundaries: None,
            disabled: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
            direction: None,
            responsive_collapse: None,
        }
    }

    /// Set requested writing direction.
    #[must_use]
    pub const fn direction(mut self, value: ParagraphDirection) -> PaginationConfig {
        self.direction = Some(value);
        self
    }

    /// Set responsive collapse of the page-number run.
    #[must_use]
    pub const fn responsive_collapse(mut self, value: bool) -> PaginationConfig {
        self.responsive_collapse = Some(value);
        self
    }

    /// Pages shown on each side of the current page.
    #[must_use]
    pub const fn siblings(mut self, value: usize) -> PaginationConfig {
        self.siblings = Some(value);
        self
    }

    /// Pages pinned at each end of the run.
    #[must_use]
    pub const fn boundaries(mut self, value: usize) -> PaginationConfig {
        self.boundaries = Some(value);
        self
    }

    /// Set disabled.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> PaginationConfig {
        self.disabled = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> PaginationConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> PaginationConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> PaginationConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> PaginationConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config.
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> PaginationConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config.
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> PaginationConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }

    /// Custom visual variant style.
    #[must_use]
    pub const fn custom_variant(mut self, style: Style) -> PaginationConfig {
        self.custom_variant = Some(style);
        self
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for PaginationConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for PaginationConfig {
    fn merged(self, other: PaginationConfig) -> PaginationConfig {
        PaginationConfig {
            siblings: other.siblings.or(self.siblings),
            boundaries: other.boundaries.or(self.boundaries),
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
            responsive_collapse: other.responsive_collapse.or(self.responsive_collapse),
        }
    }
}

/// Controlled/uncontrolled pagination control.
pub struct Pagination {
    theme: Option<Theme>,
    total_pages: usize,
    current: usize,
    handle: Option<PaginationHandle>,
    siblings: usize,
    boundaries: usize,
    disabled: bool,
    focus_handle: Option<FocusHandle>,
    on_change: Option<PageChangeHandler>,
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
    responsive_collapse: bool,
    responsive_rules: Vec<(ResponsiveCondition, Style)>,
}

impl std::fmt::Debug for Pagination {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Pagination")
            .field("total_pages", &self.total_pages)
            .field("current", &self.effective_current())
            .field("uncontrolled", &self.handle.is_some())
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl Pagination {
    /// New controlled pagination: `total_pages` pages, current page
    /// `current` (0-based, clamped when rendered).
    #[must_use]
    pub fn new(total_pages: usize, current: usize) -> Pagination {
        Pagination {
            theme: None,
            total_pages,
            current,
            handle: None,
            siblings: 1,
            boundaries: 1,
            disabled: false,
            focus_handle: None,
            on_change: None,
            styles: StyleProps::new(),
            custom_variant_style: None,
            identity: None,
            motion: None,
            effect: None,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Group,
            ),
            direction: ParagraphDirection::Auto,
            responsive_collapse: false,
            responsive_rules: Vec::new(),
        }
    }

    /// Requested writing direction (default `Auto`).
    ///
    /// Pagination has no owner label text to sample, so `Auto`
    /// resolves LTR; pass `.direction(ParagraphDirection::Rtl)`
    /// for RTL. Under a resolved RTL direction the whole row is
    /// visually reversed (Previous at the right, page numbers
    /// descending left-to-right), the Previous/Next chevrons
    /// swap sides (`ChevronRight`/`ChevronLeft`), and physical
    /// Right/Left keys swap: Right is logical previous, Left is
    /// logical next. Page indices, Home/End, and Up/Down remain
    /// logical; LTR is unchanged.
    #[must_use]
    pub fn direction(mut self, direction: ParagraphDirection) -> Pagination {
        self.direction = direction;
        self
    }

    /// Resolved writing direction (no sample text: `Auto` is LTR).
    #[must_use]
    pub fn resolved_direction(&self) -> TextLayoutDirection {
        resolve_layout_direction(self.direction, None)
    }

    /// Opt-in responsive collapse (default false): hide the
    /// windowed page-number run (Previous/Next stay) at or below
    /// the `sm` breakpoint (config `breakpoint_width("sm")`,
    /// default 640 logical px), via the shared `Responsive`
    /// wrapper around the page-list row. Hidden pages remain
    /// reachable through Previous/Next and the keyboard handler.
    #[must_use]
    pub fn responsive_collapse(mut self, collapse: bool) -> Pagination {
        self.responsive_collapse = collapse;
        self
    }

    /// Viewport responsive rule applied to the whole component
    /// via the shared `Responsive` wrapper (rules apply in
    /// registration order).
    #[must_use]
    pub fn responsive(mut self, condition: ResponsiveCondition, style: Style) -> Pagination {
        self.responsive_rules.push((condition, style));
        self
    }

    /// Uncontrolled pagination backed by a shared
    /// [`PaginationHandle`]; `total_pages` still comes from the
    /// builder. Selection changes write through the handle (and
    /// still fire `on_change` when set).
    #[must_use]
    pub fn uncontrolled(total_pages: usize, handle: PaginationHandle) -> Pagination {
        Pagination {
            handle: Some(handle),
            ..Pagination::new(total_pages, 0)
        }
    }

    /// Total page count.
    #[must_use]
    pub const fn total_pages(mut self, total_pages: usize) -> Pagination {
        self.total_pages = total_pages;
        self
    }

    /// Controlled current page (0-based; ignored when uncontrolled).
    #[must_use]
    pub const fn current(mut self, current: usize) -> Pagination {
        self.current = current;
        self
    }

    /// Pages shown on each side of the current page (default 1).
    #[must_use]
    pub const fn siblings(mut self, siblings: usize) -> Pagination {
        self.siblings = siblings;
        self
    }

    /// Pages pinned at each end of the run (default 1).
    #[must_use]
    pub const fn boundaries(mut self, boundaries: usize) -> Pagination {
        self.boundaries = boundaries;
        self
    }

    /// Disabled state (whole control inert).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Pagination {
        self.disabled = disabled;
        self
    }

    /// Focus handle enabling Left/Right/Home/End keys on the
    /// control (clamped, never wrapping).
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> Pagination {
        self.focus_handle = Some(handle);
        self
    }

    /// Change handler receiving the new 0-based page index.
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Pagination {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Pagination {
        self.theme = Some(theme);
        self
    }

    /// Reusable style overrides (merged over component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> Pagination {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> Pagination {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> Pagination {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> Pagination {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> Pagination {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Apply a reusable [`PaginationConfig`]: only set fields are
    /// applied; later builders override the config.
    #[must_use]
    pub fn config(mut self, config: PaginationConfig) -> Pagination {
        if let Some(v) = config.siblings {
            self.siblings = v;
        }
        if let Some(v) = config.boundaries {
            self.boundaries = v;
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
        if let Some(collapse) = config.responsive_collapse {
            self.responsive_collapse = collapse;
        }
        self
    }

    /// Custom variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub fn custom_variant(mut self, style: Style) -> Pagination {
        self.custom_variant_style = Some(style);
        self
    }

    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> Pagination {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<SharedString>) -> Pagination {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(mut self, description: impl Into<SharedString>) -> Pagination {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style.
    #[must_use]
    pub fn focus_visible(mut self, build: impl FnOnce(Style) -> Style) -> Pagination {
        self.accessibility.focus_visible_style = Some(build(Style::new()));
        self
    }

    /// Explicit element identity (button element ids derive from
    /// it; set this when several paginations share a page).
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Pagination {
        self.identity = Some(id.into());
        self
    }

    /// Stable list key (alias of `.id(..)`).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> Pagination {
        self.identity = Some(key.into());
        self
    }

    fn effective_current(&self) -> usize {
        let raw = self
            .handle
            .as_ref()
            .map_or(self.current, PaginationHandle::get);
        if self.total_pages == 0 {
            0
        } else {
            raw.min(self.total_pages - 1)
        }
    }

    fn with_theme(&self, button: Button) -> Button {
        match &self.theme {
            Some(theme) => button.theme(theme.clone()),
            None => button,
        }
    }
}

impl IntoElement for Pagination {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // button run assembly + keyboard wiring
    fn into_element(self) -> AnyElement {
        let comp_id = self.identity.clone();
        let base_id = comp_id
            .clone()
            .unwrap_or_else(|| ElementId::Name(SharedString::from("pagination")));
        let a11y_focus = self.focus_handle.clone();
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let colors = &theme.colors;
        let total = self.total_pages;
        let current = self.effective_current();
        let disabled = self.disabled || total == 0;

        // Shared selection behaviour: required single selection,
        // wrapping disabled (pages clamp at both ends).
        let mut selection = crate::interaction::SelectionBehavior::new(total)
            .required(total > 0)
            .wrap(false);
        if total > 0 {
            selection.sync_selected(Some(current));
        }
        if disabled {
            for index in 0..total {
                selection.set_disabled(index, true);
            }
        }

        let handler = self.on_change.clone();
        let handle = self.handle.clone();
        let apply: Rc<dyn Fn(usize, &mut Window, &mut App)> = {
            let handler = handler.clone();
            let handle = handle.clone();
            let selection = selection.clone();
            Rc::new(move |page: usize, window: &mut Window, cx: &mut App| {
                let mut selection = selection.clone();
                if matches!(
                    selection.handle_select(page, crate::semantic_actions::SemanticAction::Select),
                    Ok(true)
                ) {
                    if let Some(handle) = &handle {
                        handle.set(page);
                    }
                    if let Some(handler) = &handler {
                        handler(page, window, cx);
                    }
                }
            })
        };

        let layout_direction = self.resolved_direction();
        let rtl = layout_direction.is_rtl();
        let mut row = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(tokens.spacing(1.0));
        if rtl {
            // Visual order only; DOM/logical order (Previous,
            // pages ascending, Next) is retained.
            row = row.flex_row_reverse();
        }

        // Previous page.
        let prev_disabled = disabled || current == 0;
        {
            let apply = apply.clone();
            let prev_page = current.saturating_sub(1);
            let mut button = Button::with_id(
                (base_id.clone(), "previous"),
                SharedString::from("Previous"),
            )
            .variant(ButtonVariant::Ghost)
            .icon(Icon::new(if rtl {
                IconKind::ChevronRight
            } else {
                IconKind::ChevronLeft
            }))
            .disabled(prev_disabled)
            .accessible_label("Previous page")
            .on_click(move |_event, window, cx| {
                apply(prev_page, window, cx);
            });
            button = self.with_theme(button);
            row = row.child(button);
        }

        // Windowed page run (page buttons reuse the Button contract
        // for keyboard/semantic activation). Built as its own row
        // so `.responsive_collapse(..)` can hide exactly this run.
        let mut pages_row = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(tokens.spacing(1.0));
        if rtl {
            pages_row = pages_row.flex_row_reverse();
        }
        for slot in page_window(total, current, self.siblings, self.boundaries) {
            match slot {
                PageSlot::Page(page) => {
                    let is_current = page == current;
                    let apply = apply.clone();
                    let mut button = Button::with_id(
                        (base_id.clone(), page.to_string()),
                        SharedString::from((page + 1).to_string()),
                    )
                    .variant(if is_current {
                        ButtonVariant::Solid
                    } else {
                        ButtonVariant::Ghost
                    })
                    .disabled(self.disabled)
                    .accessible_label(format!("Page {}", page + 1))
                    .on_click(move |_event, window, cx| {
                        apply(page, window, cx);
                    });
                    if is_current {
                        button = button.accessible_description("current page");
                    }
                    button = self.with_theme(button);
                    pages_row = pages_row.child(button);
                }
                PageSlot::Ellipsis => {
                    pages_row = pages_row.child(
                        div()
                            .flex()
                            .items_center()
                            .px(tokens.spacing(1.0))
                            .typography_token(
                                tokens,
                                TextSize::Base,
                                Weight::Normal,
                                LineHeight::Snug,
                            )
                            .text_color(colors.get(SemanticColor::MutedForeground))
                            .child(SharedString::from("\u{2026}")),
                    );
                }
            }
        }
        let mut pages_element: AnyElement = pages_row.into_any_element();
        if self.responsive_collapse {
            let sm = crate::config::current()
                .breakpoint_width("sm")
                .unwrap_or(640.0);
            let mut wrapped = crate::responsive::Responsive::new(pages_element).viewport(
                ResponsiveCondition::new().max_width(sm),
                Style::new().visible(false),
            );
            if let Some(theme) = &comp_theme {
                wrapped = wrapped.theme(theme.clone());
            }
            pages_element = wrapped.into_any_element();
        }
        row = row.child(pages_element);

        // Next page.
        let next_disabled = disabled || current + 1 >= total;
        {
            let apply = apply.clone();
            let next_page = (current + 1).min(total.saturating_sub(1));
            let mut button = Button::with_id((base_id.clone(), "next"), SharedString::from("Next"))
                .variant(ButtonVariant::Ghost)
                .icon(Icon::new(if rtl {
                    IconKind::ChevronLeft
                } else {
                    IconKind::ChevronRight
                }))
                .disabled(next_disabled)
                .accessible_label("Next page")
                .on_click(move |_event, window, cx| {
                    apply(next_page, window, cx);
                });
            button = self.with_theme(button);
            row = row.child(button);
        }

        if !self.disabled
            && total > 0
            && let Some(focus) = &self.focus_handle
        {
            row = row.track_focus(focus).tab_stop(true);
            let apply = apply.clone();
            let key_selection = selection.clone();
            let key_rtl = rtl;
            row = row.on_key_down(move |event: &KeyDownEvent, window, cx| {
                let mut key_selection = key_selection.clone();
                // Physical Left/Right follow the visual row
                // (reversed under RTL): Right is logical
                // previous, Left is logical next. Up/Down and
                // Home/End stay logical. The guarded Left/Right
                // arms cannot be merged with the unguarded ones
                // without changing which keys they match.
                #[allow(clippy::match_same_arms)]
                let next = match event.keystroke.key.as_str() {
                    "right" if !key_rtl => key_selection.move_next(),
                    "right" => key_selection.move_previous(),
                    "down" => key_selection.move_next(),
                    "left" if !key_rtl => key_selection.move_previous(),
                    "left" => key_selection.move_next(),
                    "up" => key_selection.move_previous(),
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
        .apply_all(row, &theme, self.disabled);
        let mut a11y_info = self.accessibility.clone();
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
