//! Carousel: one page at a time, with prev/next buttons, dot
//! indicators and keyboard arrows.
//!
//! Controlled (`Carousel::new(id, page)`) or uncontrolled via a
//! shared [`CarouselHandle`]. Pages are slotted with `.page(..)`
//! (append) or `.pages(..)` (replace); only the current page is
//! rendered. The visible page can carry a slide/fade transition
//! ([`.slide_animation(..)`], default fade) by keying the shared
//! motion wrapper (`AnimatedView`, mount trigger) on the page
//! index, so changing page remounts the animation — no timers.
//!
//! Autoplay is deliberately NOT provided: advancing on a timer
//! would need an idle timer/polling loop (or frame scheduling
//! while idle), which the crate performance policy forbids.
//! Drive autoplay from the host view's own event sources and
//! update the page/handle instead.

use crate::accessibility::{AccessibilityConfig, AccessibilityInfo, SemanticRole};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::style::{Style, StyleProps};
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, ElementId, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, StatefulInteractiveElement, Styled, Window, div,
};
use std::cell::Cell;
use std::rc::Rc;

/// Carousel page-change handler receiving the new page index.
pub type CarouselHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

/// Shared uncontrolled state for [`Carousel::uncontrolled`]
/// (mirrors `SliderHandle`).
#[derive(Clone, Debug)]
pub struct CarouselHandle(pub Rc<Cell<usize>>);

impl CarouselHandle {
    /// New handle at `page`.
    #[must_use]
    pub fn new(page: usize) -> CarouselHandle {
        CarouselHandle(Rc::new(Cell::new(page)))
    }

    /// Current page (unclamped; carousels clamp to their pages).
    #[must_use]
    pub fn get(&self) -> usize {
        self.0.get()
    }

    /// Set page.
    pub fn set(&self, page: usize) {
        self.0.set(page);
    }
}

/// Reusable carousel configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CarouselConfig {
    /// Wrap around at the ends (prev at first page goes to last).
    pub loop_wrap: Option<bool>,
    /// Show prev/next buttons.
    pub show_arrows: Option<bool>,
    /// Show dot indicators.
    pub show_indicators: Option<bool>,
    /// Disabled state (controls inert; page still displayed).
    pub disabled: Option<bool>,
    /// Page transition animation (keyed by page index).
    pub slide_animation: Option<crate::motion::AnimationConfig>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Motion applied to the whole component (config-level).
    pub motion: Option<crate::motion::AnimationConfig>,
    /// Trigger for `motion`.
    pub motion_trigger: crate::motion::AnimationTrigger,
    /// Surface effect applied to the whole component.
    pub effect: Option<Box<crate::effects::EffectConfig>>,
    /// Accessibility defaults.
    pub accessibility: AccessibilityConfig,
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<Style>,
}

impl CarouselConfig {
    /// Empty configuration (no fields set).
    pub const fn new() -> CarouselConfig {
        CarouselConfig {
            loop_wrap: None,
            show_arrows: None,
            show_indicators: None,
            disabled: None,
            slide_animation: None,
            styles: StyleProps::new(),
            accessibility: AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Wrap around at the ends.
    #[must_use]
    pub const fn loop_wrap(mut self, value: bool) -> CarouselConfig {
        self.loop_wrap = Some(value);
        self
    }

    /// Show prev/next buttons.
    #[must_use]
    pub const fn show_arrows(mut self, value: bool) -> CarouselConfig {
        self.show_arrows = Some(value);
        self
    }

    /// Show dot indicators.
    #[must_use]
    pub const fn show_indicators(mut self, value: bool) -> CarouselConfig {
        self.show_indicators = Some(value);
        self
    }

    /// Disabled state.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> CarouselConfig {
        self.disabled = Some(value);
        self
    }

    /// Page transition animation.
    #[must_use]
    pub const fn slide_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> CarouselConfig {
        self.slide_animation = Some(config);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> CarouselConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> CarouselConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> CarouselConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Custom visual variant style (merged under explicit styles).
    #[must_use]
    pub const fn custom_variant(mut self, style: Style) -> CarouselConfig {
        self.custom_variant = Some(style);
        self
    }
}

/// Paged carousel (one page visible at a time).
pub struct Carousel {
    id: ElementId,
    theme: Option<Theme>,
    page: usize,
    handle: Option<CarouselHandle>,
    on_change: Option<CarouselHandler>,
    pages: Vec<AnyElement>,
    loop_wrap: bool,
    show_arrows: bool,
    show_indicators: bool,
    disabled: bool,
    slide_animation: Option<crate::motion::AnimationConfig>,
    focus_handle: Option<FocusHandle>,
    styles: StyleProps,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: AccessibilityInfo,
}

impl std::fmt::Debug for Carousel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Carousel")
            .field("page", &self.page)
            .field("pages", &self.pages.len())
            .field("loop_wrap", &self.loop_wrap)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

/// Next/previous index honouring `loop_wrap` (`None` at a hard end).
fn step_index(current: usize, len: usize, forward: bool, loop_wrap: bool) -> Option<usize> {
    if len == 0 {
        return None;
    }
    if forward {
        if current + 1 < len {
            Some(current + 1)
        } else if loop_wrap {
            Some(0)
        } else {
            None
        }
    } else if current > 0 {
        Some(current - 1)
    } else if loop_wrap {
        Some(len - 1)
    } else {
        None
    }
}

/// Apply a chosen page: update the uncontrolled handle, then notify.
fn go_to(
    target: usize,
    handle: &Option<CarouselHandle>,
    handler: &Option<CarouselHandler>,
    window: &mut Window,
    cx: &mut App,
) {
    if let Some(handle) = handle {
        handle.set(target);
    }
    if let Some(handler) = handler {
        handler(target, window, cx);
    }
}

impl Carousel {
    /// Controlled carousel showing `page` (clamped to the last
    /// slotted page at render).
    #[must_use]
    pub fn new(id: impl Into<ElementId>, page: usize) -> Carousel {
        Carousel {
            id: id.into(),
            theme: None,
            page,
            handle: None,
            on_change: None,
            pages: Vec::new(),
            loop_wrap: false,
            show_arrows: true,
            show_indicators: true,
            disabled: false,
            slide_animation: Some(crate::motion::AnimationConfig::fade()),
            focus_handle: None,
            styles: StyleProps::default(),
            motion: None,
            effect: None,
            accessibility: AccessibilityInfo::for_role(SemanticRole::Group),
        }
    }

    /// Uncontrolled carousel backed by a shared [`CarouselHandle`]:
    /// navigation updates the handle (and still fires `on_change`).
    #[must_use]
    pub fn uncontrolled(id: impl Into<ElementId>, handle: CarouselHandle) -> Carousel {
        let page = handle.get();
        Carousel {
            handle: Some(handle),
            ..Carousel::new(id, page)
        }
    }

    /// Append one page (call once per page, in order).
    #[must_use]
    pub fn page(mut self, content: impl IntoElement) -> Carousel {
        self.pages.push(content.into_any_element());
        self
    }

    /// Replace all pages.
    #[must_use]
    pub fn pages(mut self, pages: Vec<AnyElement>) -> Carousel {
        self.pages = pages;
        self
    }

    /// Effective page index (handle or controlled, clamped).
    fn effective_page(&self) -> usize {
        if self.pages.is_empty() {
            return 0;
        }
        let raw = self.handle.as_ref().map_or(self.page, CarouselHandle::get);
        raw.min(self.pages.len() - 1)
    }

    /// Wrap from the last page to the first (and vice versa).
    #[must_use]
    pub fn loop_wrap(mut self, value: bool) -> Carousel {
        self.loop_wrap = value;
        self
    }

    /// Show prev/next arrow buttons (default `true`).
    #[must_use]
    pub fn show_arrows(mut self, value: bool) -> Carousel {
        self.show_arrows = value;
        self
    }

    /// Show dot indicators (default `true`).
    #[must_use]
    pub fn show_indicators(mut self, value: bool) -> Carousel {
        self.show_indicators = value;
        self
    }

    /// Disabled state (controls inert; arrows/dots muted).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Carousel {
        self.disabled = disabled;
        self
    }

    /// Page transition animation, remounted per page (keyed by the
    /// page index in the shared motion wrapper).
    #[must_use]
    pub fn slide_animation(mut self, config: crate::motion::AnimationConfig) -> Carousel {
        self.slide_animation = Some(config);
        self
    }

    /// Disable the page transition (pages swap instantly).
    #[must_use]
    pub fn slide_animation_enabled(mut self, value: bool) -> Carousel {
        if !value {
            self.slide_animation = None;
        } else {
            self.slide_animation = Some(crate::motion::AnimationConfig::fade());
        }
        self
    }

    /// Focus handle: enables tab focus and keyboard arrows
    /// (Left/Right step, Home/End jump).
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> Carousel {
        self.focus_handle = Some(handle);
        self
    }

    /// Page-change handler (arrows, dots, keyboard, semantic writes).
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Carousel {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Reusable style overrides (merged over the component variant).
    #[must_use]
    pub fn style(mut self, style: Style) -> Carousel {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> Carousel {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> Carousel {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> Carousel {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> Carousel {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> Carousel {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> Carousel {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> Carousel {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub fn custom_variant(mut self, style: Style) -> Carousel {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Apply a reusable [`CarouselConfig`]: only set fields are
    /// applied; later builders override the config.
    #[must_use]
    pub fn config(mut self, config: CarouselConfig) -> Carousel {
        if let Some(v) = config.loop_wrap {
            self.loop_wrap = v;
        }
        if let Some(v) = config.show_arrows {
            self.show_arrows = v;
        }
        if let Some(v) = config.show_indicators {
            self.show_indicators = v;
        }
        if let Some(v) = config.disabled {
            self.disabled = v;
        }
        if let Some(v) = config.slide_animation {
            self.slide_animation = Some(v);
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
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Carousel {
        self.theme = Some(theme);
        self
    }

    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(mut self, config: AccessibilityConfig) -> Carousel {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Carousel {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> Carousel {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> Carousel {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }
}

impl IntoElement for Carousel {
    type Element = AnyElement;

    fn into_element(mut self) -> AnyElement {
        let comp_id = self.id.clone();
        let len = self.pages.len();
        let current = self.effective_page();
        let loop_wrap = self.loop_wrap;
        let disabled = self.disabled;
        let a11y_focus = self.focus_handle.clone();

        let mut a11y_info = self.accessibility.clone();
        if len > 0 {
            a11y_info.value_min = Some(0.0);
            a11y_info.value_max = Some(f64::from((len - 1) as u32));
            a11y_info.value_now = Some(f64::from(current as u32));
            a11y_info.value_text = Some(format!("Page {} of {len}", current + 1).into());
        }
        a11y_info.disabled = disabled;

        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;

        // Visible page only; keyed by index so the mount-triggered
        // slide animation restarts on page change.
        let page_el: AnyElement = if len == 0 {
            div().into_any_element()
        } else {
            let page = self.pages.swap_remove(current);
            match self.slide_animation {
                Some(config) => crate::motion::AnimatedView::new(
                    gpui::ElementId::NamedChild(
                        Box::new(comp_id.clone()),
                        current.to_string().into(),
                    ),
                    page,
                    config,
                    crate::motion::AnimationTrigger::Mount,
                )
                .into_any_element(),
                None => page,
            }
        };

        let mut column = div()
            .id((comp_id.clone(), "root"))
            .flex()
            .flex_col()
            .gap(tokens.spacing(2.0))
            .child(div().flex_1().child(page_el));

        // Controls row: prev / dots / next.
        let mut controls = div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(tokens.spacing(2.0));

        let nav = |target: Option<usize>,
                   handle: &Option<CarouselHandle>,
                   handler: &Option<CarouselHandler>|
         -> Rc<dyn Fn(&mut Window, &mut App) + 'static> {
            let handle = handle.clone();
            let handler = handler.clone();
            Rc::new(move |window, cx| {
                if !disabled {
                    if let Some(target) = target {
                        go_to(target, &handle, &handler, window, cx);
                    }
                }
            })
        };

        if self.show_arrows {
            let prev_target = step_index(current, len, false, loop_wrap);
            let prev_nav = nav(prev_target, &self.handle, &self.on_change);
            let prev = Button::with_id((comp_id.clone(), "prev"), "‹")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .disabled(disabled || prev_target.is_none())
                .on_click(move |_event, window, cx| prev_nav(window, cx));
            controls = controls.child(prev);
        }

        if self.show_indicators && len > 1 {
            let mut dots = div()
                .flex()
                .flex_row()
                .items_center()
                .gap(tokens.spacing(1.0));
            for index in 0..len {
                let dot_nav = nav(Some(index), &self.handle, &self.on_change);
                let label = if index == current { "●" } else { "○" };
                let dot = Button::with_id(
                    gpui::ElementId::NamedChild(
                        Box::new(comp_id.clone()),
                        index.to_string().into(),
                    ),
                    label,
                )
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Xs)
                .disabled(disabled || index == current)
                .on_click(move |_event, window, cx| dot_nav(window, cx));
                dots = dots.child(dot);
            }
            controls = controls.child(dots);
        }

        if self.show_arrows {
            let next_target = step_index(current, len, true, loop_wrap);
            let next_nav = nav(next_target, &self.handle, &self.on_change);
            let next = Button::with_id((comp_id.clone(), "next"), "›")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .disabled(disabled || next_target.is_none())
                .on_click(move |_event, window, cx| next_nav(window, cx));
            controls = controls.child(next);
        }

        if self.show_arrows || (self.show_indicators && len > 1) {
            column = column.child(controls);
        }

        if let Some(handle) = &self.focus_handle {
            column = column.track_focus(handle).tab_stop(true);
            let ring = theme.colors.focus_ring;
            column = column.focus(move |style| style.border_color(ring));
            if !disabled {
                let key_handle = self.handle.clone();
                let key_handler = self.on_change.clone();
                column = column.on_key_down(move |event: &KeyDownEvent, window, cx| {
                    let target = match event.keystroke.key.as_str() {
                        "left" | "up" => step_index(current, len, false, loop_wrap),
                        "right" | "down" => step_index(current, len, true, loop_wrap),
                        "home" => (len > 0).then_some(0),
                        "end" => len.checked_sub(1),
                        _ => None,
                    };
                    if let Some(target) = target {
                        go_to(target, &key_handle, &key_handler, window, cx);
                    }
                });
            }
        }

        let resolved = resolve_theme(self.theme.clone());
        let column = self.styles.apply_all(column, &resolved, disabled);
        let column = self.styles.apply_active(column, &resolved, disabled);

        // Semantic actions: Increment/Decrement page, SetValue jumps.
        let semantic_handler: crate::semantic_actions::SemanticActionHandler = {
            let handler = self.on_change.clone();
            let shared = self.handle.clone();
            Rc::new(move |action, _bounds, window, cx| {
                use crate::semantic_actions::{ActionError, SemanticAction};
                if disabled {
                    return Err(ActionError::Disabled);
                }
                let target = match action {
                    SemanticAction::Increment => step_index(current, len, true, loop_wrap),
                    SemanticAction::Decrement => step_index(current, len, false, loop_wrap),
                    SemanticAction::SetValue(v) => {
                        if len == 0 {
                            None
                        } else {
                            Some((v.max(0.0) as usize).min(len - 1))
                        }
                    }
                    _ => return Err(ActionError::Unsupported),
                };
                let Some(target) = target else {
                    return Err(ActionError::Unsupported);
                };
                go_to(target, &shared, &handler, window, cx);
                Ok(())
            })
        };

        crate::accessibility::wrap_accessible_with_actions(
            crate::motion::wrap_config_motion_effect(
                column.into_any_element(),
                Some(&comp_id),
                self.motion,
                self.effect,
                self.theme.clone(),
            ),
            a11y_info,
            a11y_focus,
            semantic_handler,
        )
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for CarouselConfig {
    fn accessibility_field(&mut self) -> &mut AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for CarouselConfig {
    fn merged(self, other: CarouselConfig) -> CarouselConfig {
        CarouselConfig {
            loop_wrap: other.loop_wrap.or(self.loop_wrap),
            show_arrows: other.show_arrows.or(self.show_arrows),
            show_indicators: other.show_indicators.or(self.show_indicators),
            disabled: other.disabled.or(self.disabled),
            slide_animation: other.slide_animation.or(self.slide_animation),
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
