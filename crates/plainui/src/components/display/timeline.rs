//! Timeline: vertical or horizontal event list (dot + connector
//! line + title/time/description per event).

use crate::responsive::{TextLayoutDirection, resolve_layout_direction_for_texts};
use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::text_engine::ParagraphDirection;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};
use gpui::{AnyElement, ElementId, Hsla, IntoElement, ParentElement, Styled, div};

/// Timeline reading direction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TimelineOrientation {
    /// Events stack top-to-bottom (default).
    #[default]
    Vertical,
    /// Events run left-to-right.
    Horizontal,
}

/// One timeline event.
pub struct TimelineEvent {
    title: gpui::SharedString,
    time: Option<gpui::SharedString>,
    description: Option<gpui::SharedString>,
    content: Option<AnyElement>,
    icon: Option<AnyElement>,
    dot_color: Option<SemanticColor>,
}

impl std::fmt::Debug for TimelineEvent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TimelineEvent")
            .field("title", &self.title)
            .field("time", &self.time)
            .finish_non_exhaustive()
    }
}

impl TimelineEvent {
    /// New event with `title`.
    #[must_use]
    pub fn new(title: impl Into<gpui::SharedString>) -> TimelineEvent {
        TimelineEvent {
            title: title.into(),
            time: None,
            description: None,
            content: None,
            icon: None,
            dot_color: None,
        }
    }

    /// Timestamp/label shown under the title (muted, small).
    #[must_use]
    pub fn time(mut self, time: impl Into<gpui::SharedString>) -> TimelineEvent {
        self.time = Some(time.into());
        self
    }

    /// Description text under the title/time.
    #[must_use]
    pub fn description(mut self, description: impl Into<gpui::SharedString>) -> TimelineEvent {
        self.description = Some(description.into());
        self
    }

    /// Extra body content under the description.
    #[must_use]
    pub fn child(mut self, content: impl IntoElement) -> TimelineEvent {
        self.content = Some(content.into_any_element());
        self
    }

    /// Custom content inside the dot (replaces the filled dot).
    #[must_use]
    pub fn icon(mut self, icon: impl IntoElement) -> TimelineEvent {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// Dot colour role (defaults to primary).
    #[must_use]
    pub fn dot_color(mut self, color: SemanticColor) -> TimelineEvent {
        self.dot_color = Some(color);
        self
    }
}

/// Reusable timeline configuration (static data only; events stay on
/// the builder). Apply with `.config(..)`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TimelineConfig {
    /// Orientation.
    pub orientation: Option<TimelineOrientation>,
    /// Alternate event sides (vertical only; horizontal layout is
    /// inherently centred and ignores this flag).
    pub alternate: Option<bool>,
    /// Requested writing direction (default `Auto`).
    pub direction: Option<ParagraphDirection>,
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
}

impl TimelineConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> TimelineConfig {
        TimelineConfig {
            orientation: None,
            alternate: None,
            direction: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set orientation.
    #[must_use]
    pub const fn orientation(mut self, value: TimelineOrientation) -> TimelineConfig {
        self.orientation = Some(value);
        self
    }

    /// Set requested writing direction.
    #[must_use]
    pub const fn direction(mut self, value: ParagraphDirection) -> TimelineConfig {
        self.direction = Some(value);
        self
    }

    /// Set alternate.
    #[must_use]
    pub const fn alternate(mut self, value: bool) -> TimelineConfig {
        self.alternate = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> TimelineConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> TimelineConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> TimelineConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> TimelineConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> TimelineConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> TimelineConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}

/// Vertical/horizontal list of [`TimelineEvent`]s.
pub struct Timeline {
    theme: Option<Theme>,
    orientation: TimelineOrientation,
    alternate: bool,
    direction: ParagraphDirection,
    events: Vec<TimelineEvent>,
    styles: StyleProps,
    identity: Option<ElementId>,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for Timeline {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Timeline")
            .field("orientation", &self.orientation)
            .field("events", &self.events.len())
            .finish_non_exhaustive()
    }
}

impl Timeline {
    /// New empty vertical timeline.
    #[must_use]
    pub fn new() -> Timeline {
        let timeline = Timeline {
            theme: None,
            orientation: TimelineOrientation::default(),
            alternate: false,
            direction: ParagraphDirection::Auto,
            events: Vec::new(),
            styles: StyleProps::default(),
            identity: None,
            motion: None,
            effect: None,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::List,
            ),
        };
        timeline.config((*crate::config::current().timeline).clone())
    }

    /// Reusable style overrides (merged over the component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> Timeline {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> Timeline {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> Timeline {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> Timeline {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> Timeline {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> Timeline {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> Timeline {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> Timeline {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Apply a reusable [`TimelineConfig`]: only set fields are
    /// applied; later builders override the config.
    /// Constructors auto-apply the global/scoped config first
    /// (built-in → global/scoped → explicit `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: TimelineConfig) -> Timeline {
        if let Some(v) = config.orientation {
            self.orientation = v;
        }
        if let Some(v) = config.alternate {
            self.alternate = v;
        }
        if let Some(v) = config.direction {
            self.direction = v;
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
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
    pub fn theme(mut self, theme: Theme) -> Timeline {
        self.theme = Some(theme);
        self
    }

    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(mut self, config: crate::accessibility::AccessibilityConfig) -> Timeline {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text and tooltip).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Timeline {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> Timeline {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> Timeline {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }

    /// Explicit element identity for config-level motion/effect state.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Timeline {
        self.identity = Some(id.into());
        self
    }

    /// Stable list key for config-level motion/effect identity
    /// (alias of `.id(..)`).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> Timeline {
        self.identity = Some(key.into());
        self
    }

    /// Orientation.
    #[must_use]
    pub fn orientation(mut self, orientation: TimelineOrientation) -> Timeline {
        self.orientation = orientation;
        self
    }

    /// Alternate event sides (vertical only).
    #[must_use]
    pub fn alternate(mut self, alternate: bool) -> Timeline {
        self.alternate = alternate;
        self
    }

    /// Requested writing direction (default `Auto`).
    ///
    /// Resolution samples the event titles in logical order
    /// under `Auto`. Under a resolved RTL direction a
    /// *horizontal* timeline flows right-to-left (first event
    /// at the right; each line-dot-line segment mirrors so the
    /// transparent end stays on the outer edge). A *vertical*
    /// timeline mirrors every row: the rail/dot column moves
    /// to the inline-start (right) edge — equivalently each
    /// row's alternate-side flip is XORed with RTL — and text
    /// alignment follows the rail side. Event order and
    /// colours are unchanged; LTR is unchanged.
    #[must_use]
    pub fn direction(mut self, direction: ParagraphDirection) -> Timeline {
        self.direction = direction;
        self
    }

    /// Resolved writing direction for the current event titles.
    #[must_use]
    pub fn resolved_direction(&self) -> TextLayoutDirection {
        let samples: Vec<&str> = self
            .events
            .iter()
            .map(|event| -> &str { event.title.as_ref() })
            .collect();
        resolve_layout_direction_for_texts(self.direction, &samples)
    }

    /// Append an event.
    #[must_use]
    pub fn event(mut self, event: TimelineEvent) -> Timeline {
        self.events.push(event);
        self
    }
}

impl Default for Timeline {
    fn default() -> Timeline {
        Timeline::new()
    }
}

fn event_text(event: &mut TimelineEvent, theme: &Theme, centered: bool, right: bool) -> gpui::Div {
    let tokens = &theme.tokens;
    let mut column = div().flex().flex_col().gap(tokens.spacing(1.0)).flex_1();
    if centered {
        column = column.items_center();
    }
    let align_right = |d: gpui::Div| if right { d.text_right() } else { d };
    column = align_right(
        column.child(
            div()
                .typography_token(tokens, TextSize::Sm, Weight::SemiBold, LineHeight::Snug)
                .text_theme(theme, SemanticColor::Foreground)
                .child(event.title.clone()),
        ),
    );
    if let Some(time) = &event.time {
        column = align_right(
            column.child(
                div()
                    .typography_token(tokens, TextSize::Xs, Weight::Normal, LineHeight::Snug)
                    .text_theme(theme, SemanticColor::MutedForeground)
                    .child(time.clone()),
            ),
        );
    }
    if let Some(description) = &event.description {
        column = align_right(
            column.child(
                div()
                    .typography_token(tokens, TextSize::Sm, Weight::Normal, LineHeight::Normal)
                    .text_theme(theme, SemanticColor::MutedForeground)
                    .child(description.clone()),
            ),
        );
    }
    if let Some(content) = event.content.take() {
        column = column.child(content);
    }
    column
}

impl IntoElement for Timeline {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // item/rail assembly + a11y wiring in one pass
    fn into_element(self) -> AnyElement {
        let comp_id = self.identity.clone();
        let a11y_info = self.accessibility.clone();
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let hairline = tokens.border_width(crate::tokens::BorderWidth::Hairline);
        let line_color: Hsla = theme.colors.get(SemanticColor::Border);
        let total = self.events.len();
        let rtl = self.resolved_direction().is_rtl();

        let element = match self.orientation {
            TimelineOrientation::Vertical => {
                let mut column = div().flex().flex_col().gap(tokens.spacing(4.0));
                for (index, mut event) in self.events.into_iter().enumerate() {
                    // RTL mirrors the base side; `alternate` flips
                    // from the (possibly mirrored) base rail side.
                    let flipped = (self.alternate && index % 2 == 1) ^ rtl;
                    let dot_fill: Hsla = theme
                        .colors
                        .get(event.dot_color.unwrap_or(SemanticColor::Primary));
                    let dot = match event.icon.take() {
                        Some(icon) => div()
                            .size(tokens.spacing(7.0))
                            .rounded_token(tokens, Radius::Full)
                            .border_1()
                            .border_color(dot_fill)
                            .bg(theme.colors.get(SemanticColor::Surface))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(icon)
                            .into_any_element(),
                        None => div()
                            .size(tokens.spacing(3.0))
                            .rounded_token(tokens, Radius::Full)
                            .bg(dot_fill)
                            .into_any_element(),
                    };
                    let mut rail = div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .flex_none()
                        .w(tokens.spacing(7.0));
                    rail = rail.child(dot);
                    if index + 1 < total {
                        rail = rail.child(div().w(hairline).flex_1().bg(line_color));
                    }
                    let text = event_text(&mut event, &theme, false, flipped);
                    let mut row = div().flex().flex_row().gap(tokens.spacing(3.0));
                    row = if flipped {
                        row.flex_row_reverse().child(text).child(rail)
                    } else {
                        row.child(rail).child(text)
                    };
                    column = column.child(row);
                }
                column
            }
            TimelineOrientation::Horizontal => {
                let mut row = div().flex().flex_row().gap(tokens.spacing(4.0));
                if rtl {
                    row = row.flex_row_reverse();
                }
                for (index, mut event) in self.events.into_iter().enumerate() {
                    let dot_fill: Hsla = theme
                        .colors
                        .get(event.dot_color.unwrap_or(SemanticColor::Primary));
                    let dot = match event.icon.take() {
                        Some(icon) => div()
                            .size(tokens.spacing(7.0))
                            .rounded_token(tokens, Radius::Full)
                            .border_1()
                            .border_color(dot_fill)
                            .bg(theme.colors.get(SemanticColor::Surface))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(icon)
                            .into_any_element(),
                        None => div()
                            .size(tokens.spacing(3.0))
                            .rounded_token(tokens, Radius::Full)
                            .bg(dot_fill)
                            .into_any_element(),
                    };
                    // Line–dot–line segment: transparent at the ends,
                    // filled between neighbouring dots. The line sits
                    // in the dot row, so no absolute positioning is
                    // needed and dots stay aligned with their text
                    // column by construction.
                    let left_line = if index == 0 {
                        div().flex_1()
                    } else {
                        div().flex_1().h(hairline).bg(line_color)
                    };
                    let right_line = if index + 1 == total {
                        div().flex_1()
                    } else {
                        div().flex_1().h(hairline).bg(line_color)
                    };
                    let mut segment = div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .w_full()
                        .gap(tokens.spacing(2.0))
                        .child(left_line)
                        .child(dot)
                        .child(right_line);
                    if rtl {
                        // Keep the transparent end segment on the
                        // outer (inline-start) edge.
                        segment = segment.flex_row_reverse();
                    }
                    let mut item = div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .flex_1()
                        .gap(tokens.spacing(2.0))
                        .child(segment);
                    item = item.child(event_text(&mut event, &theme, true, false));
                    row = row.child(item);
                }
                row
            }
        };

        crate::accessibility::wrap_accessible(
            crate::motion::wrap_config_motion_effect(
                self.styles
                    .apply_all(element, &theme, false)
                    .into_any_element(),
                comp_id.as_ref(),
                motion_cfg,
                effect_cfg,
                comp_theme,
            ),
            a11y_info,
            None,
        )
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for TimelineConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for TimelineConfig {
    fn merged(self, other: TimelineConfig) -> TimelineConfig {
        TimelineConfig {
            orientation: other.orientation.or(self.orientation),
            alternate: other.alternate.or(self.alternate),
            direction: other.direction.or(self.direction),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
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
