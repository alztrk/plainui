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
    AnyElement, App, ElementId, Entity, InteractiveElement, IntoElement, ParentElement, Styled,
    Window, div, px,
};
use std::rc::Rc;
use std::sync::Arc;

/// Change handler receiving `(row_index, new_value)`.
pub type PropertyChangeHandler = Rc<dyn Fn(usize, PropertyValue, &mut Window, &mut App) + 'static>;

/// Custom renderer for a row's value cell:
/// `(row_index, value, read_only, disabled, theme)`.
/// Replaces the composed editor (Switch / Slider / supplied
/// text-input entity / static text) inside the value cell;
/// the component still emits the single GridCell accessible
/// node for the cell. The theme is passed instead of the
/// `Window`/`App` pair ListView/DataGrid pass: PropertyGrid
/// renders eagerly in `into_element` (outside any
/// `uniform_list` closure), mirroring `Table::cell_renderer`.
pub type PropertyValueRenderer =
    Rc<dyn Fn(usize, &PropertyValue, bool, bool, &Theme) -> AnyElement + 'static>;

/// Custom renderer for a row's label cell content:
/// `(row_index, label, theme)`. Replaces only the label text
/// inside the label cell frame; the component still emits the
/// single GridCell accessible node for the cell.
pub type PropertyLabelRenderer = Rc<dyn Fn(usize, &str, &Theme) -> AnyElement + 'static>;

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

/// Reusable propertygrid configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PropertyGridConfig {
    /// Label column width in logical px.
    pub label_width: Option<f32>,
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

impl PropertyGridConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> PropertyGridConfig {
        PropertyGridConfig {
            label_width: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set label_width.
    #[must_use]
    pub const fn label_width(mut self, value: f32) -> PropertyGridConfig {
        self.label_width = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> PropertyGridConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> PropertyGridConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> PropertyGridConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> PropertyGridConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> PropertyGridConfig {
        self.custom_variant = Some(style);
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> PropertyGridConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> PropertyGridConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}

/// Label/value property editor grid (controlled).
pub struct PropertyGrid {
    id: ElementId,
    rows: Vec<PropertyRow>,
    on_change: Option<PropertyChangeHandler>,
    value_renderer: Option<PropertyValueRenderer>,
    label_renderer: Option<PropertyLabelRenderer>,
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
    /// The active global/scoped config is applied over the
    /// built-in defaults, so explicit `.config(..)`/builders
    /// still win.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, rows: Vec<PropertyRow>) -> PropertyGrid {
        let mut property_grid = PropertyGrid {
            id: id.into(),
            rows,
            on_change: None,
            value_renderer: None,
            label_renderer: None,
            text_editors: Vec::new(),
            label_width: 160.0,
            theme: None,
            styles: StyleProps::default(),
            motion: None,
            effect: None,
            accessibility: AccessibilityInfo::for_role(SemanticRole::Grid),
        };
        let defaults = crate::config::current().property_grid.clone();
        if let Some(v) = defaults.label_width {
            property_grid.label_width = crate::motion::sanitize(v).max(1.0);
        }
        if let Some(motion) = defaults.motion {
            property_grid.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            property_grid.effect = Some(*effect);
        }
        property_grid.config((*crate::config::current().property_grid).clone())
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

    /// Apply a reusable [`PropertyGridConfig`]: only set fields are applied;
    /// later builders override the config.
    #[must_use]
    pub fn config(mut self, config: PropertyGridConfig) -> PropertyGrid {
        if let Some(v) = config.label_width {
            self.label_width = crate::motion::sanitize(v).max(1.0);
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

    /// Custom renderer for each row's value cell
    /// `(row_index, value, read_only, disabled, theme)`;
    /// defaults to
    /// the composed editors (Switch for `Bool`, Slider for
    /// `Number`, supplied text-input entity or static text
    /// for `Text`). When set, it replaces the editor for
    /// every row: the built-in editors are not rendered and
    /// the component does not fire `on_change` for custom
    /// values — the renderer owns editing and must honor
    /// `read_only`/`disabled` itself. The single GridCell
    /// accessible node for the value cell is still emitted by
    /// the component, so the renderer must not add its own
    /// accessible cell wrapper.
    #[must_use]
    pub fn value_renderer(
        mut self,
        renderer: impl Fn(usize, &PropertyValue, bool, bool, &Theme) -> AnyElement + 'static,
    ) -> PropertyGrid {
        self.value_renderer = Some(Rc::new(renderer));
        self
    }

    /// Custom renderer for each row's label content
    /// `(row_index, label, theme)`; defaults to plain text labels
    /// inside the muted, fixed-width label cell frame. The
    /// single GridCell accessible node for the label cell is
    /// still emitted by the component.
    #[must_use]
    pub fn label_renderer(
        mut self,
        renderer: impl Fn(usize, &str, &Theme) -> AnyElement + 'static,
    ) -> PropertyGrid {
        self.label_renderer = Some(Rc::new(renderer));
        self
    }
}

impl IntoElement for PropertyGrid {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // row/editor assembly + a11y wiring in one pass
    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let tokens = theme.tokens.clone();
        let colors = theme.colors.clone();
        let comp_id = self.id.clone();
        let on_change = self.on_change.clone();
        let value_renderer = self.value_renderer.clone();
        let label_renderer = self.label_renderer.clone();
        let label_width = px(self.label_width.max(1.0));

        let mut body = div()
            .id((comp_id.clone(), "body"))
            .flex()
            .flex_col()
            .gap(tokens.spacing(1.0))
            .p(tokens.spacing(2.0));
        for (row_ix, row) in self.rows.iter().enumerate() {
            let row_id = ElementId::NamedChild(
                Arc::new(ElementId::NamedChild(
                    Arc::new(comp_id.clone()),
                    "row".into(),
                )),
                row_ix.to_string().into(),
            );
            // Label cell.
            let mut label_info = AccessibilityInfo::for_role(SemanticRole::GridCell);
            label_info.name = Some(row.label.clone().into());
            label_info.grid_row = Some(i32::try_from(row_ix).unwrap_or(i32::MAX));
            label_info.grid_column = Some(0);
            label_info.grid_row_span = Some(1);
            label_info.grid_column_span = Some(1);
            let label_content: AnyElement = match &label_renderer {
                Some(renderer) => renderer(row_ix, &row.label, &theme),
                None => div().child(row.label.clone()).into_any_element(),
            };
            let label_cell = wrap_accessible(
                div()
                    .flex_none()
                    .w(label_width)
                    .items_center()
                    .text_color(colors.get(SemanticColor::MutedForeground))
                    .child(label_content)
                    .into_any_element(),
                label_info,
                None,
            );

            // Value editor cell, composed per value type. A
            // custom value_renderer replaces the composed
            // editor entirely (see `value_renderer` docs).
            let editor: AnyElement = match &value_renderer {
                Some(renderer) => renderer(row_ix, &row.value, row.read_only, row.disabled, &theme),
                None => match &row.value {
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
                            .and_then(std::clone::Clone::clone)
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
                },
            };
            let mut value_info = AccessibilityInfo::for_role(SemanticRole::GridCell);
            value_info.name = Some(row.label.clone().into());
            value_info.grid_row = Some(i32::try_from(row_ix).unwrap_or(i32::MAX));
            value_info.grid_column = Some(1);
            value_info.grid_row_span = Some(1);
            value_info.grid_column_span = Some(1);
            let value_cell = wrap_accessible(editor, value_info, None);

            let mut row_info = AccessibilityInfo::for_role(SemanticRole::GridRow);
            row_info.grid_row = Some(i32::try_from(row_ix).unwrap_or(i32::MAX));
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

impl crate::accessibility::ComponentAccessibilityConfig for PropertyGridConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for PropertyGridConfig {
    fn merged(self, other: PropertyGridConfig) -> PropertyGridConfig {
        PropertyGridConfig {
            label_width: other.label_width.or(self.label_width),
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
