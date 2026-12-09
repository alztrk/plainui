//! PropertyGrid: view-model driven label/value editor rows.
//!
//! Rows are `(label, PropertyValue)` pairs; edits report
//! `on_change(row_index, new_value)` and the owner applies the
//! change and rebuilds (controlled). Editors are composed from
//! existing components:
//! - `Bool` → [`crate::components::Switch`] (controlled),
//! - `Number { value, min, max, step }` → [`crate::components::Slider`]
//!   (controlled, clamped/stepped by the slider itself),
//! - `Text` → a caller-supplied `Entity<TextInputState>` indexed
//!   by row (text inputs are entities and cannot be created in
//!   `IntoElement`, which has no `cx`). Supply one via
//!   [`PropertyGrid::text_editor`] / `text_editors`, configured by
//!   the caller (e.g. `initial_value(..).on_change(..)` emitting
//!   `PropertyValue::Text`); without one, the text renders as a
//!   static value (honest fallback, not a fake editor).
//!
//! Accessibility: the grid uses Grid/GridRow/GridCell with the
//! label and value cells named; the composed editors keep their
//! own roles (Switch/Slider/TextInput).

use crate::accessibility::{AccessibilityInfo, SemanticRole, wrap_accessible};
use crate::components::{Slider, Switch, TextInputState};
use crate::semantic::SemanticColor;
use crate::style::StyleProps;
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, ElementId, Entity, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use std::rc::Rc;

/// Change handler receiving `(row_index, new_value)`.
pub type PropertyChangeHandler = Rc<dyn Fn(usize, PropertyValue, &mut Window, &mut App) + 'static>;

/// Editable value carried by a [`PropertyRow`].
#[derive(Clone, Debug, PartialEq)]
pub enum PropertyValue {
    /// Free text (edited through a supplied text-input entity).
    Text(String),
    /// Boolean (edited through a Switch).
    Bool(bool),
    /// Number (edited through a Slider over `[min, max]`).
    Number {
        /// Current value.
        value: f32,
        /// Minimum.
        min: f32,
        /// Maximum.
        max: f32,
        /// Optional step snapping.
        step: Option<f32>,
    },
}

impl PropertyValue {
    /// Text value.
    #[must_use]
    pub fn text(value: impl Into<String>) -> PropertyValue {
        PropertyValue::Text(value.into())
    }

    /// Boolean value.
    #[must_use]
    pub const fn bool(value: bool) -> PropertyValue {
        PropertyValue::Bool(value)
    }

    /// Number value over `[min, max]` (no step).
    #[must_use]
    pub const fn number(value: f32, min: f32, max: f32) -> PropertyValue {
        PropertyValue::Number {
            value,
            min,
            max,
            step: None,
        }
    }

    /// Number value with a step.
    #[must_use]
    pub const fn number_stepped(value: f32, min: f32, max: f32, step: f32) -> PropertyValue {
        PropertyValue::Number {
            value,
            min,
            max,
            step: Some(step),
        }
    }
}

/// One label/value row.
#[derive(Clone, Debug, PartialEq)]
pub struct PropertyRow {
    /// Row label.
    pub label: String,
    /// Current value (owner-controlled).
    pub value: PropertyValue,
    /// Read-only row (editors rendered inert).
    pub read_only: bool,
    /// Disabled row.
    pub disabled: bool,
}

impl PropertyRow {
    /// New row.
    #[must_use]
    pub fn new(label: impl Into<String>, value: PropertyValue) -> PropertyRow {
        PropertyRow {
            label: label.into(),
            value,
            read_only: false,
            disabled: false,
        }
    }

    /// Read-only row.
    #[must_use]
    pub fn read_only(mut self, read_only: bool) -> PropertyRow {
        self.read_only = read_only;
        self
    }

    /// Disabled row.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> PropertyRow {
        self.disabled = disabled;
        self
    }
}

/// Label/value property editor grid (controlled).
pub struct PropertyGrid {
    id: ElementId,
    rows: Vec<PropertyRow>,
    on_change: Option<PropertyChangeHandler>,
    text_editors: Vec<Option<Entity<TextInputState>>>,
    label_width: f32,
    theme: Option<Theme>,
    styles: StyleProps,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: AccessibilityInfo,
}

impl std::fmt::Debug for PropertyGrid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PropertyGrid")
            .field("rows", &self.rows.len())
            .finish_non_exhaustive()
    }
}

impl PropertyGrid {
    /// New grid over `rows` (controlled; owner applies changes).
    #[must_use]
    pub fn new(id: impl Into<ElementId>, rows: Vec<PropertyRow>) -> PropertyGrid {
        PropertyGrid {
            id: id.into(),
            rows,
            on_change: None,
            text_editors: Vec::new(),
            label_width: 160.0,
            theme: None,
            styles: StyleProps::default(),
            motion: None,
            effect: None,
            accessibility: AccessibilityInfo::for_role(SemanticRole::Grid),
        }
    }

    /// Change handler `(row_index, new_value)` for Bool/Number
    /// editors. Text rows report through the caller-wired text
    /// entity's own `on_change` (see module docs).
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(usize, PropertyValue, &mut Window, &mut App) + 'static,
    ) -> PropertyGrid {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Text-input entity for the Text row at `row_index`
    /// (caller configures value + on_change before passing).
    #[must_use]
    pub fn text_editor(mut self, row_index: usize, editor: Entity<TextInputState>) -> PropertyGrid {
        if row_index >= self.text_editors.len() {
            self.text_editors.resize_with(row_index + 1, || None);
        }
        self.text_editors[row_index] = Some(editor);
        self
    }

    /// Bulk text-input entities by row index (`None` = static text).
    #[must_use]
    pub fn text_editors(mut self, editors: Vec<Option<Entity<TextInputState>>>) -> PropertyGrid {
        self.text_editors = editors;
        self
    }

    /// Label column width in logical px (default 160).
    #[must_use]
    pub fn label_width(mut self, width: f32) -> PropertyGrid {
        self.label_width = crate::motion::sanitize(width).max(1.0);
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> PropertyGrid {
        self.theme = Some(theme);
        self
    }

    /// Motion with explicit trigger (whole-grid config-level motion).
    #[must_use]
    pub fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> PropertyGrid {
        self.motion = Some((config, trigger));
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub fn enter_animation(mut self, config: crate::motion::AnimationConfig) -> PropertyGrid {
        self.motion = Some((config, crate::motion::AnimationTrigger::Mount));
        self
    }

    /// Surface effect for the whole grid.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> PropertyGrid {
        self.effect = Some(effect);
        self
    }

    /// Reusable style overrides for the container.
    #[must_use]
    pub fn style(mut self, style: crate::style::Style) -> PropertyGrid {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Accessible name for the grid container.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> PropertyGrid {
        self.accessibility.name = Some(label.into());
        self
    }
}

impl IntoElement for PropertyGrid {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let tokens = theme.tokens.clone();
        let colors = theme.colors.clone();
        let comp_id = self.id.clone();
        let on_change = self.on_change.clone();
        let label_width = px(self.label_width.max(1.0));

        let mut body = div()
            .id((comp_id.clone(), "body"))
            .flex()
            .flex_col()
            .gap(tokens.spacing(1.0))
            .p(tokens.spacing(2.0));
        for (row_ix, row) in self.rows.iter().enumerate() {
            let row_id = ElementId::NamedChild(
                Box::new(ElementId::NamedChild(
                    Box::new(comp_id.clone()),
                    "row".into(),
                )),
                row_ix.to_string().into(),
            );
            // Label cell.
            let mut label_info = AccessibilityInfo::for_role(SemanticRole::GridCell);
            label_info.name = Some(row.label.clone().into());
            label_info.grid_row = Some(row_ix as i32);
            label_info.grid_column = Some(0);
            label_info.grid_row_span = Some(1);
            label_info.grid_column_span = Some(1);
            let label_cell = wrap_accessible(
                div()
                    .flex_none()
                    .w(label_width)
                    .items_center()
                    .text_color(colors.get(SemanticColor::MutedForeground))
                    .child(row.label.clone())
                    .into_any_element(),
                label_info,
                None,
            );

            // Value editor cell, composed per value type.
            let editor: AnyElement = match &row.value {
                PropertyValue::Bool(checked) => {
                    let mut switch = Switch::new(row_id.clone(), *checked)
                        .disabled(row.disabled)
                        .read_only(row.read_only);
                    if let Some(theme) = &self.theme {
                        switch = switch.theme(theme.clone());
                    }
                    if let Some(handler) = &on_change {
                        let handler = handler.clone();
                        switch = switch.on_change(move |next, window, cx| {
                            handler(row_ix, PropertyValue::Bool(next), window, cx);
                        });
                    }
                    switch.into_any_element()
                }
                PropertyValue::Number {
                    value,
                    min,
                    max,
                    step,
                } => {
                    // Slider has no read-only mode; read-only
                    // number rows render disabled (documented).
                    let mut slider = Slider::new(row_id.clone(), *min, *max, *value)
                        .disabled(row.disabled || row.read_only);
                    if let Some(step) = step {
                        slider = slider.step(*step);
                    }
                    if let Some(theme) = &self.theme {
                        slider = slider.theme(theme.clone());
                    }
                    if let Some(handler) = &on_change {
                        let handler = handler.clone();
                        let (min, max, step) = (*min, *max, *step);
                        slider = slider.on_change(move |next, window, cx| {
                            handler(
                                row_ix,
                                PropertyValue::Number {
                                    value: next,
                                    min,
                                    max,
                                    step,
                                },
                                window,
                                cx,
                            );
                        });
                    }
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .child(slider)
                        .into_any_element()
                }
                PropertyValue::Text(text) => {
                    match self
                        .text_editors
                        .get(row_ix)
                        .and_then(|editor| editor.clone())
                    {
                        Some(editor) => div()
                            .flex_1()
                            .min_w(px(0.0))
                            .child(editor)
                            .into_any_element(),
                        None => div()
                            .flex_1()
                            .min_w(px(0.0))
                            .text_color(colors.get(SemanticColor::Foreground))
                            .child(text.clone())
                            .into_any_element(),
                    }
                }
            };
            let mut value_info = AccessibilityInfo::for_role(SemanticRole::GridCell);
            value_info.name = Some(row.label.clone().into());
            value_info.grid_row = Some(row_ix as i32);
            value_info.grid_column = Some(1);
            value_info.grid_row_span = Some(1);
            value_info.grid_column_span = Some(1);
            let value_cell = wrap_accessible(editor, value_info, None);

            let mut row_info = AccessibilityInfo::for_role(SemanticRole::GridRow);
            row_info.grid_row = Some(row_ix as i32);
            row_info.grid_row_span = Some(1);
            row_info.grid_column_span = Some(1);
            let row_element = div()
                .id(row_id)
                .flex()
                .flex_row()
                .items_center()
                .gap(tokens.spacing(2.0))
                .child(label_cell)
                .child(value_cell);
            body = body.child(wrap_accessible(
                row_element.into_any_element(),
                row_info,
                None,
            ));
        }

        let column = div()
            .id(comp_id.clone())
            .flex()
            .flex_col()
            .flex_1()
            .child(body);
        let element = self
            .styles
            .apply_all(column, &theme, false)
            .into_any_element();
        wrap_accessible(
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
