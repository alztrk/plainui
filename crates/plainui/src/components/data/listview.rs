//! ListView: a virtualized, display/scroll-oriented simple list
//! over GPUI's `uniform_list` (only visible rows build), with
//! string items or a custom row renderer.
//!
//! Distinct from `ListBox`: ListView is for browsing/selecting
//! rows in a scrolling surface — single selection only, no
//! typeahead, no multi-select contract. Selection is controlled
//! (`selected` + `on_select`, mouse click or keyboard via the
//! focus handle); an optional [`ListViewHandle`] tracks the
//! active/selected row across rebuilds for uncontrolled use.
//! Keyboard navigation runs over the shared
//! [`crate::interaction::SelectionBehavior`]
//! (sync-from-controlled + move), and per-row semantic `Select`
//! actions use the one activation contract. Accessibility emits
//! List/ListItem roles.

use crate::accessibility::{
    AccessibilityInfo, SemanticRole, wrap_accessible, wrap_accessible_with_actions,
};
use crate::interaction::SelectionBehavior;
use crate::semantic::SemanticColor;
use crate::semantic_actions::{ActionError, SemanticAction, SemanticActionHandler};
use crate::style::StyleProps;
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, CursorStyle, ElementId, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, StatefulInteractiveElement, Styled, UniformListScrollHandle,
    Window, div, px, uniform_list,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

/// Row selection handler receiving the selected row index.
pub type ListViewSelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

/// Custom row renderer: `(text, index, window, cx)`.
pub type ListViewRowRenderer =
    Rc<dyn Fn(&str, usize, &mut Window, &mut App) -> AnyElement + 'static>;

/// Shared state for [`ListView::uncontrolled`]: the active
/// (selected) row persists across rebuilds without the owner
/// round-tripping `on_select` back into `selected`.
#[derive(Clone, Debug, Default)]
pub struct ListViewHandle(pub Rc<RefCell<Option<usize>>>);

impl ListViewHandle {
    /// New handle (no active row).
    #[must_use]
    pub fn new() -> ListViewHandle {
        ListViewHandle::default()
    }

    /// Current active row.
    #[must_use]
    pub fn get(&self) -> Option<usize> {
        *self.0.borrow()
    }

    /// Set the active row.
    pub fn set(&self, row: Option<usize>) {
        *self.0.borrow_mut() = row;
    }
}

/// Reusable listview configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListViewConfig {
    /// Uniform row height in logical px.
    pub row_height: Option<f32>,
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
    pub custom_variant: Option<crate::style::Style>,
}

impl ListViewConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> ListViewConfig {
        ListViewConfig {
            row_height: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set row_height.
    #[must_use]
    pub const fn row_height(mut self, value: f32) -> ListViewConfig {
        self.row_height = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> ListViewConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> ListViewConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> ListViewConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> ListViewConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> ListViewConfig {
        self.custom_variant = Some(style);
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> ListViewConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> ListViewConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}

/// Virtualized simple list (display/scroll oriented).
pub struct ListView {
    id: ElementId,
    items: Vec<String>,
    row_height: f32,
    scroll_handle: Option<UniformListScrollHandle>,
    selected: Option<usize>,
    handle: Option<ListViewHandle>,
    on_select: Option<ListViewSelectHandler>,
    row_renderer: Option<ListViewRowRenderer>,
    focus_handle: Option<FocusHandle>,
    theme: Option<Theme>,
    styles: StyleProps,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: AccessibilityInfo,
}

impl std::fmt::Debug for ListView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ListView")
            .field("items", &self.items.len())
            .field("selected", &self.selected)
            .finish_non_exhaustive()
    }
}

impl ListView {
    /// New list over string `items` (empty selection). The active
    /// global/scoped config is applied over the built-in defaults,
    /// so explicit `.config(..)`/builders still win.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, items: Vec<String>) -> ListView {
        let mut list_view = ListView {
            id: id.into(),
            items,
            row_height: 36.0,
            scroll_handle: None,
            selected: None,
            handle: None,
            on_select: None,
            row_renderer: None,
            focus_handle: None,
            theme: None,
            styles: StyleProps::default(),
            motion: None,
            effect: None,
            accessibility: AccessibilityInfo::for_role(SemanticRole::List),
        };
        let defaults = crate::config::current().list_view.clone();
        if let Some(v) = defaults.row_height {
            list_view.row_height = crate::motion::sanitize(v).max(1.0);
        }
        if let Some(motion) = defaults.motion {
            list_view.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            list_view.effect = Some(*effect);
        }
        list_view.config((*crate::config::current().list_view).clone())
    }

    /// Uncontrolled list backed by a shared [`ListViewHandle`]
    /// (active row persists across rebuilds; explicit
    /// `.selected(..)` still wins for rendering when set, and
    /// `on_select` still fires).
    #[must_use]
    pub fn uncontrolled(
        id: impl Into<ElementId>,
        items: Vec<String>,
        handle: ListViewHandle,
    ) -> ListView {
        ListView {
            handle: Some(handle),
            ..ListView::new(id, items)
        }
    }

    /// Uniform row height in logical px (default 36).
    #[must_use]
    pub fn row_height(mut self, height: f32) -> ListView {
        self.row_height = crate::motion::sanitize(height).max(1.0);
        self
    }

    /// External scroll handle for the viewport.
    #[must_use]
    pub fn scroll_handle(mut self, handle: UniformListScrollHandle) -> ListView {
        self.scroll_handle = Some(handle);
        self
    }

    /// Controlled selected row.
    #[must_use]
    pub fn selected(mut self, selected: Option<usize>) -> ListView {
        self.selected = selected;
        self
    }

    /// Selection handler (mouse click, keyboard, semantic Select).
    #[must_use]
    pub fn on_select(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> ListView {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Custom row renderer (defaults to plain text rows).
    #[must_use]
    pub fn row_renderer(
        mut self,
        renderer: impl Fn(&str, usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> ListView {
        self.row_renderer = Some(Rc::new(renderer));
        self
    }

    /// Focus handle for keyboard row navigation (tab stop).
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> ListView {
        self.focus_handle = Some(handle);
        self
    }

    /// Apply a reusable [`ListViewConfig`]: only set fields are applied;
    /// later builders override the config.
    #[must_use]
    pub fn config(mut self, config: ListViewConfig) -> ListView {
        if let Some(v) = config.row_height {
            self.row_height = crate::motion::sanitize(v).max(1.0);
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
    pub fn theme(mut self, theme: Theme) -> ListView {
        self.theme = Some(theme);
        self
    }

    /// Motion with explicit trigger (whole-list config-level motion).
    #[must_use]
    pub fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> ListView {
        self.motion = Some((config, trigger));
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub fn enter_animation(mut self, config: crate::motion::AnimationConfig) -> ListView {
        self.motion = Some((config, crate::motion::AnimationTrigger::Mount));
        self
    }

    /// Surface effect for the whole list.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> ListView {
        self.effect = Some(effect);
        self
    }

    /// Reusable style overrides for the list container.
    #[must_use]
    pub fn style(mut self, style: crate::style::Style) -> ListView {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Accessible name for the list container.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> ListView {
        self.accessibility.name = Some(label.into());
        self
    }
}

impl IntoElement for ListView {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // row assembly + selection/keyboard wiring in one pass
    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let tokens = theme.tokens.clone();
        let colors = theme.colors.clone();
        let comp_id = self.id.clone();
        let row_height = px(self.row_height.max(1.0));
        let effective_selected = self
            .selected
            .or_else(|| self.handle.as_ref().and_then(ListViewHandle::get));
        let items = self.items.clone();
        let row_renderer = self.row_renderer.clone();
        let on_select = self.on_select.clone();
        let handle = self.handle.clone();
        let count = items.len();

        let body_comp_id = comp_id.clone();
        let body_colors = colors.clone();
        let body_tokens = tokens.clone();
        let body_on_select = on_select.clone();
        let body_handle = handle.clone();
        let body_id = (comp_id.clone(), "body");
        let mut body = uniform_list(body_id, count, move |range, window, cx| {
            let mut out = Vec::with_capacity(range.end.saturating_sub(range.start));
            for row_ix in range {
                let text = &items[row_ix];
                let is_selected = effective_selected == Some(row_ix);
                let content = match &row_renderer {
                    Some(renderer) => renderer(text, row_ix, window, cx),
                    None => div()
                        .flex_1()
                        .min_w(px(0.0))
                        .px(body_tokens.spacing(2.0))
                        .child(text.clone())
                        .into_any_element(),
                };
                let mut row_element = div()
                    .id(ElementId::NamedChild(
                        Arc::new(ElementId::NamedChild(
                            Arc::new(body_comp_id.clone()),
                            "row".into(),
                        )),
                        row_ix.to_string().into(),
                    ))
                    .flex()
                    .flex_row()
                    .items_center()
                    .h(row_height)
                    .cursor(if body_on_select.is_some() || body_handle.is_some() {
                        CursorStyle::PointingHand
                    } else {
                        CursorStyle::Arrow
                    })
                    .text_color(if is_selected {
                        body_colors.get(SemanticColor::PrimaryForeground)
                    } else {
                        body_colors.get(SemanticColor::Foreground)
                    })
                    .child(content);
                if is_selected {
                    row_element = row_element.bg(body_colors.primary);
                }
                if body_on_select.is_some() || body_handle.is_some() {
                    let handler = body_on_select.clone();
                    let row_handle = body_handle.clone();
                    row_element = row_element.on_click(move |_event, window, cx| {
                        if let Some(handle) = &row_handle {
                            handle.set(Some(row_ix));
                        }
                        if let Some(handler) = &handler {
                            handler(row_ix, window, cx);
                        }
                    });
                }
                let mut row_info = AccessibilityInfo::for_role(SemanticRole::ListItem);
                row_info.name = Some(text.clone().into());
                row_info.selected = Some(is_selected);
                let row_handler: SemanticActionHandler = {
                    let handler = body_on_select.clone();
                    let row_handle = body_handle.clone();
                    Rc::new(move |action, _bounds, window, cx| match action {
                        SemanticAction::Select | SemanticAction::Invoke => {
                            if let Some(handle) = &row_handle {
                                handle.set(Some(row_ix));
                            }
                            match &handler {
                                Some(handler) => {
                                    handler(row_ix, window, cx);
                                    Ok(())
                                }
                                None if row_handle.is_some() => Ok(()),
                                None => Err(ActionError::Unsupported),
                            }
                        }
                        _ => Err(ActionError::Unsupported),
                    })
                };
                out.push(wrap_accessible_with_actions(
                    row_element.into_any_element(),
                    row_info,
                    None,
                    row_handler,
                ));
            }
            out
        })
        .h_full();
        if let Some(scroll) = &self.scroll_handle {
            body = body.track_scroll(scroll);
        }
        let body_wrap = div().flex_1().min_h(px(0.0)).child(body);

        // Shared selection behaviour drives keyboard movement
        // (rebuilt per keypress from the controlled selection:
        // sync, then move_next/move_previous).
        let kb_selected = effective_selected;

        let mut column = div()
            .id(comp_id.clone())
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.0))
            .child(body_wrap);
        if let Some(focus) = &self.focus_handle {
            column = column.track_focus(focus).tab_stop(true);
            let ring = colors.focus_ring;
            column = column.focus(move |style| style.border_color(ring));
        }
        if self.focus_handle.is_some() && (on_select.is_some() || handle.is_some()) {
            let handler = on_select.clone();
            let row_handle = handle.clone();
            column = column.on_key_down(move |event: &KeyDownEvent, window, cx| {
                let mut behavior = SelectionBehavior::new(count).wrap(true);
                behavior.sync_selected(kb_selected);
                let next = match event.keystroke.key.as_str() {
                    "down" => behavior.move_next(),
                    "up" => behavior.move_previous(),
                    "pagedown" => {
                        behavior.set_active(
                            behavior
                                .active_index()
                                .unwrap_or(0)
                                .saturating_add(10)
                                .min(count.saturating_sub(1)),
                        );
                        behavior.active_index()
                    }
                    "pageup" => {
                        behavior
                            .set_active(behavior.active_index().unwrap_or(0).saturating_sub(10));
                        behavior.active_index()
                    }
                    "home" => behavior.move_first(),
                    "end" => behavior.move_last(),
                    _ => None,
                };
                if let (Some(ix), true) = (next, count > 0) {
                    if let Some(handle) = &row_handle {
                        handle.set(Some(ix));
                    }
                    if let Some(handler) = &handler {
                        handler(ix, window, cx);
                    }
                }
            });
        }
        let element = self
            .styles
            .apply_all(column, &theme, false)
            .into_any_element();
        let _ = tokens;
        wrap_accessible(
            crate::motion::wrap_config_motion_effect(
                element,
                Some(&comp_id),
                self.motion,
                self.effect,
                self.theme.clone(),
            ),
            self.accessibility.clone(),
            self.focus_handle.clone(),
        )
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for ListViewConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for ListViewConfig {
    fn merged(self, other: ListViewConfig) -> ListViewConfig {
        ListViewConfig {
            row_height: other.row_height.or(self.row_height),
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
