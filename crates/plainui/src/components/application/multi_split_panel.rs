//! MultiSplitPanel: 3+ resizable panes separated by independent
//! draggable and keyboard-accessible dividers.
//!
//! Built alongside [`SplitPanel`](super::split_panel::SplitPanel)
//! and [`ResizablePanel`](super::resizable_panel::ResizablePanel)
//! without altering their two-pane APIs. Supports controlled
//! (`ratios` / `snapshot` + `on_resize`) and uncontrolled
//! ([`MultiSplitPanelHandle`]) usage, per-pane min/max ratio and
//! pixel constraints, collapsible panes with restore ratios,
//! proportional water-filling normalization, double-click pair
//! reset, keyboard resizing (arrows, Shift+arrows, Home, End,
//! Enter/Space collapse toggle), `Escape` drag cancellation,
//! `Theme` & `Density` token sizing, [`MotionPreference`] awareness,
//! and [`LayoutMultiSplitPersistence`] integration.

use super::layout_persistence::{LayoutMultiSplitPersistence, SplitPaneState};
use crate::app::persistence::PersistStore;
use crate::components::display::separator::Orientation;
use crate::motion::MotionPreference;
use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{BorderWidth, Density, Radius, Tokens};
use gpui::{
    AnyElement, App, AppContext, CursorStyle, DefiniteLength, DragMoveEvent, ElementId,
    FocusHandle, InteractiveElement, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent,
    MouseUpEvent, ParentElement, Pixels, Render, StatefulInteractiveElement, Styled, Window,
    WindowId, div, px,
};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Default minimum ratio for panes when not explicitly specified.
pub const DEFAULT_MIN_RATIO: f32 = 0.05;

/// Default fine keyboard step applied per arrow press.
pub const DEFAULT_KEYBOARD_STEP: f32 = 0.01;

/// Default coarse keyboard step applied per `Shift+Arrow` press.
pub const DEFAULT_KEYBOARD_COARSE_STEP: f32 = 0.05;

/// Ratio distance within which a drag snaps to a configured snap point.
pub const MULTI_SPLIT_SNAP_THRESHOLD: f32 = 0.02;

const EPSILON: f32 = 1e-6;

/// Resize callback receiving the normalized [`MultiSplitSnapshot`].
pub type MultiSplitResizeHandler = Rc<dyn Fn(MultiSplitSnapshot, &mut Window, &mut App) + 'static>;

/// Pure constraints and collapse settings for one pane.
#[derive(Clone, Debug, PartialEq)]
pub struct SplitPaneConstraints {
    /// Stable pane identifier (used in snapshots, accessibility labels, and persistence).
    pub id: String,
    /// Preferred / default ratio used for initial layout and reset.
    pub default_ratio: f32,
    /// Minimum ratio in `0.0..=1.0` (default [`DEFAULT_MIN_RATIO`]).
    pub min_ratio: f32,
    /// Maximum ratio in `0.0..=1.0` (default `1.0`).
    pub max_ratio: f32,
    /// Optional minimum size in logical px (enforced during pointer drags).
    pub min_px: Option<f32>,
    /// Optional maximum size in logical px (enforced during pointer drags).
    pub max_px: Option<f32>,
    /// Whether this pane may collapse to `0.0` (default `false`).
    pub collapsible: bool,
    /// Optional ratio threshold below which dragging collapses this pane
    /// (`None` defaults to `eff_min * 0.5`).
    pub collapse_threshold: Option<f32>,
}

impl SplitPaneConstraints {
    /// Create pane constraints with `id` and preferred `default_ratio`.
    #[must_use]
    pub fn new(id: impl Into<String>, default_ratio: f32) -> SplitPaneConstraints {
        SplitPaneConstraints {
            id: id.into(),
            default_ratio: sanitize_nonnegative(default_ratio),
            min_ratio: DEFAULT_MIN_RATIO,
            max_ratio: 1.0,
            min_px: None,
            max_px: None,
            collapsible: false,
            collapse_threshold: None,
        }
    }

    /// Set preferred/default ratio.
    #[must_use]
    pub fn default_ratio(mut self, ratio: f32) -> SplitPaneConstraints {
        self.default_ratio = sanitize_nonnegative(ratio);
        self
    }

    /// Set minimum ratio (`0.0..=1.0`).
    #[must_use]
    pub fn min_ratio(mut self, min_ratio: f32) -> SplitPaneConstraints {
        self.min_ratio = sanitize_unit(min_ratio);
        self
    }

    /// Set maximum ratio (`0.0..=1.0`).
    #[must_use]
    pub fn max_ratio(mut self, max_ratio: f32) -> SplitPaneConstraints {
        self.max_ratio = sanitize_unit(max_ratio);
        self
    }

    /// Set minimum logical pixel size (enforced during drags).
    #[must_use]
    pub fn min_px(mut self, min_px: f32) -> SplitPaneConstraints {
        self.min_px = Some(sanitize_nonnegative(min_px));
        self
    }

    /// Set maximum logical pixel size (enforced during drags).
    #[must_use]
    pub fn max_px(mut self, max_px: f32) -> SplitPaneConstraints {
        self.max_px = Some(sanitize_nonnegative(max_px));
        self
    }

    /// Enable or disable collapsing for this pane.
    #[must_use]
    pub const fn collapsible(mut self, collapsible: bool) -> SplitPaneConstraints {
        self.collapsible = collapsible;
        self
    }

    /// Set explicit snap-to-collapse ratio threshold (`0.0..=1.0`).
    #[must_use]
    pub fn collapse_threshold(mut self, threshold: f32) -> SplitPaneConstraints {
        self.collapse_threshold = Some(sanitize_unit(threshold));
        self
    }
}

/// One pane definition passed to [`MultiSplitPanel::pane`] or [`MultiSplitPanel::panes`].
pub struct SplitPane {
    constraints: SplitPaneConstraints,
    content: AnyElement,
    initial_collapsed: bool,
}

impl std::fmt::Debug for SplitPane {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SplitPane")
            .field("constraints", &self.constraints)
            .field("initial_collapsed", &self.initial_collapsed)
            .finish_non_exhaustive()
    }
}

impl SplitPane {
    /// New pane with stable `id` and child `content` (default preferred ratio `1.0`).
    #[must_use]
    pub fn new(id: impl Into<String>, content: impl IntoElement) -> SplitPane {
        SplitPane {
            constraints: SplitPaneConstraints::new(id, 1.0),
            content: content.into_any_element(),
            initial_collapsed: false,
        }
    }

    /// Replace this pane's [`SplitPaneConstraints`].
    #[must_use]
    pub fn constraints(mut self, constraints: SplitPaneConstraints) -> SplitPane {
        self.constraints = constraints;
        self
    }

    /// Preferred/default ratio for this pane (normalized across panes).
    #[must_use]
    pub fn default_ratio(mut self, ratio: f32) -> SplitPane {
        self.constraints.default_ratio = sanitize_nonnegative(ratio);
        self
    }

    /// Alias for [`Self::default_ratio`] setting this pane's preferred ratio.
    #[must_use]
    pub fn preferred_ratio(self, ratio: f32) -> SplitPane {
        self.default_ratio(ratio)
    }

    /// Minimum ratio (`0.0..=1.0`).
    #[must_use]
    pub fn min_ratio(mut self, min_ratio: f32) -> SplitPane {
        self.constraints.min_ratio = sanitize_unit(min_ratio);
        self
    }

    /// Maximum ratio (`0.0..=1.0`).
    #[must_use]
    pub fn max_ratio(mut self, max_ratio: f32) -> SplitPane {
        self.constraints.max_ratio = sanitize_unit(max_ratio);
        self
    }

    /// Minimum size in logical px during drags.
    #[must_use]
    pub fn min_px(mut self, min_px: f32) -> SplitPane {
        self.constraints.min_px = Some(sanitize_nonnegative(min_px));
        self
    }

    /// Maximum size in logical px during drags.
    #[must_use]
    pub fn max_px(mut self, max_px: f32) -> SplitPane {
        self.constraints.max_px = Some(sanitize_nonnegative(max_px));
        self
    }

    /// Allow collapsing this pane.
    #[must_use]
    pub const fn collapsible(mut self, collapsible: bool) -> SplitPane {
        self.constraints.collapsible = collapsible;
        self
    }

    /// Explicit snap-to-collapse ratio threshold.
    #[must_use]
    pub fn collapse_threshold(mut self, threshold: f32) -> SplitPane {
        self.constraints.collapse_threshold = Some(sanitize_unit(threshold));
        self
    }

    /// Initial collapsed state (honored when at least one pane remains open).
    #[must_use]
    pub const fn collapsed(mut self, collapsed: bool) -> SplitPane {
        self.initial_collapsed = collapsed;
        self
    }
}

/// Normalized snapshot of all panes in a [`MultiSplitPanel`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MultiSplitSnapshot {
    /// Ordered pane states (matching panel pane order).
    pub panes: Vec<SplitPaneState>,
}

impl MultiSplitSnapshot {
    /// Normalized ratios for all panes in order.
    #[must_use]
    pub fn ratios(&self) -> Vec<f32> {
        self.panes.iter().map(|pane| pane.ratio).collect()
    }

    /// Look up one pane state by id.
    #[must_use]
    pub fn pane(&self, id: &str) -> Option<&SplitPaneState> {
        self.panes.iter().find(|pane| pane.id == id)
    }

    /// Look up one pane's normalized ratio by id.
    #[must_use]
    pub fn ratio(&self, id: &str) -> Option<f32> {
        self.pane(id).map(|pane| pane.ratio)
    }

    /// Whether the named pane is collapsed (`false` if unknown).
    #[must_use]
    pub fn is_collapsed(&self, id: &str) -> bool {
        self.pane(id).is_some_and(|pane| pane.collapsed)
    }
}

/// Token-derived divider geometry for [`MultiSplitPanel`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MultiSplitMetrics {
    /// Default divider hit-target thickness (`spacing(1.5)` — `6.0px` at Comfortable).
    pub divider_size: Pixels,
    /// Center hairline stroke width (`border_width(Thin)`).
    pub hairline_width: Pixels,
    /// Grip pill length along the divider axis (`spacing(6.0)`).
    pub grip_length: Pixels,
    /// Grip pill thickness across the divider axis (`border_width(Medium)`).
    pub grip_thickness: Pixels,
    /// Focus border thickness on a focused divider (`border_width(Medium)`).
    pub focus_border_width: Pixels,
    /// Corner radius for the grip pill (`radius(Full)`).
    pub grip_radius: Pixels,
}

impl MultiSplitMetrics {
    /// Compute divider metrics from [`Tokens`] (incorporating active [`Density`]).
    #[must_use]
    pub fn from_tokens(tokens: &Tokens) -> MultiSplitMetrics {
        MultiSplitMetrics {
            divider_size: tokens.spacing(1.5).max(px(1.0)),
            hairline_width: tokens.border_width(BorderWidth::Thin),
            grip_length: tokens.spacing(6.0),
            grip_thickness: tokens.border_width(BorderWidth::Medium),
            focus_border_width: tokens.border_width(BorderWidth::Medium),
            grip_radius: tokens.radius(Radius::Full),
        }
    }

    /// Compute divider metrics from a [`Theme`].
    #[must_use]
    pub fn from_theme(theme: &Theme) -> MultiSplitMetrics {
        MultiSplitMetrics::from_tokens(&theme.tokens)
    }
}

/// Keyboard operation executed on a focused divider.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DividerKeyboardAction {
    /// Adjust divider by a signed ratio delta (negative shrinks `k`, positive grows `k`).
    Step(f32),
    /// Move divider to the minimum valid position for pane `k`.
    Home,
    /// Move divider to the maximum valid position for pane `k`.
    End,
    /// Toggle collapse on an adjacent collapsible pane (prefers `k`, then `k + 1`).
    ToggleCollapse,
    /// Reset adjacent pair `(k, k + 1)` to their preferred ratio proportion.
    ResetPair,
}

#[derive(Clone, Debug, Default)]
struct MultiSplitState {
    panes: Vec<SplitPaneState>,
    restore_ratios: Vec<f32>,
    constraints: Vec<SplitPaneConstraints>,
}

/// Shared uncontrolled state handle for [`MultiSplitPanel::uncontrolled`].
#[derive(Clone, Debug)]
pub struct MultiSplitPanelHandle(Rc<RefCell<MultiSplitState>>);

impl MultiSplitPanelHandle {
    /// Create a handle seeded with initial `ratios` (normalized on first render
    /// against the panel's pane definitions).
    #[must_use]
    pub fn new(ratios: &[f32]) -> MultiSplitPanelHandle {
        let panes: Vec<SplitPaneState> = ratios
            .iter()
            .enumerate()
            .map(|(index, &ratio)| SplitPaneState::new(format!("pane-{index}"), ratio, false))
            .collect();
        let restore_ratios: Vec<f32> = panes.iter().map(|pane| pane.ratio).collect();
        MultiSplitPanelHandle(Rc::new(RefCell::new(MultiSplitState {
            panes,
            restore_ratios,
            constraints: Vec::new(),
        })))
    }

    /// Create a handle seeded with explicit [`SplitPaneState`] entries.
    #[must_use]
    pub fn from_panes(panes: Vec<SplitPaneState>) -> MultiSplitPanelHandle {
        let restore_ratios: Vec<f32> = panes.iter().map(|pane| pane.ratio).collect();
        MultiSplitPanelHandle(Rc::new(RefCell::new(MultiSplitState {
            panes,
            restore_ratios,
            constraints: Vec::new(),
        })))
    }

    /// Current pane snapshot.
    #[must_use]
    pub fn snapshot(&self) -> MultiSplitSnapshot {
        MultiSplitSnapshot {
            panes: self.0.borrow().panes.clone(),
        }
    }

    /// Current pane ratios in order.
    #[must_use]
    pub fn ratios(&self) -> Vec<f32> {
        self.0
            .borrow()
            .panes
            .iter()
            .map(|pane| pane.ratio)
            .collect()
    }

    /// Ratio of pane at `index`, if present.
    #[must_use]
    pub fn ratio(&self, index: usize) -> Option<f32> {
        self.0.borrow().panes.get(index).map(|pane| pane.ratio)
    }

    /// Whether pane at `index` is collapsed (`false` if out of bounds).
    #[must_use]
    pub fn is_collapsed(&self, index: usize) -> bool {
        self.0
            .borrow()
            .panes
            .get(index)
            .is_some_and(|pane| pane.collapsed)
    }

    /// Replace ratios (normalized against known constraints when available).
    pub fn set_ratios(&self, ratios: &[f32]) {
        let mut guard = self.0.borrow_mut();
        let state = &mut *guard;
        if !state.constraints.is_empty() && state.constraints.len() == ratios.len() {
            let collapsed: Vec<bool> = state.panes.iter().map(|p| p.collapsed).collect();
            let normalized = normalize_multi_split(&state.constraints, ratios, &collapsed);
            state.panes = normalized;
            ensure_restore_len(&mut state.restore_ratios, &state.panes, &state.constraints);
            for (idx, pane) in state.panes.iter().enumerate() {
                if !pane.collapsed && pane.ratio > EPSILON {
                    state.restore_ratios[idx] = pane.ratio;
                }
            }
            return;
        }
        state.panes = ratios
            .iter()
            .enumerate()
            .map(|(idx, &ratio)| {
                let id = state
                    .panes
                    .get(idx)
                    .map_or_else(|| format!("pane-{idx}"), |pane| pane.id.clone());
                let collapsed = state.panes.get(idx).is_some_and(|pane| pane.collapsed);
                SplitPaneState::new(id, ratio, collapsed)
            })
            .collect();
        state.restore_ratios = state.panes.iter().map(|pane| pane.ratio).collect();
    }

    /// Replace the handle's snapshot directly (normalized when constraints are known).
    pub fn set_snapshot(&self, snapshot: MultiSplitSnapshot) {
        let mut guard = self.0.borrow_mut();
        let state = &mut *guard;
        if !state.constraints.is_empty() && state.constraints.len() == snapshot.panes.len() {
            let ratios: Vec<f32> = snapshot.panes.iter().map(|p| p.ratio).collect();
            let collapsed: Vec<bool> = snapshot.panes.iter().map(|p| p.collapsed).collect();
            state.panes = normalize_multi_split(&state.constraints, &ratios, &collapsed);
            ensure_restore_len(&mut state.restore_ratios, &state.panes, &state.constraints);
        } else {
            state.panes = snapshot.panes;
            state.restore_ratios = state.panes.iter().map(|p| p.ratio).collect();
        }
    }

    /// Collapse or expand pane at `index` (honors collapsible & last-open-pane rules
    /// once constraints have been registered on render).
    pub fn set_collapsed(&self, index: usize, collapsed: bool) {
        let mut state = self.0.borrow_mut();
        if state.constraints.is_empty() {
            if let Some(pane) = state.panes.get_mut(index) {
                pane.collapsed = collapsed;
            }
            return;
        }
        let constraints = state.constraints.clone();
        let current = state.panes.clone();
        ensure_restore_len(&mut state.restore_ratios, &current, &constraints);
        let next = set_pane_collapsed(
            &constraints,
            &current,
            &mut state.restore_ratios,
            index,
            collapsed,
        );
        state.panes = next;
    }

    /// Toggle collapse state for pane at `index`.
    pub fn toggle_collapsed(&self, index: usize) {
        let currently_collapsed = self.is_collapsed(index);
        self.set_collapsed(index, !currently_collapsed);
    }

    /// Reset all panes to their preferred default ratios and uncollapsed state.
    pub fn reset(&self) {
        let mut state = self.0.borrow_mut();
        if state.constraints.is_empty() {
            return;
        }
        let constraints = state.constraints.clone();
        let next = reset_all_panes(&constraints);
        state.restore_ratios = next.iter().map(|p| p.ratio).collect();
        state.panes = next;
    }

    fn sync_and_read(
        &self,
        constraints: &[SplitPaneConstraints],
        initial_collapsed: &[bool],
    ) -> (Vec<SplitPaneState>, Vec<f32>) {
        let mut state = self.0.borrow_mut();
        state.constraints = constraints.to_vec();
        let n = constraints.len();
        if n == 0 {
            state.panes.clear();
            state.restore_ratios.clear();
            return (Vec::new(), Vec::new());
        }
        let matching_len = state.panes.len() == n;
        let ratios: Vec<f32> = if matching_len {
            state.panes.iter().map(|p| p.ratio).collect()
        } else {
            constraints
                .iter()
                .map(|c| {
                    state
                        .panes
                        .iter()
                        .find(|p| p.id == c.id)
                        .map_or(c.default_ratio, |p| p.ratio)
                })
                .collect()
        };
        let collapsed: Vec<bool> = if matching_len {
            state.panes.iter().map(|p| p.collapsed).collect()
        } else {
            constraints
                .iter()
                .enumerate()
                .map(|(idx, c)| {
                    state.panes.iter().find(|p| p.id == c.id).map_or_else(
                        || initial_collapsed.get(idx).copied().unwrap_or(false),
                        |p| p.collapsed,
                    )
                })
                .collect()
        };
        let normalized = normalize_multi_split(constraints, &ratios, &collapsed);
        ensure_restore_len(&mut state.restore_ratios, &normalized, constraints);
        state.panes.clone_from(&normalized);
        (normalized, state.restore_ratios.clone())
    }

    fn write_runtime(&self, panes: Vec<SplitPaneState>, restore_ratios: Vec<f32>) {
        let mut state = self.0.borrow_mut();
        state.panes = panes;
        state.restore_ratios = restore_ratios;
    }
}

/// Reusable configuration for [`MultiSplitPanel`] (static data only).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MultiSplitPanelConfig {
    /// Split axis orientation.
    pub orientation: Option<Orientation>,
    /// Divider thickness in logical px (when `None`, derived from theme tokens + density).
    pub divider_size: Option<f32>,
    /// Fine keyboard resize step per arrow press.
    pub keyboard_step: Option<f32>,
    /// Coarse keyboard resize step per `Shift+Arrow` press.
    pub keyboard_coarse_step: Option<f32>,
    /// Optional density override.
    pub density: Option<Density>,
    /// Optional motion preference override.
    pub motion_preference: Option<MotionPreference>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<Style>,
}

impl MultiSplitPanelConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> MultiSplitPanelConfig {
        MultiSplitPanelConfig {
            orientation: None,
            divider_size: None,
            keyboard_step: None,
            keyboard_coarse_step: None,
            density: None,
            motion_preference: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
        }
    }

    /// Set orientation.
    #[must_use]
    pub const fn orientation(mut self, value: Orientation) -> MultiSplitPanelConfig {
        self.orientation = Some(value);
        self
    }

    /// Set explicit divider thickness in logical px.
    #[must_use]
    pub const fn divider_size(mut self, value: f32) -> MultiSplitPanelConfig {
        self.divider_size = Some(value);
        self
    }

    /// Set fine keyboard step.
    #[must_use]
    pub const fn keyboard_step(mut self, value: f32) -> MultiSplitPanelConfig {
        self.keyboard_step = Some(value);
        self
    }

    /// Set coarse (`Shift`) keyboard step.
    #[must_use]
    pub const fn keyboard_coarse_step(mut self, value: f32) -> MultiSplitPanelConfig {
        self.keyboard_coarse_step = Some(value);
        self
    }

    /// Set density override.
    #[must_use]
    pub const fn density(mut self, value: Density) -> MultiSplitPanelConfig {
        self.density = Some(value);
        self
    }

    /// Set motion preference override.
    #[must_use]
    pub const fn motion_preference(mut self, value: MotionPreference) -> MultiSplitPanelConfig {
        self.motion_preference = Some(value);
        self
    }

    /// Custom visual variant style.
    #[must_use]
    pub const fn custom_variant(mut self, value: Style) -> MultiSplitPanelConfig {
        self.custom_variant = Some(value);
        self
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for MultiSplitPanelConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

/// Pure helper: whether divider hover/transition motion effects are allowed.
#[must_use]
pub const fn allows_divider_motion(
    motion_enabled: bool,
    effective_preference: MotionPreference,
) -> bool {
    motion_enabled && matches!(effective_preference, MotionPreference::Full)
}

#[inline]
fn sanitize_unit(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

#[inline]
fn sanitize_nonnegative(value: f32) -> f32 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        0.0
    }
}

fn ensure_restore_len(
    restore_ratios: &mut Vec<f32>,
    panes: &[SplitPaneState],
    constraints: &[SplitPaneConstraints],
) {
    if restore_ratios.len() == panes.len() {
        for (idx, pane) in panes.iter().enumerate() {
            if !pane.collapsed && pane.ratio > EPSILON {
                restore_ratios[idx] = pane.ratio;
            }
        }
    } else {
        *restore_ratios = panes
            .iter()
            .enumerate()
            .map(|(idx, pane)| {
                if !pane.collapsed && pane.ratio > EPSILON {
                    pane.ratio
                } else {
                    constraints
                        .get(idx)
                        .map_or(0.25, |c| sanitize_unit(c.default_ratio))
                }
            })
            .collect();
    }
}

/// Normalize pane ratios and collapse flags against `constraints`.
///
/// Guarantees:
/// - Every pane ratio is finite and `>= 0.0`.
/// - Collapsed panes receive `0.0`.
/// - At least one pane remains open (if all inputs are collapsed, index `0` is opened).
/// - Active panes sum to `1.0` (within `1e-5`), respecting `[min_ratio, max_ratio]` via
///   exact water-filling, with deterministic proportional scaling when over-constrained.
#[must_use]
#[allow(clippy::too_many_lines)] // water-filling normalization kept linear for clarity
pub fn normalize_multi_split(
    constraints: &[SplitPaneConstraints],
    ratios: &[f32],
    collapsed: &[bool],
) -> Vec<SplitPaneState> {
    let n = constraints.len();
    if n == 0 {
        return Vec::new();
    }

    let mut collapsed_flags: Vec<bool> = (0..n)
        .map(|i| collapsed.get(i).copied().unwrap_or(false))
        .collect();
    let mut active: Vec<usize> = (0..n).filter(|&i| !collapsed_flags[i]).collect();
    if active.is_empty() {
        let reopen = constraints.iter().position(|c| !c.collapsible).unwrap_or(0);
        collapsed_flags[reopen] = false;
        active.push(reopen);
    }

    let mut out = vec![0.0_f32; n];

    if active.len() == 1 {
        out[active[0]] = 1.0;
        return build_states(constraints, &out, &collapsed_flags);
    }

    let mut lo = vec![0.0_f32; n];
    let mut hi = vec![1.0_f32; n];
    for &i in &active {
        let min_r = sanitize_unit(constraints[i].min_ratio);
        let max_r = sanitize_unit(constraints[i].max_ratio).max(min_r);
        lo[i] = min_r;
        hi[i] = max_r;
    }

    // Over-constrained protection: sum(lo) > 1.0 or sum(hi) < 1.0.
    let sum_lo: f32 = active.iter().map(|&i| lo[i]).sum();
    if sum_lo > 1.0 + EPSILON {
        for &i in &active {
            out[i] = lo[i] / sum_lo;
        }
        absorb_residual(&mut out, &active, None, None);
        return build_states(constraints, &out, &collapsed_flags);
    }
    let sum_hi: f32 = active.iter().map(|&i| hi[i]).sum();
    if sum_hi < 1.0 - EPSILON {
        if sum_hi <= EPSILON {
            let equal = 1.0 / active.len() as f32;
            for &i in &active {
                out[i] = equal;
            }
        } else {
            for &i in &active {
                out[i] = hi[i] / sum_hi;
            }
        }
        absorb_residual(&mut out, &active, None, None);
        return build_states(constraints, &out, &collapsed_flags);
    }

    // Initial positive weights.
    let mut weights = vec![0.0_f32; n];
    let raw_sum: f32 = active
        .iter()
        .map(|&i| {
            let w = ratios
                .get(i)
                .copied()
                .filter(|v| v.is_finite() && *v > 0.0)
                .unwrap_or(0.0);
            weights[i] = w;
            w
        })
        .sum();
    if raw_sum <= EPSILON {
        let equal = 1.0 / active.len() as f32;
        for &i in &active {
            weights[i] = equal;
            out[i] = equal;
        }
    } else {
        for &i in &active {
            weights[i] /= raw_sum;
            out[i] = weights[i];
        }
    }

    // Exact iterative water-filling (terminates in at most active.len() passes).
    let mut pinned = vec![false; n];
    for _ in 0..=active.len() {
        let pinned_sum: f32 = active.iter().filter(|&&i| pinned[i]).map(|&i| out[i]).sum();
        let free: Vec<usize> = active.iter().copied().filter(|&i| !pinned[i]).collect();
        if free.is_empty() {
            break;
        }

        let clamped_sum: f32 = pinned_sum
            + free
                .iter()
                .map(|&i| out[i].clamp(lo[i], hi[i]))
                .sum::<f32>();

        let mut newly_pinned = false;
        if (clamped_sum - 1.0).abs() <= EPSILON {
            for &i in &free {
                out[i] = out[i].clamp(lo[i], hi[i]);
            }
            break;
        } else if clamped_sum > 1.0 {
            for &i in &free {
                if out[i] < lo[i] - EPSILON {
                    out[i] = lo[i];
                    pinned[i] = true;
                    newly_pinned = true;
                }
            }
        } else {
            for &i in &free {
                if out[i] > hi[i] + EPSILON {
                    out[i] = hi[i];
                    pinned[i] = true;
                    newly_pinned = true;
                }
            }
        }

        if !newly_pinned {
            for &i in &free {
                if out[i] < lo[i] {
                    out[i] = lo[i];
                    pinned[i] = true;
                    newly_pinned = true;
                } else if out[i] > hi[i] {
                    out[i] = hi[i];
                    pinned[i] = true;
                    newly_pinned = true;
                }
            }
            if !newly_pinned {
                break;
            }
        }

        let new_pinned_sum: f32 = active.iter().filter(|&&i| pinned[i]).map(|&i| out[i]).sum();
        let remaining = (1.0 - new_pinned_sum).max(0.0);
        let remaining_free: Vec<usize> = active.iter().copied().filter(|&i| !pinned[i]).collect();
        if remaining_free.is_empty() {
            break;
        }
        let free_weight_sum: f32 = remaining_free.iter().map(|&i| weights[i]).sum();
        if free_weight_sum <= EPSILON {
            let share = remaining / remaining_free.len() as f32;
            for &i in &remaining_free {
                out[i] = share;
            }
        } else {
            for &i in &remaining_free {
                out[i] = remaining * (weights[i] / free_weight_sum);
            }
        }
    }

    for &i in &active {
        out[i] = out[i].clamp(lo[i], hi[i]);
    }
    absorb_residual(&mut out, &active, Some(&lo), Some(&hi));
    build_states(constraints, &out, &collapsed_flags)
}

fn absorb_residual(out: &mut [f32], active: &[usize], lo: Option<&[f32]>, hi: Option<&[f32]>) {
    let Some(&last) = active.last() else {
        return;
    };
    let sum: f32 = active.iter().map(|&i| out[i]).sum();
    let err = 1.0 - sum;
    if err.abs() <= 1e-7 {
        return;
    }
    if let (Some(lo), Some(hi)) = (lo, hi) {
        let mut remaining = err;
        for &i in active.iter().rev() {
            let candidate = (out[i] + remaining).clamp(lo[i], hi[i]);
            remaining -= candidate - out[i];
            out[i] = candidate;
            if remaining.abs() <= 1e-7 {
                return;
            }
        }
    } else {
        let others: f32 = active.iter().filter(|&&i| i != last).map(|&i| out[i]).sum();
        out[last] = (1.0 - others).clamp(0.0, 1.0);
    }
}

fn build_states(
    constraints: &[SplitPaneConstraints],
    ratios: &[f32],
    collapsed: &[bool],
) -> Vec<SplitPaneState> {
    constraints
        .iter()
        .enumerate()
        .map(|(i, c)| SplitPaneState {
            id: c.id.clone(),
            ratio: if collapsed[i] { 0.0 } else { ratios[i] },
            collapsed: collapsed[i],
        })
        .collect()
}

fn effective_bounds(constraint: &SplitPaneConstraints, usable_span: Option<f32>) -> (f32, f32) {
    let mut lo = sanitize_unit(constraint.min_ratio);
    let mut hi = sanitize_unit(constraint.max_ratio).max(lo);
    if let Some(span) = usable_span
        && span > 0.0
    {
        if let Some(min_px) = constraint.min_px {
            lo = lo.max((min_px / span).clamp(0.0, 1.0));
        }
        if let Some(max_px) = constraint.max_px {
            hi = hi.min((max_px / span).clamp(0.0, 1.0));
        }
        hi = hi.max(lo);
    }
    (lo, hi)
}

fn collapse_threshold_for(constraint: &SplitPaneConstraints, eff_min: f32) -> f32 {
    constraint
        .collapse_threshold
        .unwrap_or(eff_min * 0.5)
        .clamp(0.0, 1.0)
}

/// Drag divider `divider_index` (`k` between pane `k` and pane `k + 1`).
///
/// Only the adjacent pair `(k, k + 1)` changes during normal dragging; all other panes
/// remain bit-for-bit identical. Enforces ratio bounds, pixel bounds against `usable_span`,
/// snap points within [`MULTI_SPLIT_SNAP_THRESHOLD`], and snap-to-collapse / drag-to-expand.
#[must_use]
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub fn drag_divider_pair(
    constraints: &[SplitPaneConstraints],
    current: &[SplitPaneState],
    restore_ratios: &mut [f32],
    divider_index: usize,
    pointer_pos: f32,
    container_span: f32,
    divider_size: f32,
    snap_points: &[f32],
) -> Vec<SplitPaneState> {
    let n = constraints.len();
    if n < 2
        || current.len() != n
        || divider_index + 1 >= n
        || !container_span.is_finite()
        || container_span <= 0.0
        || !pointer_pos.is_finite()
    {
        return current.to_vec();
    }

    let left = divider_index;
    let right = divider_index + 1;
    let div_size = sanitize_nonnegative(divider_size);
    let usable_span = (container_span - (n - 1) as f32 * div_size).max(1.0);
    let pointer_usable =
        (pointer_pos - (divider_index as f32 + 0.5) * div_size).clamp(0.0, usable_span);

    let (eff_min_l, eff_max_l) = effective_bounds(&constraints[left], Some(usable_span));
    let (eff_min_r, eff_max_r) = effective_bounds(&constraints[right], Some(usable_span));
    let thresh_l = collapse_threshold_for(&constraints[left], eff_min_l);
    let thresh_r = collapse_threshold_for(&constraints[right], eff_min_r);

    let pair_sum = current[left].ratio + current[right].ratio;
    let prefix: f32 = current[..left].iter().map(|p| p.ratio).sum();
    let raw_left = (pointer_usable / usable_span) - prefix;
    let raw_right = pair_sum - raw_left;
    let active_count = current.iter().filter(|p| !p.collapsed).count();

    let mut next = current.to_vec();

    // Dragging away from a collapsed neighbor re-expands it cleanly.
    if current[left].collapsed && !current[right].collapsed {
        if raw_left > thresh_l {
            let pair_lo = eff_min_l.max(pair_sum - eff_max_r);
            let pair_hi = eff_max_l.min(pair_sum - eff_min_r);
            if pair_lo <= pair_hi + EPSILON {
                let target_l = raw_left.clamp(pair_lo, pair_hi.max(pair_lo));
                next[left].collapsed = false;
                next[left].ratio = target_l;
                next[right].ratio = (pair_sum - target_l).max(0.0);
                if let Some(slot) = restore_ratios.get_mut(left) {
                    *slot = target_l;
                }
            }
        }
        return next;
    }

    if current[right].collapsed && !current[left].collapsed {
        if raw_right > thresh_r {
            let pair_lo = eff_min_l.max(pair_sum - eff_max_r);
            let pair_hi = eff_max_l.min(pair_sum - eff_min_r);
            if pair_lo <= pair_hi + EPSILON {
                let target_l = raw_left.clamp(pair_lo, pair_hi.max(pair_lo));
                let target_r = (pair_sum - target_l).max(0.0);
                next[right].collapsed = false;
                next[left].ratio = target_l;
                next[right].ratio = target_r;
                if let Some(slot) = restore_ratios.get_mut(right) {
                    *slot = target_r;
                }
            }
        }
        return next;
    }

    if current[left].collapsed && current[right].collapsed {
        return next;
    }

    // Snap-to-collapse left pane.
    if constraints[left].collapsible && active_count > 1 && raw_left <= thresh_l {
        if let Some(slot) = restore_ratios.get_mut(left) {
            *slot = if current[left].ratio > EPSILON {
                current[left].ratio
            } else {
                sanitize_unit(constraints[left].default_ratio)
            };
        }
        return collapse_into_neighbor(constraints, current, left, right, eff_max_r);
    }

    // Snap-to-collapse right pane.
    if constraints[right].collapsible && active_count > 1 && raw_right <= thresh_r {
        if let Some(slot) = restore_ratios.get_mut(right) {
            *slot = if current[right].ratio > EPSILON {
                current[right].ratio
            } else {
                sanitize_unit(constraints[right].default_ratio)
            };
        }
        return collapse_into_neighbor(constraints, current, right, left, eff_max_l);
    }

    let pair_lo = eff_min_l.max(pair_sum - eff_max_r);
    let pair_hi = eff_max_l.min(pair_sum - eff_min_r);
    if pair_lo > pair_hi + EPSILON {
        return next;
    }
    let clamped_hi = pair_hi.max(pair_lo);
    let mut target_l = raw_left.clamp(pair_lo, clamped_hi);

    for &snap in snap_points {
        if snap.is_finite()
            && snap >= pair_lo - EPSILON
            && snap <= clamped_hi + EPSILON
            && (target_l - snap).abs() <= MULTI_SPLIT_SNAP_THRESHOLD
        {
            target_l = snap.clamp(pair_lo, clamped_hi);
            break;
        }
    }

    next[left].ratio = target_l;
    next[right].ratio = (pair_sum - target_l).max(0.0);
    if let Some(slot) = restore_ratios.get_mut(left) {
        *slot = next[left].ratio;
    }
    if let Some(slot) = restore_ratios.get_mut(right) {
        *slot = next[right].ratio;
    }
    next
}

fn collapse_into_neighbor(
    constraints: &[SplitPaneConstraints],
    current: &[SplitPaneState],
    collapsing: usize,
    neighbor: usize,
    neighbor_max: f32,
) -> Vec<SplitPaneState> {
    let mut next = current.to_vec();
    let freed = next[collapsing].ratio;
    next[collapsing].collapsed = true;
    next[collapsing].ratio = 0.0;

    let combined = next[neighbor].ratio + freed;
    if combined <= neighbor_max + EPSILON {
        next[neighbor].ratio = combined;
        return next;
    }

    // Neighbor hit its max: cap neighbor and normalize remaining open panes.
    let overflow = (combined - neighbor_max).max(0.0);
    next[neighbor].ratio = neighbor_max;
    let other_open: Vec<usize> = (0..next.len())
        .filter(|&i| i != collapsing && i != neighbor && !next[i].collapsed)
        .collect();
    if !other_open.is_empty() {
        let share = overflow / other_open.len() as f32;
        for i in other_open {
            next[i].ratio += share;
        }
    }
    let ratios: Vec<f32> = next.iter().map(|p| p.ratio).collect();
    let collapsed: Vec<bool> = next.iter().map(|p| p.collapsed).collect();
    normalize_multi_split(constraints, &ratios, &collapsed)
}

fn apply_keyboard_pair_bounds(
    constraints: &[SplitPaneConstraints],
    current: &[SplitPaneState],
    restore_ratios: &mut [f32],
    left: usize,
    right: usize,
    choose_target: impl FnOnce(f32, f32, f32) -> f32,
) -> Vec<SplitPaneState> {
    let (lo_l, hi_l) = effective_bounds(&constraints[left], None);
    let (lo_r, hi_r) = effective_bounds(&constraints[right], None);
    let pair_sum = current[left].ratio + current[right].ratio;
    let pair_lo = lo_l.max(pair_sum - hi_r);
    let pair_hi = hi_l.min(pair_sum - lo_r);
    if pair_lo > pair_hi + EPSILON {
        return current.to_vec();
    }
    let clamped_hi = pair_hi.max(pair_lo);
    let target_l =
        choose_target(current[left].ratio, pair_lo, clamped_hi).clamp(pair_lo, clamped_hi);
    let mut next = current.to_vec();
    next[left].ratio = target_l;
    next[right].ratio = (pair_sum - target_l).max(0.0);
    if let Some(slot) = restore_ratios.get_mut(left) {
        *slot = next[left].ratio;
    }
    if let Some(slot) = restore_ratios.get_mut(right) {
        *slot = next[right].ratio;
    }
    next
}

/// Apply a discrete keyboard action on divider `divider_index`.
#[must_use]
pub fn step_divider_pair(
    constraints: &[SplitPaneConstraints],
    current: &[SplitPaneState],
    restore_ratios: &mut [f32],
    divider_index: usize,
    action: DividerKeyboardAction,
) -> Vec<SplitPaneState> {
    let n = constraints.len();
    if n < 2 || current.len() != n || divider_index + 1 >= n {
        return current.to_vec();
    }

    let left = divider_index;
    let right = divider_index + 1;

    match action {
        DividerKeyboardAction::ToggleCollapse => {
            if constraints[left].collapsible {
                toggle_pane_collapse(constraints, current, restore_ratios, left)
            } else if constraints[right].collapsible {
                toggle_pane_collapse(constraints, current, restore_ratios, right)
            } else {
                current.to_vec()
            }
        }
        DividerKeyboardAction::ResetPair => {
            reset_divider_pair(constraints, current, restore_ratios, divider_index)
        }
        DividerKeyboardAction::Step(delta) => {
            if !delta.is_finite() || delta == 0.0 {
                return current.to_vec();
            }
            if current[left].collapsed && delta > 0.0 {
                return set_pane_collapsed(constraints, current, restore_ratios, left, false);
            }
            if current[right].collapsed && delta < 0.0 {
                return set_pane_collapsed(constraints, current, restore_ratios, right, false);
            }
            if current[left].collapsed || current[right].collapsed {
                return current.to_vec();
            }
            apply_keyboard_pair_bounds(
                constraints,
                current,
                restore_ratios,
                left,
                right,
                |cur, _, _| cur + delta,
            )
        }
        DividerKeyboardAction::Home => {
            if current[right].collapsed {
                return set_pane_collapsed(constraints, current, restore_ratios, right, false);
            }
            if current[left].collapsed {
                return current.to_vec();
            }
            apply_keyboard_pair_bounds(
                constraints,
                current,
                restore_ratios,
                left,
                right,
                |_, lo, _| lo,
            )
        }
        DividerKeyboardAction::End => {
            if current[left].collapsed {
                return set_pane_collapsed(constraints, current, restore_ratios, left, false);
            }
            if current[right].collapsed {
                return current.to_vec();
            }
            apply_keyboard_pair_bounds(
                constraints,
                current,
                restore_ratios,
                left,
                right,
                |_, _, hi| hi,
            )
        }
    }
}

/// Toggle collapsed state for `pane_index`.
#[must_use]
pub fn toggle_pane_collapse(
    constraints: &[SplitPaneConstraints],
    current: &[SplitPaneState],
    restore_ratios: &mut [f32],
    pane_index: usize,
) -> Vec<SplitPaneState> {
    let Some(pane) = current.get(pane_index) else {
        return current.to_vec();
    };
    set_pane_collapsed(
        constraints,
        current,
        restore_ratios,
        pane_index,
        !pane.collapsed,
    )
}

/// Set collapsed state for `pane_index`.
///
/// Refuses to collapse non-collapsible panes or the last remaining open pane.
/// Expanding restores the saved `restore_ratios[pane_index]` (clamped to bounds),
/// taking space first from the immediate open neighbor and then proportionally
/// from remaining open panes' headroom above their `min_ratio`.
#[must_use]
pub fn set_pane_collapsed(
    constraints: &[SplitPaneConstraints],
    current: &[SplitPaneState],
    restore_ratios: &mut [f32],
    pane_index: usize,
    collapsed: bool,
) -> Vec<SplitPaneState> {
    let n = constraints.len();
    if pane_index >= n || current.len() != n {
        return current.to_vec();
    }
    if current[pane_index].collapsed == collapsed {
        return current.to_vec();
    }

    if collapsed {
        if !constraints[pane_index].collapsible {
            return current.to_vec();
        }
        let active_count = current.iter().filter(|p| !p.collapsed).count();
        if active_count <= 1 {
            // Last open pane protection.
            return current.to_vec();
        }
        if let Some(slot) = restore_ratios.get_mut(pane_index) {
            *slot = if current[pane_index].ratio > EPSILON {
                current[pane_index].ratio
            } else {
                sanitize_unit(constraints[pane_index].default_ratio)
            };
        }
        let Some(neighbor) = preferred_open_neighbor(current, pane_index) else {
            return current.to_vec();
        };
        let (_, hi_n) = effective_bounds(&constraints[neighbor], None);
        return collapse_into_neighbor(constraints, current, pane_index, neighbor, hi_n);
    }

    expand_collapsed_pane(constraints, current, restore_ratios, pane_index)
}

fn preferred_open_neighbor(current: &[SplitPaneState], pane_index: usize) -> Option<usize> {
    let n = current.len();
    if pane_index + 1 < n && !current[pane_index + 1].collapsed {
        Some(pane_index + 1)
    } else if pane_index > 0 && !current[pane_index - 1].collapsed {
        Some(pane_index - 1)
    } else {
        (0..n).find(|&i| i != pane_index && !current[i].collapsed)
    }
}

fn expand_collapsed_pane(
    constraints: &[SplitPaneConstraints],
    current: &[SplitPaneState],
    restore_ratios: &mut [f32],
    pane_index: usize,
) -> Vec<SplitPaneState> {
    let n = constraints.len();
    let (lo_i, hi_i) = effective_bounds(&constraints[pane_index], None);
    let desired_raw = restore_ratios
        .get(pane_index)
        .copied()
        .filter(|v| v.is_finite() && *v > EPSILON)
        .unwrap_or_else(|| {
            let def_sum: f32 = constraints
                .iter()
                .map(|c| sanitize_nonnegative(c.default_ratio))
                .sum();
            if def_sum > EPSILON {
                sanitize_nonnegative(constraints[pane_index].default_ratio) / def_sum
            } else {
                1.0 / n as f32
            }
        });
    let mut target = desired_raw.clamp(lo_i, hi_i);

    let mut next = current.to_vec();
    let other_open_min: f32 = (0..n)
        .filter(|&i| i != pane_index && !next[i].collapsed)
        .map(|i| effective_bounds(&constraints[i], None).0)
        .sum();
    let max_from_others = (1.0 - other_open_min).max(lo_i);
    target = target.min(max_from_others).clamp(lo_i, hi_i);

    let mut needed = target;
    let preferred_neighbor = preferred_open_neighbor(&next, pane_index);

    if let Some(nb) = preferred_neighbor {
        let (nb_min, _) = effective_bounds(&constraints[nb], None);
        let avail = (next[nb].ratio - nb_min).max(0.0);
        let take = needed.min(avail);
        next[nb].ratio -= take;
        needed -= take;
    }

    if needed > EPSILON {
        let donors: Vec<(usize, f32)> = (0..n)
            .filter(|&i| i != pane_index && Some(i) != preferred_neighbor && !next[i].collapsed)
            .map(|i| {
                let (min_r, _) = effective_bounds(&constraints[i], None);
                (i, (next[i].ratio - min_r).max(0.0))
            })
            .filter(|&(_, avail)| avail > EPSILON)
            .collect();
        let total_avail: f32 = donors.iter().map(|&(_, avail)| avail).sum();
        if total_avail > EPSILON {
            let scale = (needed / total_avail).min(1.0);
            for (idx, avail) in donors {
                let take = avail * scale;
                next[idx].ratio -= take;
            }
        }
    }

    next[pane_index].collapsed = false;
    next[pane_index].ratio = target;
    let ratios: Vec<f32> = next.iter().map(|p| p.ratio).collect();
    let collapsed_flags: Vec<bool> = next.iter().map(|p| p.collapsed).collect();
    let normalized = normalize_multi_split(constraints, &ratios, &collapsed_flags);
    if let Some(slot) = restore_ratios.get_mut(pane_index) {
        *slot = normalized[pane_index].ratio;
    }
    normalized
}

/// Reset the adjacent pair `(divider_index, divider_index + 1)` to their
/// preferred `default_ratio` proportion within their combined span (uncollapsing
/// either pane if collapsed). Used for double-click reset on a divider.
#[must_use]
pub fn reset_divider_pair(
    constraints: &[SplitPaneConstraints],
    current: &[SplitPaneState],
    restore_ratios: &mut [f32],
    divider_index: usize,
) -> Vec<SplitPaneState> {
    let n = constraints.len();
    if n < 2 || current.len() != n || divider_index + 1 >= n {
        return current.to_vec();
    }

    let left = divider_index;
    let right = divider_index + 1;

    // If both panes are collapsed, expand both first.
    if current[left].collapsed && current[right].collapsed {
        let after_l = set_pane_collapsed(constraints, current, restore_ratios, left, false);
        return set_pane_collapsed(constraints, &after_l, restore_ratios, right, false);
    }

    let pair_sum = current[left].ratio + current[right].ratio;
    let (lo_l, hi_l) = effective_bounds(&constraints[left], None);
    let (lo_r, hi_r) = effective_bounds(&constraints[right], None);
    let pair_lo = lo_l.max(pair_sum - hi_r);
    let pair_hi = hi_l.min(pair_sum - lo_r);

    // If the pair span cannot satisfy both minimums (e.g. one pane was collapsed
    // and its neighbor was later shrunk), fall back to expanding via set_pane_collapsed.
    if pair_lo > pair_hi + EPSILON {
        let mut expanded = current.to_vec();
        if expanded[left].collapsed {
            expanded = set_pane_collapsed(constraints, &expanded, restore_ratios, left, false);
        }
        if expanded[right].collapsed {
            expanded = set_pane_collapsed(constraints, &expanded, restore_ratios, right, false);
        }
        return expanded;
    }

    let def_l = sanitize_nonnegative(constraints[left].default_ratio);
    let def_r = sanitize_nonnegative(constraints[right].default_ratio);
    let def_sum = def_l + def_r;
    let pref_fraction = if def_sum > EPSILON {
        def_l / def_sum
    } else {
        0.5
    };
    let target_l = (pair_sum * pref_fraction).clamp(pair_lo, pair_hi.max(pair_lo));

    let mut next = current.to_vec();
    next[left].collapsed = false;
    next[right].collapsed = false;
    next[left].ratio = target_l;
    next[right].ratio = (pair_sum - target_l).max(0.0);
    if let Some(slot) = restore_ratios.get_mut(left) {
        *slot = next[left].ratio;
    }
    if let Some(slot) = restore_ratios.get_mut(right) {
        *slot = next[right].ratio;
    }
    next
}

/// Reset all panes to their preferred `default_ratio`s with all panes expanded.
#[must_use]
pub fn reset_all_panes(constraints: &[SplitPaneConstraints]) -> Vec<SplitPaneState> {
    let defaults: Vec<f32> = constraints.iter().map(|c| c.default_ratio).collect();
    let collapsed = vec![false; constraints.len()];
    normalize_multi_split(constraints, &defaults, &collapsed)
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct MultiDividerDrag {
    panel_id: ElementId,
    divider_index: usize,
}

struct MultiDividerDragGhost;

impl Render for MultiDividerDragGhost {
    fn render(&mut self, _window: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
        div()
    }
}

#[derive(Clone, Debug)]
struct ActiveDragSession {
    divider_index: usize,
    pre_drag: MultiSplitSnapshot,
    pre_drag_restore: Vec<f32>,
    latest: MultiSplitSnapshot,
    latest_restore: Vec<f32>,
}

thread_local! {
    static ACTIVE_DRAGS: RefCell<HashMap<(WindowId, ElementId), ActiveDragSession>> =
        RefCell::new(HashMap::new());
}

fn start_drag_session(
    window_id: WindowId,
    panel_id: ElementId,
    divider_index: usize,
    snapshot: MultiSplitSnapshot,
    restore_ratios: Vec<f32>,
) {
    ACTIVE_DRAGS.with(|map| {
        map.borrow_mut().insert(
            (window_id, panel_id),
            ActiveDragSession {
                divider_index,
                pre_drag: snapshot.clone(),
                pre_drag_restore: restore_ratios.clone(),
                latest: snapshot,
                latest_restore: restore_ratios,
            },
        );
    });
}

fn take_drag_session(window_id: WindowId, panel_id: &ElementId) -> Option<ActiveDragSession> {
    ACTIVE_DRAGS.with(|map| map.borrow_mut().remove(&(window_id, panel_id.clone())))
}

/// Multi-pane split container supporting 3+ independently resizable panes.
pub struct MultiSplitPanel {
    id: ElementId,
    theme: Option<Theme>,
    density: Option<Density>,
    motion_preference: Option<MotionPreference>,
    orientation: Orientation,
    panes: Vec<SplitPane>,
    controlled_ratios: Option<Vec<f32>>,
    controlled_collapsed: Option<Vec<bool>>,
    controlled_snapshot: Option<MultiSplitSnapshot>,
    handle: Option<MultiSplitPanelHandle>,
    snap_points: Vec<f32>,
    divider_size: Option<f32>,
    keyboard_step: f32,
    keyboard_coarse_step: f32,
    divider_focus_handles: Vec<FocusHandle>,
    disabled: bool,
    persist: Option<LayoutMultiSplitPersistence>,
    persist_wins_over_controlled: bool,
    on_resize: Option<MultiSplitResizeHandler>,
    styles: StyleProps,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for MultiSplitPanel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MultiSplitPanel")
            .field("orientation", &self.orientation)
            .field("pane_count", &self.panes.len())
            .field("uncontrolled", &self.handle.is_some())
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl MultiSplitPanel {
    /// New controlled multi-split panel (horizontal by default).
    /// Active global/scoped [`MultiSplitPanelConfig`] defaults are applied.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> MultiSplitPanel {
        let panel = MultiSplitPanel {
            id: id.into(),
            theme: None,
            density: None,
            motion_preference: None,
            orientation: Orientation::Horizontal,
            panes: Vec::new(),
            controlled_ratios: None,
            controlled_collapsed: None,
            controlled_snapshot: None,
            handle: None,
            snap_points: Vec::new(),
            divider_size: None,
            keyboard_step: DEFAULT_KEYBOARD_STEP,
            keyboard_coarse_step: DEFAULT_KEYBOARD_COARSE_STEP,
            divider_focus_handles: Vec::new(),
            disabled: false,
            persist: None,
            persist_wins_over_controlled: false,
            on_resize: None,
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Group,
            ),
        };
        panel.config((*crate::config::current().multi_split_panel).clone())
    }

    /// New uncontrolled multi-split panel backed by a shared [`MultiSplitPanelHandle`].
    #[must_use]
    pub fn uncontrolled(
        id: impl Into<ElementId>,
        handle: MultiSplitPanelHandle,
    ) -> MultiSplitPanel {
        MultiSplitPanel {
            handle: Some(handle),
            ..MultiSplitPanel::new(id)
        }
    }

    /// Apply a reusable [`MultiSplitPanelConfig`]: only set fields apply.
    #[must_use]
    #[allow(clippy::needless_pass_by_value)] // builder consumes config by value by design
    pub fn config(mut self, config: MultiSplitPanelConfig) -> MultiSplitPanel {
        if let Some(v) = config.orientation {
            self.orientation = v;
        }
        if let Some(v) = config.divider_size {
            self.divider_size = Some(v.max(1.0));
        }
        if let Some(v) = config.keyboard_step {
            self.keyboard_step = sanitize_unit(v).max(0.001);
        }
        if let Some(v) = config.keyboard_coarse_step {
            self.keyboard_coarse_step = sanitize_unit(v).max(0.001);
        }
        if let Some(v) = config.density {
            self.density = Some(v);
        }
        if let Some(v) = config.motion_preference {
            self.motion_preference = Some(v);
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(custom) = config.custom_variant {
            self.styles.style = custom.merge(self.styles.style);
        }
        self
    }

    /// Explicit theme override.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> MultiSplitPanel {
        self.theme = Some(theme);
        self
    }

    /// Density override (scales token-derived divider thickness and grip dimensions).
    #[must_use]
    pub const fn density(mut self, density: Density) -> MultiSplitPanel {
        self.density = Some(density);
        self
    }

    /// Motion preference override (defaults to active global motion config).
    #[must_use]
    pub const fn motion_preference(mut self, preference: MotionPreference) -> MultiSplitPanel {
        self.motion_preference = Some(preference);
        self
    }

    /// Effective [`MotionPreference`] for this panel.
    #[must_use]
    pub fn resolved_motion_preference(&self) -> MotionPreference {
        self.motion_preference
            .unwrap_or_else(|| crate::config::current().motion.preference)
            .effective()
    }

    /// Reusable style overrides.
    #[must_use]
    pub fn style(mut self, style: Style) -> MultiSplitPanel {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Custom visual variant style (merged under `.style(..)`).
    #[must_use]
    pub fn custom_variant(mut self, style: Style) -> MultiSplitPanel {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Accessibility semantics for the root split container.
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> MultiSplitPanel {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name for the split container.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> MultiSplitPanel {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description for the split container.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> MultiSplitPanel {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Split axis orientation: horizontal (side-by-side, default) or vertical (top-to-bottom).
    #[must_use]
    pub const fn orientation(mut self, orientation: Orientation) -> MultiSplitPanel {
        self.orientation = orientation;
        self
    }

    /// Append one [`SplitPane`].
    #[must_use]
    pub fn pane(mut self, pane: SplitPane) -> MultiSplitPanel {
        self.panes.push(pane);
        self
    }

    /// Append multiple [`SplitPane`]s.
    #[must_use]
    pub fn panes(mut self, panes: impl IntoIterator<Item = SplitPane>) -> MultiSplitPanel {
        self.panes.extend(panes);
        self
    }

    /// Controlled pane ratios (normalized across panes at render).
    #[must_use]
    pub fn ratios(mut self, ratios: &[f32]) -> MultiSplitPanel {
        self.controlled_ratios = Some(ratios.to_vec());
        self.persist_wins_over_controlled = false;
        self
    }

    /// Controlled pane collapsed flags.
    #[must_use]
    pub fn collapsed(mut self, collapsed: &[bool]) -> MultiSplitPanel {
        self.controlled_collapsed = Some(collapsed.to_vec());
        self.persist_wins_over_controlled = false;
        self
    }

    /// Controlled full snapshot (ratios + collapsed flags).
    #[must_use]
    pub fn snapshot(mut self, snapshot: MultiSplitSnapshot) -> MultiSplitPanel {
        self.controlled_snapshot = Some(snapshot);
        self.persist_wins_over_controlled = false;
        self
    }

    /// Add one ratio snap point (applies during drags within [`MULTI_SPLIT_SNAP_THRESHOLD`]).
    #[must_use]
    pub fn snap_point(mut self, ratio: f32) -> MultiSplitPanel {
        self.snap_points.push(sanitize_unit(ratio));
        self
    }

    /// Add multiple ratio snap points.
    #[must_use]
    pub fn snap_points(mut self, points: impl IntoIterator<Item = f32>) -> MultiSplitPanel {
        self.snap_points
            .extend(points.into_iter().map(sanitize_unit));
        self
    }

    /// Explicit divider thickness in logical px (overrides token/density default).
    #[must_use]
    pub fn divider_size(mut self, size: f32) -> MultiSplitPanel {
        self.divider_size = Some(size.max(1.0));
        self
    }

    /// Fine keyboard resize step per arrow press (default [`DEFAULT_KEYBOARD_STEP`]).
    #[must_use]
    pub fn keyboard_step(mut self, step: f32) -> MultiSplitPanel {
        self.keyboard_step = sanitize_unit(step).max(0.001);
        self
    }

    /// Coarse keyboard resize step per `Shift+Arrow` press
    /// (default [`DEFAULT_KEYBOARD_COARSE_STEP`]).
    #[must_use]
    pub fn keyboard_coarse_step(mut self, step: f32) -> MultiSplitPanel {
        self.keyboard_coarse_step = sanitize_unit(step).max(0.001);
        self
    }

    /// Per-divider [`FocusHandle`]s (`0..N - 1`) enabling keyboard resizing
    /// (arrow keys, `Shift+Arrow`, `Home`, `End`, `Enter`/`Space`, `0` reset).
    #[must_use]
    pub fn divider_focus_handles(mut self, handles: Vec<FocusHandle>) -> MultiSplitPanel {
        self.divider_focus_handles = handles;
        self
    }

    /// Disable all dividers (non-draggable and non-keyboard-interactive).
    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> MultiSplitPanel {
        self.disabled = disabled;
        self
    }

    /// Persist pane ratios and collapse flags in `store` under `key`.
    ///
    /// For per-frame rebuilds, retain a [`LayoutMultiSplitPersistence`] and
    /// pass it to [`Self::persist_bound`] instead.
    #[must_use]
    pub fn persist(self, store: Rc<dyn PersistStore>, key: impl Into<String>) -> MultiSplitPanel {
        self.persist_bound(LayoutMultiSplitPersistence::new(store, key))
    }

    /// Persist pane state through a caller-retained [`LayoutMultiSplitPersistence`].
    #[must_use]
    pub fn persist_bound(mut self, persist: LayoutMultiSplitPersistence) -> MultiSplitPanel {
        self.persist = Some(persist);
        self.persist_wins_over_controlled = true;
        self
    }

    /// Last persistence save error from the bound persistence helper, if any.
    #[must_use]
    pub fn persist_last_error(&self) -> Option<String> {
        self.persist
            .as_ref()
            .and_then(LayoutMultiSplitPersistence::last_error)
    }

    /// Resize callback invoked on drag moves, keyboard steps, collapse toggles,
    /// double-click resets, and `Escape` drag cancellation.
    #[must_use]
    pub fn on_resize(
        mut self,
        handler: impl Fn(MultiSplitSnapshot, &mut Window, &mut App) + 'static,
    ) -> MultiSplitPanel {
        self.on_resize = Some(Rc::new(handler));
        self
    }

    fn resolve_theme(&self) -> Theme {
        let base = resolve_theme(self.theme.clone());
        match self.density {
            Some(density) => base.scoped_density(density),
            None => base,
        }
    }

    /// Resolved divider thickness in logical px for the current theme/density.
    #[must_use]
    pub fn resolved_divider_size(&self) -> f32 {
        let theme = self.resolve_theme();
        self.divider_size
            .unwrap_or_else(|| f32::from(MultiSplitMetrics::from_theme(&theme).divider_size))
            .max(1.0)
    }
}

impl IntoElement for MultiSplitPanel {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // pane layout + divider interaction + accessibility wiring
    fn into_element(self) -> AnyElement {
        let theme = self.resolve_theme();
        let metrics = MultiSplitMetrics::from_theme(&theme);
        let divider_size = self
            .divider_size
            .unwrap_or_else(|| f32::from(metrics.divider_size))
            .max(1.0);
        let vertical = self.orientation == Orientation::Vertical;
        let disabled = self.disabled;
        let motion_cfg = crate::config::current().motion;
        let motion_pref = self.motion_preference.unwrap_or(motion_cfg.preference);
        let divider_motion = allows_divider_motion(motion_cfg.enabled, motion_pref.effective());

        let constraints: Vec<SplitPaneConstraints> = self
            .panes
            .iter()
            .map(|pane| pane.constraints.clone())
            .collect();
        let initial_collapsed: Vec<bool> = self
            .panes
            .iter()
            .map(|pane| pane.initial_collapsed)
            .collect();

        // Resolve authoritative pane states & restore ratios.
        let (mut pane_states, mut restore_ratios) = if let Some(handle) = &self.handle {
            handle.sync_and_read(&constraints, &initial_collapsed)
        } else if let Some(snapshot) = &self.controlled_snapshot {
            let ratios: Vec<f32> = constraints
                .iter()
                .enumerate()
                .map(|(i, c)| {
                    snapshot
                        .pane(&c.id)
                        .or_else(|| snapshot.panes.get(i))
                        .map_or(c.default_ratio, |p| p.ratio)
                })
                .collect();
            let collapsed: Vec<bool> = constraints
                .iter()
                .enumerate()
                .map(|(i, c)| {
                    snapshot
                        .pane(&c.id)
                        .or_else(|| snapshot.panes.get(i))
                        .map_or(initial_collapsed[i], |p| p.collapsed)
                })
                .collect();
            let states = normalize_multi_split(&constraints, &ratios, &collapsed);
            let mut restore = Vec::new();
            ensure_restore_len(&mut restore, &states, &constraints);
            (states, restore)
        } else {
            let ratios: Vec<f32> = match &self.controlled_ratios {
                Some(r) if r.len() == constraints.len() => r.clone(),
                _ => constraints.iter().map(|c| c.default_ratio).collect(),
            };
            let collapsed: Vec<bool> = match &self.controlled_collapsed {
                Some(c) if c.len() == constraints.len() => c.clone(),
                _ => initial_collapsed.clone(),
            };
            let states = normalize_multi_split(&constraints, &ratios, &collapsed);
            let mut restore = Vec::new();
            ensure_restore_len(&mut restore, &states, &constraints);
            (states, restore)
        };

        // Apply persistence on first load (or when persistence wins over controlled defaults).
        if let Some(persist) = &self.persist
            && !constraints.is_empty()
        {
            let should_apply_persisted = persist.current().is_none()
                || (self.handle.is_none()
                    && (self.persist_wins_over_controlled
                        || (self.controlled_ratios.is_none()
                            && self.controlled_snapshot.is_none())));
            if should_apply_persisted {
                let loaded = persist.load_or(&pane_states);
                let ratios: Vec<f32> = loaded.iter().map(|p| p.ratio).collect();
                let collapsed: Vec<bool> = loaded.iter().map(|p| p.collapsed).collect();
                pane_states = normalize_multi_split(&constraints, &ratios, &collapsed);
                ensure_restore_len(&mut restore_ratios, &pane_states, &constraints);
                if let Some(handle) = &self.handle {
                    handle.write_runtime(pane_states.clone(), restore_ratios.clone());
                }
            }
        }

        let snapshot = MultiSplitSnapshot {
            panes: pane_states.clone(),
        };
        let n = self.panes.len();
        let panel_id = self.id.clone();
        let capture_owner = format!("multi-split-panel:{:?}", self.id);

        let constraints_rc: Rc<Vec<SplitPaneConstraints>> = Rc::new(constraints);
        let snap_points_rc: Rc<Vec<f32>> = Rc::new(self.snap_points);
        let on_resize = self.on_resize;
        let handle = self.handle;
        let persist = self.persist;
        let fine_step = self.keyboard_step;
        let coarse_step = self.keyboard_coarse_step;
        let colors = &theme.colors;
        let divider_rest_bg = if disabled {
            colors.get(SemanticColor::Disabled)
        } else {
            colors.get(SemanticColor::Border)
        };
        let divider_hover_bg = if divider_motion {
            colors.get(SemanticColor::Primary)
        } else {
            colors.hover_over(colors.get(SemanticColor::Border))
        };
        let grip_color = if disabled {
            colors.get(SemanticColor::DisabledForeground)
        } else {
            colors.get(SemanticColor::MutedForeground)
        };
        let focus_ring = colors.focus_ring;

        let mut root = div().id(self.id.clone()).flex().size_full();
        root = if vertical {
            root.flex_col()
        } else {
            root.flex_row()
        };

        for (index, pane) in self.panes.into_iter().enumerate() {
            let state = &pane_states[index];
            let mut pane_div = div()
                .id((self.id.clone(), format!("pane-{index}")))
                .flex()
                .min_w(px(0.0))
                .min_h(px(0.0))
                .overflow_hidden();

            if state.collapsed {
                pane_div.style().flex_basis = Some(DefiniteLength::Fraction(0.0).into());
                pane_div = pane_div.flex_none();
                if vertical {
                    pane_div = pane_div.h(px(0.0));
                } else {
                    pane_div = pane_div.w(px(0.0));
                }
            } else {
                pane_div.style().flex_basis = Some(DefiniteLength::Fraction(state.ratio).into());
                pane_div = pane_div.child(pane.content);
            }
            root = root.child(pane_div);

            if index + 1 < n {
                let divider_index = index;
                let left_state = &pane_states[divider_index];
                let right_state = &pane_states[divider_index + 1];
                let divider_focus = self.divider_focus_handles.get(divider_index).cloned();

                let mut grip = div()
                    .bg(grip_color)
                    .rounded(metrics.grip_radius)
                    .flex_none();
                grip = if vertical {
                    grip.w(metrics.grip_length).h(metrics.grip_thickness)
                } else {
                    grip.h(metrics.grip_length).w(metrics.grip_thickness)
                };

                let mut divider = div()
                    .id((self.id.clone(), format!("divider-{divider_index}")))
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .bg(divider_rest_bg)
                    .cursor(if disabled {
                        CursorStyle::OperationNotAllowed
                    } else if vertical {
                        CursorStyle::ResizeUpDown
                    } else {
                        CursorStyle::ResizeLeftRight
                    })
                    .child(grip);

                divider = if vertical {
                    divider.w_full().h(px(divider_size))
                } else {
                    divider.h_full().w(px(divider_size))
                };

                if !disabled {
                    divider = divider.hover(move |style| style.bg(divider_hover_bg));

                    // Pointer down: double-click resets adjacent pair; single click begins drag.
                    let down_owner = capture_owner.clone();
                    let down_panel_id = panel_id.clone();
                    let down_constraints = constraints_rc.clone();
                    let down_handle = handle.clone();
                    let down_persist = persist.clone();
                    let down_on_resize = on_resize.clone();
                    let down_snapshot = snapshot.clone();
                    let down_restore = restore_ratios.clone();
                    let down_focus = divider_focus.clone();

                    divider = divider
                        .on_mouse_down(
                            MouseButton::Left,
                            move |event: &MouseDownEvent, window, cx| {
                                if let Some(focus) = &down_focus {
                                    window.focus(focus, cx);
                                }
                                let (cur_panes, mut cur_restore) = if let Some(h) = &down_handle {
                                    let st = h.0.borrow();
                                    (st.panes.clone(), st.restore_ratios.clone())
                                } else {
                                    (down_snapshot.panes.clone(), down_restore.clone())
                                };
                                ensure_restore_len(&mut cur_restore, &cur_panes, &down_constraints);

                                if event.click_count >= 2 {
                                    let next_panes = if event.modifiers.shift {
                                        reset_all_panes(&down_constraints)
                                    } else {
                                        reset_divider_pair(
                                            &down_constraints,
                                            &cur_panes,
                                            &mut cur_restore,
                                            divider_index,
                                        )
                                    };
                                    ensure_restore_len(
                                        &mut cur_restore,
                                        &next_panes,
                                        &down_constraints,
                                    );
                                    if let Some(h) = &down_handle {
                                        h.write_runtime(next_panes.clone(), cur_restore);
                                    }
                                    if let Some(p) = &down_persist {
                                        let _ = p.save(&next_panes);
                                    }
                                    if let Some(cb) = &down_on_resize {
                                        cb(MultiSplitSnapshot { panes: next_panes }, window, cx);
                                    }
                                    window.refresh();
                                    cx.stop_propagation();
                                    return;
                                }

                                let window_id = window.window_handle().window_id();
                                let pre_snapshot = MultiSplitSnapshot { panes: cur_panes };
                                start_drag_session(
                                    window_id,
                                    down_panel_id.clone(),
                                    divider_index,
                                    pre_snapshot,
                                    cur_restore,
                                );

                                let lost_panel_id = down_panel_id.clone();
                                let lost_handle = down_handle.clone();
                                let lost_persist = down_persist.clone();
                                let lost_on_resize = down_on_resize.clone();
                                crate::pointer_capture::acquire(
                                    window,
                                    down_owner.clone(),
                                    move |window, cx| {
                                        let wid = window.window_handle().window_id();
                                        if let Some(session) =
                                            take_drag_session(wid, &lost_panel_id)
                                        {
                                            if let Some(h) = &lost_handle {
                                                h.write_runtime(
                                                    session.pre_drag.panes.clone(),
                                                    session.pre_drag_restore,
                                                );
                                            }
                                            if let Some(p) = &lost_persist {
                                                p.track(&session.pre_drag.panes);
                                            }
                                            if let Some(cb) = &lost_on_resize {
                                                cb(session.pre_drag, window, cx);
                                            }
                                            window.refresh();
                                        }
                                    },
                                );
                            },
                        )
                        .on_drag(
                            MultiDividerDrag {
                                panel_id: panel_id.clone(),
                                divider_index,
                            },
                            |_value, _offset, _window, cx| cx.new(|_cx| MultiDividerDragGhost),
                        )
                        .on_mouse_up(MouseButton::Left, {
                            let up_owner = capture_owner.clone();
                            let up_panel_id = panel_id.clone();
                            let up_persist = persist.clone();
                            move |_event: &MouseUpEvent, window, _cx| {
                                finish_drag(window, &up_owner, &up_panel_id, up_persist.as_ref());
                            }
                        })
                        .on_mouse_up_out(MouseButton::Left, {
                            let up_owner = capture_owner.clone();
                            let up_panel_id = panel_id.clone();
                            let up_persist = persist.clone();
                            move |_event: &MouseUpEvent, window, _cx| {
                                finish_drag(window, &up_owner, &up_panel_id, up_persist.as_ref());
                            }
                        });
                }

                // Per-divider keyboard focus & resizing.
                if !disabled && let Some(focus) = &divider_focus {
                    let focus_border = metrics.focus_border_width;
                    divider = divider
                        .track_focus(focus)
                        .tab_stop(true)
                        .focus(move |style| style.border(focus_border).border_color(focus_ring));

                    let key_constraints = constraints_rc.clone();
                    let key_handle = handle.clone();
                    let key_persist = persist.clone();
                    let key_on_resize = on_resize.clone();
                    let key_snapshot = snapshot.clone();
                    let key_restore = restore_ratios.clone();
                    let key_owner = capture_owner.clone();
                    divider = divider.on_key_down(move |event: &KeyDownEvent, window, cx| {
                        if event.keystroke.key == "escape"
                            && crate::pointer_capture::is_owner(window, &key_owner)
                        {
                            crate::pointer_capture::cancel(window, cx, &key_owner);
                            cx.stop_propagation();
                            return;
                        }
                        let step = if event.keystroke.modifiers.shift {
                            coarse_step
                        } else {
                            fine_step
                        };
                        let action = match event.keystroke.key.as_str() {
                            "left" if !vertical => Some(DividerKeyboardAction::Step(-step)),
                            "right" if !vertical => Some(DividerKeyboardAction::Step(step)),
                            "up" if vertical => Some(DividerKeyboardAction::Step(-step)),
                            "down" if vertical => Some(DividerKeyboardAction::Step(step)),
                            "home" => Some(DividerKeyboardAction::Home),
                            "end" => Some(DividerKeyboardAction::End),
                            "enter" | "space" => Some(DividerKeyboardAction::ToggleCollapse),
                            "0" => Some(DividerKeyboardAction::ResetPair),
                            _ => None,
                        };
                        let Some(action) = action else {
                            return;
                        };
                        let (cur_panes, mut cur_restore) = if let Some(h) = &key_handle {
                            let st = h.0.borrow();
                            (st.panes.clone(), st.restore_ratios.clone())
                        } else {
                            (key_snapshot.panes.clone(), key_restore.clone())
                        };
                        ensure_restore_len(&mut cur_restore, &cur_panes, &key_constraints);

                        let next_panes = step_divider_pair(
                            &key_constraints,
                            &cur_panes,
                            &mut cur_restore,
                            divider_index,
                            action,
                        );
                        if let Some(h) = &key_handle {
                            h.write_runtime(next_panes.clone(), cur_restore);
                        }
                        if let Some(p) = &key_persist {
                            let _ = p.save(&next_panes);
                        }
                        if let Some(cb) = &key_on_resize {
                            cb(MultiSplitSnapshot { panes: next_panes }, window, cx);
                        }
                        window.refresh();
                        cx.stop_propagation();
                    });
                }

                // Separator accessibility metadata.
                let pct = (left_state.ratio * 100.0).round();
                let mut sep_info = crate::accessibility::AccessibilityInfo::for_role(
                    crate::accessibility::SemanticRole::Separator,
                );
                sep_info.name =
                    Some(format!("Resize {} and {}", left_state.id, right_state.id).into());
                sep_info.value_min = Some(0.0);
                sep_info.value_max = Some(100.0);
                sep_info.value_now = Some(f64::from(left_state.ratio * 100.0));
                sep_info.value_text = Some(format!("{pct:.0}%").into());
                sep_info.disabled = disabled;

                let accessible_divider = crate::accessibility::wrap_accessible(
                    divider.into_any_element(),
                    sep_info,
                    divider_focus,
                );
                root = root.child(accessible_divider);
            }
        }

        if !disabled && n >= 2 {
            let drag_panel_id = panel_id.clone();
            let drag_constraints = constraints_rc;
            let drag_snaps = snap_points_rc;
            let drag_handle = handle;
            let drag_persist = persist.clone();
            let drag_on_resize = on_resize;

            let up_owner = capture_owner.clone();
            let up_panel_id = panel_id.clone();
            let up_persist = persist;
            let esc_owner = capture_owner;

            root = root
                .on_drag_move::<MultiDividerDrag>(
                    move |event: &DragMoveEvent<MultiDividerDrag>, window, cx| {
                        let drag = event.drag(cx);
                        if drag.panel_id != drag_panel_id {
                            return;
                        }
                        let bounds = event.bounds;
                        let (span, position) = if vertical {
                            (
                                f32::from(bounds.size.height),
                                f32::from(event.event.position.y - bounds.top()),
                            )
                        } else {
                            (
                                f32::from(bounds.size.width),
                                f32::from(event.event.position.x - bounds.left()),
                            )
                        };
                        if span <= 0.0 {
                            return;
                        }
                        let window_id = window.window_handle().window_id();
                        let updated = ACTIVE_DRAGS.with(|map| {
                            let mut map = map.borrow_mut();
                            let session = map.get_mut(&(window_id, drag_panel_id.clone()))?;
                            let next_panes = drag_divider_pair(
                                &drag_constraints,
                                &session.latest.panes,
                                &mut session.latest_restore,
                                session.divider_index,
                                position,
                                span,
                                divider_size,
                                &drag_snaps,
                            );
                            session.latest = MultiSplitSnapshot { panes: next_panes };
                            Some((session.latest.clone(), session.latest_restore.clone()))
                        });
                        let Some((next_snapshot, next_restore)) = updated else {
                            return;
                        };
                        if let Some(h) = &drag_handle {
                            h.write_runtime(next_snapshot.panes.clone(), next_restore);
                        }
                        if let Some(p) = &drag_persist {
                            p.track(&next_snapshot.panes);
                        }
                        if let Some(cb) = &drag_on_resize {
                            cb(next_snapshot, window, cx);
                        }
                        window.refresh();
                    },
                )
                .on_mouse_up(
                    MouseButton::Left,
                    move |_event: &MouseUpEvent, window, _cx| {
                        finish_drag(window, &up_owner, &up_panel_id, up_persist.as_ref());
                    },
                )
                .capture_key_down(move |event: &KeyDownEvent, window, cx| {
                    if event.keystroke.key == "escape"
                        && crate::pointer_capture::is_owner(window, &esc_owner)
                    {
                        crate::pointer_capture::cancel(window, cx, &esc_owner);
                        cx.stop_propagation();
                    }
                });
        }

        let mut a11y_info = self.accessibility;
        a11y_info.disabled = disabled;
        let styled = self.styles.apply_all(root, &theme, disabled);
        crate::accessibility::wrap_accessible(styled.into_any_element(), a11y_info, None)
    }
}

fn finish_drag(
    window: &mut Window,
    owner: &str,
    panel_id: &ElementId,
    persist: Option<&LayoutMultiSplitPersistence>,
) {
    crate::pointer_capture::release(window, owner);
    let window_id = window.window_handle().window_id();
    if let Some(session) = take_drag_session(window_id, panel_id)
        && let Some(persist) = persist
    {
        let _ = persist.save(&session.latest.panes);
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used, clippy::float_cmp)]
mod tests {
    use super::*;
    use crate::accessibility::{SemanticRole, accessibility_tree};
    use crate::app::persistence::{MemoryStore, PersistStore, PersistenceError};
    use crate::components::application::layout_persistence::{
        load_layout_multi_split, save_layout_multi_split,
    };
    use crate::config::ComponentConfigMerge;
    use gpui::{Context, Modifiers, MouseButton, Point, TestAppContext, VisualTestContext, point};
    use std::cell::Cell;

    fn three_panes() -> Vec<SplitPaneConstraints> {
        vec![
            SplitPaneConstraints::new("nav", 0.2)
                .min_ratio(0.1)
                .max_ratio(0.4)
                .collapsible(true),
            SplitPaneConstraints::new("editor", 0.5)
                .min_ratio(0.2)
                .max_ratio(0.8),
            SplitPaneConstraints::new("preview", 0.3)
                .min_ratio(0.1)
                .max_ratio(0.5)
                .collapsible(true),
        ]
    }

    fn sum_ratios(states: &[SplitPaneState]) -> f32 {
        states.iter().map(|p| p.ratio).sum()
    }

    #[test]
    fn t2_1_normalization_invariants_across_pane_counts_and_bad_inputs() {
        // 0 panes.
        assert_eq!(normalize_multi_split(&[], &[], &[]), Vec::new());

        // 1 pane always receives 1.0.
        let one = vec![SplitPaneConstraints::new("solo", 0.3).max_ratio(0.5)];
        let res = normalize_multi_split(&one, &[0.3], &[false]);
        assert_eq!(res.len(), 1);
        assert!((res[0].ratio - 1.0).abs() < 1e-5);

        // 3 panes with arbitrary weights.
        let c3 = vec![
            SplitPaneConstraints::new("a", 1.0).min_ratio(0.0),
            SplitPaneConstraints::new("b", 2.0).min_ratio(0.0),
            SplitPaneConstraints::new("c", 1.0).min_ratio(0.0),
        ];
        let res = normalize_multi_split(&c3, &[10.0, 20.0, 10.0], &[false; 3]);
        assert!((res[0].ratio - 0.25).abs() < 1e-5);
        assert!((res[1].ratio - 0.50).abs() < 1e-5);
        assert!((res[2].ratio - 0.25).abs() < 1e-5);
        assert!((sum_ratios(&res) - 1.0).abs() < 1e-5);

        // 4 panes with NaN, Inf, negative -> treated as 0; all zeros distribute equally.
        let c4: Vec<SplitPaneConstraints> = (0..4)
            .map(|i| SplitPaneConstraints::new(format!("p{i}"), 0.25).min_ratio(0.0))
            .collect();
        let all_bad = normalize_multi_split(
            &c4,
            &[f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -5.0],
            &[false; 4],
        );
        for pane in &all_bad {
            assert!(pane.ratio.is_finite());
            assert!((pane.ratio - 0.25).abs() < 1e-5);
        }
        assert!((sum_ratios(&all_bad) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn t2_2_water_filling_clamps_without_false_pinning() {
        let constraints = vec![
            SplitPaneConstraints::new("a", 0.25)
                .min_ratio(0.25)
                .max_ratio(0.50),
            SplitPaneConstraints::new("b", 0.50)
                .min_ratio(0.10)
                .max_ratio(0.60),
            SplitPaneConstraints::new("c", 0.25)
                .min_ratio(0.10)
                .max_ratio(0.50),
        ];
        // Pane 0 below min (0.02 -> 0.25); Pane 1 at 0.65 shrinks naturally below 0.60.
        let res = normalize_multi_split(&constraints, &[0.02, 0.65, 0.33], &[false; 3]);
        assert!((res[0].ratio - 0.25).abs() < 1e-5);
        assert!(res[1].ratio >= 0.10 && res[1].ratio <= 0.60);
        assert!(res[2].ratio >= 0.10 && res[2].ratio <= 0.50);
        // Pane 1 should not have been falsely pinned to 0.60 (exact proportional share ~0.4974).
        assert!(res[1].ratio < 0.52);
        assert!((sum_ratios(&res) - 1.0).abs() < 1e-5);

        // Upper bound overflow: pane 0 tries to take 0.95, capped at 0.50.
        let res_hi = normalize_multi_split(&constraints, &[0.95, 0.03, 0.02], &[false; 3]);
        assert!((res_hi[0].ratio - 0.50).abs() < 1e-5);
        assert!(res_hi[1].ratio >= 0.10 && res_hi[1].ratio <= 0.60);
        assert!(res_hi[2].ratio >= 0.10 && res_hi[2].ratio <= 0.50);
        assert!((sum_ratios(&res_hi) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn t2_3_over_constrained_min_and_max_scale_deterministically() {
        // sum(min) = 1.5 > 1.0.
        let over_min = vec![
            SplitPaneConstraints::new("a", 0.3).min_ratio(0.6),
            SplitPaneConstraints::new("b", 0.3).min_ratio(0.6),
            SplitPaneConstraints::new("c", 0.3).min_ratio(0.3),
        ];
        let res_min = normalize_multi_split(&over_min, &[0.3, 0.3, 0.4], &[false; 3]);
        assert!((res_min[0].ratio - 0.4).abs() < 1e-5);
        assert!((res_min[1].ratio - 0.4).abs() < 1e-5);
        assert!((res_min[2].ratio - 0.2).abs() < 1e-5);
        assert!((sum_ratios(&res_min) - 1.0).abs() < 1e-5);

        // sum(max) = 0.6 < 1.0.
        let over_max = vec![
            SplitPaneConstraints::new("a", 0.3)
                .min_ratio(0.0)
                .max_ratio(0.3),
            SplitPaneConstraints::new("b", 0.3)
                .min_ratio(0.0)
                .max_ratio(0.2),
            SplitPaneConstraints::new("c", 0.3)
                .min_ratio(0.0)
                .max_ratio(0.1),
        ];
        let res_max = normalize_multi_split(&over_max, &[0.3, 0.3, 0.4], &[false; 3]);
        assert!((res_max[0].ratio - 0.5).abs() < 1e-5);
        assert!((res_max[1].ratio - (1.0 / 3.0)).abs() < 1e-5);
        assert!((res_max[2].ratio - (1.0 / 6.0)).abs() < 1e-5);
        assert!((sum_ratios(&res_max) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn t2_4_drag_divider_only_mutates_adjacent_pair() {
        let constraints = three_panes();
        let initial = normalize_multi_split(&constraints, &[0.2, 0.5, 0.3], &[false; 3]);
        let mut restore = vec![0.2, 0.5, 0.3];

        // Container = 1012px with two 6px dividers -> usable_span = 1000px.
        // Drag divider 0 to x = 303 (300px usable + 3px half-divider) -> nav = 0.30, editor = 0.40, preview = 0.30.
        let after_d0 = drag_divider_pair(
            &constraints,
            &initial,
            &mut restore,
            0,
            303.0,
            1012.0,
            6.0,
            &[],
        );
        assert!((after_d0[0].ratio - 0.30).abs() < 1e-5);
        assert!((after_d0[1].ratio - 0.40).abs() < 1e-5);
        assert_eq!(after_d0[2].ratio.to_bits(), initial[2].ratio.to_bits());

        // Drag divider 1 to x = 609 (600px usable + 1.5*6px dividers) -> nav stays bit-identical,
        // editor = 0.30, preview = 0.40.
        let after_d1 = drag_divider_pair(
            &constraints,
            &after_d0,
            &mut restore,
            1,
            609.0,
            1012.0,
            6.0,
            &[],
        );
        assert_eq!(after_d1[0].ratio.to_bits(), after_d0[0].ratio.to_bits());
        assert!((after_d1[1].ratio - 0.30).abs() < 1e-5);
        assert!((after_d1[2].ratio - 0.40).abs() < 1e-5);
        assert!((sum_ratios(&after_d1) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn t2_5_pixel_bounds_use_usable_span_minus_dividers() {
        let constraints = vec![
            SplitPaneConstraints::new("a", 0.3)
                .min_ratio(0.05)
                .max_ratio(0.9)
                .min_px(200.0)
                .max_px(350.0),
            SplitPaneConstraints::new("b", 0.4)
                .min_ratio(0.05)
                .max_ratio(0.9),
            SplitPaneConstraints::new("c", 0.3)
                .min_ratio(0.05)
                .max_ratio(0.9),
        ];
        let initial = normalize_multi_split(&constraints, &[0.3, 0.4, 0.3], &[false; 3]);
        let mut restore = vec![0.3, 0.4, 0.3];

        // Container = 1012px, 2 dividers * 6px => usable_span = 1000px.
        // min_px = 200 -> 0.20, max_px = 350 -> 0.35.
        let shrunk = drag_divider_pair(
            &constraints,
            &initial,
            &mut restore,
            0,
            103.0,
            1012.0,
            6.0,
            &[],
        );
        assert!((shrunk[0].ratio - 0.20).abs() < 1e-5);
        assert!((shrunk[1].ratio - 0.50).abs() < 1e-5);

        let grown = drag_divider_pair(
            &constraints,
            &initial,
            &mut restore,
            0,
            503.0,
            1012.0,
            6.0,
            &[],
        );
        assert!((grown[0].ratio - 0.35).abs() < 1e-5);
        assert!((grown[1].ratio - 0.35).abs() < 1e-5);
    }

    #[test]
    fn t2_6_snap_points_lock_within_threshold() {
        let constraints = three_panes();
        let initial = normalize_multi_split(&constraints, &[0.2, 0.5, 0.3], &[false; 3]);
        let mut restore = vec![0.2, 0.5, 0.3];

        // Target 0.265 is within 0.02 of snap point 0.25 -> snaps to 0.25.
        let snapped = drag_divider_pair(
            &constraints,
            &initial,
            &mut restore,
            0,
            268.0,
            1012.0,
            6.0,
            &[0.25],
        );
        assert!((snapped[0].ratio - 0.25).abs() < 1e-5);
        assert!((snapped[1].ratio - 0.45).abs() < 1e-5);

        // Target 0.29 is 0.04 away from 0.25 -> does not snap.
        let unsnapped = drag_divider_pair(
            &constraints,
            &initial,
            &mut restore,
            0,
            293.0,
            1012.0,
            6.0,
            &[0.25],
        );
        assert!((unsnapped[0].ratio - 0.29).abs() < 1e-4);
    }

    #[test]
    fn t2_7_collapse_via_drag_and_toggle_and_restore_ratio() {
        let constraints = three_panes();
        let initial = normalize_multi_split(&constraints, &[0.25, 0.50, 0.25], &[false; 3]);
        let mut restore = vec![0.25, 0.50, 0.25];

        // Drag nav below default threshold (0.1 * 0.5 = 0.05) -> collapses nav.
        let collapsed = drag_divider_pair(
            &constraints,
            &initial,
            &mut restore,
            0,
            33.0,
            1012.0,
            6.0,
            &[],
        );
        assert!(collapsed[0].collapsed);
        assert_eq!(collapsed[0].ratio, 0.0);
        assert!((collapsed[1].ratio - 0.75).abs() < 1e-5);
        assert!((restore[0] - 0.25).abs() < 1e-5);

        // Toggle expand restores previous 0.25 share.
        let restored = toggle_pane_collapse(&constraints, &collapsed, &mut restore, 0);
        assert!(!restored[0].collapsed);
        assert!((restored[0].ratio - 0.25).abs() < 1e-5);
        assert!((restored[1].ratio - 0.50).abs() < 1e-5);
        assert!((restored[2].ratio - 0.25).abs() < 1e-5);

        // If neighbor shrunk before expand, donor deduction pulls remainder from pane 2.
        let collapsed_again = toggle_pane_collapse(&constraints, &restored, &mut restore, 0);
        let shrunk_mid = vec![
            collapsed_again[0].clone(),
            SplitPaneState::new("editor", 0.25, false),
            SplitPaneState::new("preview", 0.75, false),
        ];
        // Allow preview up to 0.8 for this sub-check.
        let mut wide_preview = constraints.clone();
        wide_preview[2].max_ratio = 0.8;
        let expanded_multi = toggle_pane_collapse(&wide_preview, &shrunk_mid, &mut restore, 0);
        assert!(!expanded_multi[0].collapsed);
        assert!((expanded_multi[0].ratio - 0.25).abs() < 1e-5);
        assert!((expanded_multi[1].ratio - 0.20).abs() < 1e-5);
        assert!((expanded_multi[2].ratio - 0.55).abs() < 1e-5);
        assert!((sum_ratios(&expanded_multi) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn t2_8_last_open_pane_cannot_be_collapsed() {
        let all_collapsible = vec![
            SplitPaneConstraints::new("a", 0.34).collapsible(true),
            SplitPaneConstraints::new("b", 0.33).collapsible(true),
            SplitPaneConstraints::new("c", 0.33).collapsible(true),
        ];
        let mut states = normalize_multi_split(&all_collapsible, &[0.34, 0.33, 0.33], &[false; 3]);
        let mut restore = vec![0.34, 0.33, 0.33];

        states = toggle_pane_collapse(&all_collapsible, &states, &mut restore, 0);
        assert!(states[0].collapsed);
        states = toggle_pane_collapse(&all_collapsible, &states, &mut restore, 1);
        assert!(states[1].collapsed);
        assert!(!states[2].collapsed);
        assert!((states[2].ratio - 1.0).abs() < 1e-5);

        // Attempt to collapse the final open pane must be refused.
        let attempted = toggle_pane_collapse(&all_collapsible, &states, &mut restore, 2);
        assert!(!attempted[2].collapsed);
        assert!((attempted[2].ratio - 1.0).abs() < 1e-5);

        // All-collapsed corrupted input forces one pane open during normalization.
        let recovered = normalize_multi_split(&all_collapsible, &[0.3, 0.3, 0.4], &[true; 3]);
        assert_eq!(recovered.iter().filter(|p| !p.collapsed).count(), 1);
        assert!((sum_ratios(&recovered) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn double_click_pair_reset_and_full_reset_restore_defaults() {
        let constraints = three_panes();
        let dragged = normalize_multi_split(&constraints, &[0.35, 0.35, 0.30], &[false; 3]);
        let mut restore = vec![0.35, 0.35, 0.30];

        let pair_reset = reset_divider_pair(&constraints, &dragged, &mut restore, 0);
        assert!((pair_reset[0].ratio - 0.20).abs() < 1e-5);
        assert!((pair_reset[1].ratio - 0.50).abs() < 1e-5);
        assert_eq!(pair_reset[2].ratio.to_bits(), dragged[2].ratio.to_bits());

        // Resetting a divider adjacent to a collapsed pane uncollapses it.
        let collapsed = toggle_pane_collapse(&constraints, &pair_reset, &mut restore, 0);
        assert!(collapsed[0].collapsed);
        let uncollapsed = reset_divider_pair(&constraints, &collapsed, &mut restore, 0);
        assert!(!uncollapsed[0].collapsed);
        assert!((uncollapsed[0].ratio - 0.20).abs() < 1e-5);
        assert!((uncollapsed[1].ratio - 0.50).abs() < 1e-5);

        // Full reset restores every pane to defaults.
        let full = reset_all_panes(&constraints);
        assert!((full[0].ratio - 0.20).abs() < 1e-5);
        assert!((full[1].ratio - 0.50).abs() < 1e-5);
        assert!((full[2].ratio - 0.30).abs() < 1e-5);
    }

    #[test]
    fn density_tokens_and_motion_preference_contract() {
        let compact = MultiSplitMetrics::from_theme(&Theme::dark().with_density(Density::Compact));
        let comfortable =
            MultiSplitMetrics::from_theme(&Theme::dark().with_density(Density::Comfortable));
        let spacious =
            MultiSplitMetrics::from_theme(&Theme::dark().with_density(Density::Spacious));

        assert!(f32::from(compact.divider_size) < f32::from(comfortable.divider_size));
        assert!(f32::from(comfortable.divider_size) < f32::from(spacious.divider_size));
        assert!((f32::from(comfortable.divider_size) - 6.0).abs() < 1e-4);

        let panel_compact = MultiSplitPanel::new("d-compact").density(Density::Compact);
        let panel_override = MultiSplitPanel::new("d-override")
            .density(Density::Compact)
            .divider_size(10.0);
        assert!(panel_compact.resolved_divider_size() < 6.0);
        assert_eq!(panel_override.resolved_divider_size(), 10.0);

        assert!(allows_divider_motion(true, MotionPreference::Full));
        assert!(!allows_divider_motion(false, MotionPreference::Full));
        assert!(!allows_divider_motion(true, MotionPreference::Reduced));
        assert!(!allows_divider_motion(true, MotionPreference::Disabled));
    }

    #[test]
    fn config_merge_and_toml_parsing() {
        let base = MultiSplitPanelConfig::new()
            .orientation(Orientation::Horizontal)
            .divider_size(8.0)
            .keyboard_step(0.02);
        let over = MultiSplitPanelConfig::new()
            .orientation(Orientation::Vertical)
            .keyboard_coarse_step(0.1)
            .density(Density::Compact)
            .motion_preference(MotionPreference::Reduced);
        let merged = base.merged(over);
        assert_eq!(merged.orientation, Some(Orientation::Vertical));
        assert_eq!(merged.divider_size, Some(8.0));
        assert_eq!(merged.keyboard_step, Some(0.02));
        assert_eq!(merged.keyboard_coarse_step, Some(0.1));
        assert_eq!(merged.density, Some(Density::Compact));
        assert_eq!(merged.motion_preference, Some(MotionPreference::Reduced));

        #[cfg(feature = "toml-config")]
        {
            let parsed = crate::config::from_toml_str(
                r#"
                [components.multi_split_panel]
                orientation = "vertical"
                divider_size = 7.0
                keyboard_step = 0.02
                keyboard_coarse_step = 0.08
                accessible_label = "Workspace split"
                "#,
            )
            .expect("valid multi_split_panel TOML");
            assert_eq!(
                parsed.multi_split_panel.orientation,
                Some(Orientation::Vertical)
            );
            assert_eq!(parsed.multi_split_panel.divider_size, Some(7.0));
            assert_eq!(parsed.multi_split_panel.keyboard_step, Some(0.02));
            assert_eq!(parsed.multi_split_panel.keyboard_coarse_step, Some(0.08));
            assert_eq!(
                parsed.multi_split_panel.accessibility.label,
                Some("Workspace split")
            );
        }
    }

    #[test]
    fn t2_11_layout_persistence_round_trip_and_sanitization() {
        let store = MemoryStore::new();
        let fallback = vec![
            SplitPaneState::new("nav", 0.2, false),
            SplitPaneState::new("editor", 0.55, false),
            SplitPaneState::new("preview", 0.25, false),
        ];

        // Normal 3-pane round-trip including a collapsed pane.
        let saved = vec![
            SplitPaneState::new("nav", 0.0, true),
            SplitPaneState::new("editor", 0.7, false),
            SplitPaneState::new("preview", 0.3, false),
        ];
        save_layout_multi_split(&store, "ws.split", &saved).expect("save");
        let loaded = load_layout_multi_split(&store, "ws.split", &fallback);
        assert_eq!(loaded, saved);

        // Unencodable pane ids (;, =, |, newline) are skipped on save.
        let bad_ids = vec![
            SplitPaneState::new("nav", 0.3, false),
            SplitPaneState::new("bad;id", 0.2, false),
            SplitPaneState::new("bad=id", 0.2, false),
            SplitPaneState::new("bad|id", 0.2, false),
            SplitPaneState::new("preview", 0.4, true),
        ];
        save_layout_multi_split(&store, "ws.bad_ids", &bad_ids).expect("save bad ids");
        let loaded_bad = load_layout_multi_split(&store, "ws.bad_ids", &fallback);
        assert_eq!(loaded_bad[0], SplitPaneState::new("nav", 0.3, false));
        // Missing "editor" retains fallback.
        assert_eq!(loaded_bad[1], fallback[1]);
        assert_eq!(loaded_bad[2], SplitPaneState::new("preview", 0.4, true));

        // Corrupt entries, out-of-range ratios, unknown ids, and duplicates (first wins).
        store
            .save(
                "ws.corrupt",
                "nav=0.18|false;nav=0.99|true;editor=notanumber|false;ghost=0.5|false;preview=1.5|false",
            )
            .expect("seed raw");
        let recovered = load_layout_multi_split(&store, "ws.corrupt", &fallback);
        assert_eq!(recovered.len(), 3);
        // First valid "nav" wins.
        assert_eq!(recovered[0], SplitPaneState::new("nav", 0.18, false));
        // Malformed "editor" keeps fallback.
        assert_eq!(recovered[1], fallback[1]);
        // Out-of-range "preview" (1.5) rejected -> keeps fallback.
        assert_eq!(recovered[2], fallback[2]);
    }

    struct CountingStore {
        inner: MemoryStore,
        writes: Cell<usize>,
        fail_writes: Cell<bool>,
    }

    impl CountingStore {
        fn new() -> Rc<CountingStore> {
            Rc::new(CountingStore {
                inner: MemoryStore::new(),
                writes: Cell::new(0),
                fail_writes: Cell::new(false),
            })
        }
    }

    impl PersistStore for CountingStore {
        fn load(&self, key: &str) -> Option<String> {
            self.inner.load(key)
        }

        fn save(&self, key: &str, value: &str) -> Result<(), PersistenceError> {
            self.writes.set(self.writes.get() + 1);
            if self.fail_writes.get() {
                return Err(PersistenceError::Io(std::io::Error::other("disk full")));
            }
            self.inner.save(key, value)
        }

        fn remove(&self, key: &str) -> Result<bool, PersistenceError> {
            self.inner.remove(key)
        }

        fn keys(&self) -> Vec<String> {
            self.inner.keys()
        }
    }

    #[test]
    fn t2_12_persistence_binding_track_no_io_dedupe_and_error_retention() {
        let store = CountingStore::new();
        let binding = LayoutMultiSplitPersistence::new(store.clone(), "layout.main");
        let entries = vec![
            SplitPaneState::new("nav", 0.25, false),
            SplitPaneState::new("editor", 0.50, false),
            SplitPaneState::new("preview", 0.25, false),
        ];

        // track() updates in-memory cache with ZERO store writes.
        binding.track(&entries);
        assert_eq!(store.writes.get(), 0);
        assert_eq!(binding.current(), Some(entries.clone()));

        // Identical save() calls deduplicate to 1 store write.
        binding.save(&entries).expect("first save");
        binding.save(&entries).expect("deduped save");
        assert_eq!(store.writes.get(), 1);
        assert_eq!(binding.last_error(), None);

        // Failing write retains error without panicking.
        store.fail_writes.set(true);
        let updated = vec![
            SplitPaneState::new("nav", 0.30, false),
            SplitPaneState::new("editor", 0.45, false),
            SplitPaneState::new("preview", 0.25, false),
        ];
        assert!(binding.save(&updated).is_err());
        assert!(binding.last_error().is_some());
    }

    struct MultiSplitTestRoot {
        orientation: Orientation,
        handle: MultiSplitPanelHandle,
        focus_handles: Vec<FocusHandle>,
        persist: LayoutMultiSplitPersistence,
        resizes: Rc<RefCell<Vec<MultiSplitSnapshot>>>,
    }

    impl Render for MultiSplitTestRoot {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let resizes = self.resizes.clone();
            div().w(px(612.0)).h(px(412.0)).child(
                MultiSplitPanel::uncontrolled("test-multi-split", self.handle.clone())
                    .orientation(self.orientation)
                    .divider_size(6.0)
                    .divider_focus_handles(self.focus_handles.clone())
                    .persist_bound(self.persist.clone())
                    .pane(
                        SplitPane::new("nav", div().size_full().child("Nav"))
                            .default_ratio(0.20)
                            .min_ratio(0.10)
                            .max_ratio(0.40)
                            .collapsible(true),
                    )
                    .pane(
                        SplitPane::new("editor", div().size_full().child("Editor"))
                            .default_ratio(0.50)
                            .min_ratio(0.20)
                            .max_ratio(0.80),
                    )
                    .pane(
                        SplitPane::new("preview", div().size_full().child("Preview"))
                            .default_ratio(0.30)
                            .min_ratio(0.10)
                            .max_ratio(0.50)
                            .collapsible(true),
                    )
                    .on_resize(move |snapshot, _w, _cx| {
                        resizes.borrow_mut().push(snapshot);
                    }),
            )
        }
    }

    struct MountedSplit {
        handle: MultiSplitPanelHandle,
        focus_handles: Vec<FocusHandle>,
        store: Rc<CountingStore>,
        resizes: Rc<RefCell<Vec<MultiSplitSnapshot>>>,
        divider_centers: Vec<Point<Pixels>>,
    }

    fn mount_split(
        cx: &mut TestAppContext,
        orientation: Orientation,
    ) -> (MountedSplit, &mut VisualTestContext) {
        let store = CountingStore::new();
        let persist = LayoutMultiSplitPersistence::new(store.clone(), "test.multi");
        let handle = MultiSplitPanelHandle::new(&[0.20, 0.50, 0.30]);
        let resizes: Rc<RefCell<Vec<MultiSplitSnapshot>>> = Rc::new(RefCell::new(Vec::new()));

        let h_clone = handle.clone();
        let p_clone = persist.clone();
        let r_clone = resizes.clone();
        let (root, vcx) = cx.add_window_view(move |_window, cx| MultiSplitTestRoot {
            orientation,
            handle: h_clone.clone(),
            focus_handles: vec![cx.focus_handle(), cx.focus_handle()],
            persist: p_clone.clone(),
            resizes: r_clone.clone(),
        });
        vcx.refresh().expect("initial paint");

        let focus_handles = root.read_with(vcx, |r, _| r.focus_handles.clone());
        let window_id = vcx.update(|window, _| window.window_handle().window_id());
        let mut seps: Vec<_> = accessibility_tree(window_id)
            .into_iter()
            .filter(|n| n.info.role == SemanticRole::Separator)
            .collect();
        seps.sort_by(|a, b| {
            let key = |n: &crate::accessibility::AccessibilityNode| match orientation {
                Orientation::Horizontal => f32::from(n.bounds.origin.x),
                Orientation::Vertical => f32::from(n.bounds.origin.y),
            };
            key(a)
                .partial_cmp(&key(b))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        assert_eq!(seps.len(), 2, "3 panes must expose 2 separator nodes");
        let divider_centers = seps.iter().map(|n| n.bounds.center()).collect();

        (
            MountedSplit {
                handle,
                focus_handles,
                store,
                resizes,
                divider_centers,
            },
            vcx,
        )
    }

    #[gpui::test]
    fn t2_9_keyboard_resizing_horizontal_and_vertical_and_collapse(cx: &mut TestAppContext) {
        // Horizontal: focus divider 0 -> right (+0.01), shift+right (+0.05), home, end, enter collapse/expand, 0 reset.
        let (rig, vcx) = mount_split(cx, Orientation::Horizontal);
        vcx.update(|window, app| window.focus(&rig.focus_handles[0], app));
        vcx.refresh().expect("focus divider 0");

        vcx.simulate_keystrokes("right");
        vcx.run_until_parked();
        assert!((rig.handle.ratio(0).unwrap() - 0.21).abs() < 1e-4);
        assert!((rig.handle.ratio(1).unwrap() - 0.49).abs() < 1e-4);
        assert!((rig.handle.ratio(2).unwrap() - 0.30).abs() < 1e-4);
        assert_eq!(rig.store.writes.get(), 1);

        vcx.simulate_keystrokes("shift-right");
        vcx.run_until_parked();
        assert!((rig.handle.ratio(0).unwrap() - 0.26).abs() < 1e-4);
        assert!((rig.handle.ratio(1).unwrap() - 0.44).abs() < 1e-4);
        assert!((rig.handle.ratio(2).unwrap() - 0.30).abs() < 1e-4);

        vcx.simulate_keystrokes("home");
        vcx.run_until_parked();
        assert!((rig.handle.ratio(0).unwrap() - 0.10).abs() < 1e-4);
        assert!((rig.handle.ratio(1).unwrap() - 0.60).abs() < 1e-4);

        vcx.simulate_keystrokes("end");
        vcx.run_until_parked();
        assert!((rig.handle.ratio(0).unwrap() - 0.40).abs() < 1e-4);
        assert!((rig.handle.ratio(1).unwrap() - 0.30).abs() < 1e-4);

        // Enter collapses nav (pane 0), Enter again restores it.
        vcx.simulate_keystrokes("enter");
        vcx.run_until_parked();
        assert!(rig.handle.is_collapsed(0));
        assert_eq!(rig.handle.ratio(0).unwrap(), 0.0);

        vcx.simulate_keystrokes("enter");
        vcx.run_until_parked();
        assert!(!rig.handle.is_collapsed(0));
        assert!((rig.handle.ratio(0).unwrap() - 0.40).abs() < 1e-4);

        // '0' resets pair (0, 1) to preferred 0.20 / 0.50.
        vcx.simulate_keystrokes("0");
        vcx.run_until_parked();
        assert!((rig.handle.ratio(0).unwrap() - 0.20).abs() < 1e-4);
        assert!((rig.handle.ratio(1).unwrap() - 0.50).abs() < 1e-4);

        // Focus divider 1: only panes 1 and 2 change.
        vcx.update(|window, app| window.focus(&rig.focus_handles[1], app));
        vcx.refresh().expect("focus divider 1");
        vcx.simulate_keystrokes("left");
        vcx.run_until_parked();
        assert!((rig.handle.ratio(0).unwrap() - 0.20).abs() < 1e-4);
        assert!((rig.handle.ratio(1).unwrap() - 0.49).abs() < 1e-4);
        assert!((rig.handle.ratio(2).unwrap() - 0.31).abs() < 1e-4);

        // Vertical orientation responds to up/down.
        let (vrig, vcx_v) = mount_split(cx, Orientation::Vertical);
        vcx_v.update(|window, app| window.focus(&vrig.focus_handles[0], app));
        vcx_v.refresh().expect("focus vertical divider 0");
        vcx_v.simulate_keystrokes("down");
        vcx_v.run_until_parked();
        assert!((vrig.handle.ratio(0).unwrap() - 0.21).abs() < 1e-4);
        assert!((vrig.handle.ratio(1).unwrap() - 0.49).abs() < 1e-4);
        vcx_v.simulate_keystrokes("shift-up");
        vcx_v.run_until_parked();
        assert!((vrig.handle.ratio(0).unwrap() - 0.16).abs() < 1e-4);
        assert!((vrig.handle.ratio(1).unwrap() - 0.54).abs() < 1e-4);
    }

    #[gpui::test]
    fn t2_10_escape_cancels_drag_and_restores_without_persisting(cx: &mut TestAppContext) {
        let (rig, vcx) = mount_split(cx, Orientation::Horizontal);
        let d0 = rig.divider_centers[0];
        let before = rig.handle.ratios();
        assert_eq!(rig.store.writes.get(), 0);

        // Begin drag on divider 0: first move crosses GPUI drag threshold (starts active drag),
        // second move delivers DragMoveEvent to the panel root.
        vcx.simulate_mouse_down(d0, MouseButton::Left, Modifiers::default());
        vcx.simulate_mouse_move(
            point(d0.x + px(12.0), d0.y),
            Some(MouseButton::Left),
            Modifiers::default(),
        );
        vcx.simulate_mouse_move(
            point(d0.x + px(60.0), d0.y),
            Some(MouseButton::Left),
            Modifiers::default(),
        );
        vcx.run_until_parked();
        let mid_drag = rig.handle.ratios();
        assert!(mid_drag[0] > before[0] + 0.05, "drag should grow pane 0");
        assert_eq!(rig.store.writes.get(), 0, "no store write mid-drag");

        // Escape cancels via pointer capture and restores exact pre-drag ratios without saving.
        vcx.simulate_keystrokes("escape");
        vcx.run_until_parked();
        let after_cancel = rig.handle.ratios();
        assert!((after_cancel[0] - before[0]).abs() < 1e-5);
        assert!((after_cancel[1] - before[1]).abs() < 1e-5);
        assert!((after_cancel[2] - before[2]).abs() < 1e-5);
        assert_eq!(rig.store.writes.get(), 0, "cancel must not write to store");
        assert!(!rig.resizes.borrow().is_empty());
    }

    #[gpui::test]
    fn pointer_drag_commits_single_store_write_on_mouse_up(cx: &mut TestAppContext) {
        let (rig, vcx) = mount_split(cx, Orientation::Horizontal);
        let d0 = rig.divider_centers[0];
        let before = rig.handle.ratios();

        vcx.simulate_mouse_down(d0, MouseButton::Left, Modifiers::default());
        vcx.simulate_mouse_move(
            point(d0.x + px(12.0), d0.y),
            Some(MouseButton::Left),
            Modifiers::default(),
        );
        vcx.simulate_mouse_move(
            point(d0.x + px(60.0), d0.y),
            Some(MouseButton::Left),
            Modifiers::default(),
        );
        vcx.run_until_parked();
        assert!(rig.handle.ratios()[0] > before[0] + 0.05);
        assert_eq!(rig.store.writes.get(), 0, "no IO during drag moves");

        vcx.simulate_mouse_up(
            point(d0.x + px(60.0), d0.y),
            MouseButton::Left,
            Modifiers::default(),
        );
        vcx.run_until_parked();
        assert_eq!(
            rig.store.writes.get(),
            1,
            "single deduped write at drag end"
        );
    }

    #[gpui::test]
    fn double_click_on_divider_resets_adjacent_pair_and_persists(cx: &mut TestAppContext) {
        let (rig, vcx) = mount_split(cx, Orientation::Horizontal);
        // Move divider 0 away from defaults first.
        rig.handle.set_ratios(&[0.35, 0.35, 0.30]);
        vcx.refresh().expect("refresh after set_ratios");

        let window_id = vcx.update(|window, _| window.window_handle().window_id());
        let mut seps: Vec<_> = accessibility_tree(window_id)
            .into_iter()
            .filter(|n| n.info.role == SemanticRole::Separator)
            .collect();
        seps.sort_by(|a, b| {
            f32::from(a.bounds.origin.x)
                .partial_cmp(&f32::from(b.bounds.origin.x))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let d0 = seps[0].bounds.center();

        // Double-click divider 0 (GPUI test helper's simulate_click always sets click_count=1).
        vcx.simulate_event(MouseDownEvent {
            position: d0,
            button: MouseButton::Left,
            modifiers: Modifiers::default(),
            click_count: 2,
            first_mouse: false,
        });
        vcx.run_until_parked();

        assert!((rig.handle.ratio(0).unwrap() - 0.20).abs() < 1e-4);
        assert!((rig.handle.ratio(1).unwrap() - 0.50).abs() < 1e-4);
        assert!((rig.handle.ratio(2).unwrap() - 0.30).abs() < 1e-4);
        assert_eq!(rig.store.writes.get(), 1);
    }
}
