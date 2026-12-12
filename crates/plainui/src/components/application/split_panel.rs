//! SplitPanel: a typed, styled wrapper over the layout engine's
//! [`Split`](crate::layout_engine::layout::Split) two-pane
//! primitive.
//!
//! Decision (non-duplicative): `Split` already implements the
//! ratio-based two-pane layout (flex-basis fractions + gap) in
//! `layout_engine`; re-implementing it here would fork layout
//! behaviour. `SplitPanel` therefore owns only component concerns
//! — identity, theme, `StyleProps`, accessibility — and delegates
//! pane sizing to `Split`. For a *draggable* divider use
//! [`ResizablePanel`](super::resizable_panel::ResizablePanel),
//! which builds its own panes instead.
//!
//! Persistence: `SplitPanel` itself has no drag or change
//! event, so it cannot observe ratio changes internally — and
//! never fakes one. The save side therefore works at render
//! across rebuilds: when [`SplitPanel::on_ratio_change`] is
//! registered and a retained binding's cached ratio differs
//! from the ratio being rendered, the panel saves through the
//! binding (deduped there — the same "save once at commit"
//! semantics as a drag end) and invokes the handler once for
//! that change. For an external change to be detected, apply
//! `.ratio(..)` after `.persist_ratio_bound(..)` on rebuilds
//! (persist applied after `.ratio(..)` keeps the existing
//! load semantics: the cached value wins and no change
//! fires). Without a registered handler there is no save
//! trigger; persist app-driven changes with
//! `save_layout_ratio` or the retained binding's `save`.

use super::layout_persistence::LayoutRatioPersistence;
use crate::app::persistence::PersistStore;
use crate::components::display::separator::Orientation;
use crate::layout_engine::layout::Split;
use crate::style::{Style, StyleProps};
use crate::theme::{Theme, resolve_theme};
use gpui::{AnyElement, ElementId, InteractiveElement, IntoElement, ParentElement, Styled, div};
use std::rc::Rc;

/// Ratio-change handler receiving the new first-pane ratio
/// (0.0–1.0). Unlike the event handlers elsewhere this is a
/// plain `Fn(f32)`: change detection happens in the build pass
/// (`IntoElement::into_element`), which has no
/// `Window`/`App` context to pass.
pub type SplitRatioChangeHandler = Rc<dyn Fn(f32) + 'static>;

/// Reusable split panel configuration (static data only).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SplitPanelConfig {
    /// Pane orientation.
    pub orientation: Option<Orientation>,
    /// First pane share of the main axis (0.0–1.0).
    pub ratio: Option<f32>,
    /// Gap between panes (logical px).
    pub gap: Option<f32>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<Style>,
}

impl SplitPanelConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> SplitPanelConfig {
        SplitPanelConfig {
            orientation: None,
            ratio: None,
            gap: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
        }
    }

    /// Set orientation.
    #[must_use]
    pub const fn orientation(mut self, value: Orientation) -> SplitPanelConfig {
        self.orientation = Some(value);
        self
    }

    /// Set first-pane ratio.
    #[must_use]
    pub const fn ratio(mut self, value: f32) -> SplitPanelConfig {
        self.ratio = Some(value);
        self
    }

    /// Set pane gap (logical px).
    #[must_use]
    pub const fn gap(mut self, value: f32) -> SplitPanelConfig {
        self.gap = Some(value);
        self
    }

    /// Custom visual variant style.
    #[must_use]
    pub const fn custom_variant(mut self, value: Style) -> SplitPanelConfig {
        self.custom_variant = Some(value);
        self
    }
}

/// Two-pane split (wrapper over layout-engine `Split`).
pub struct SplitPanel {
    id: ElementId,
    theme: Option<Theme>,
    orientation: Orientation,
    ratio: f32,
    ratio_persist: Option<LayoutRatioPersistence>,
    on_ratio_change: Option<SplitRatioChangeHandler>,
    gap: Option<f32>,
    first: Option<AnyElement>,
    second: Option<AnyElement>,
    styles: StyleProps,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for SplitPanel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SplitPanel")
            .field("orientation", &self.orientation)
            .field("ratio", &self.ratio)
            .finish_non_exhaustive()
    }
}

impl SplitPanel {
    /// New horizontal split panel (ratio 0.5). The active
    /// global/scoped config is applied over the built-in defaults,
    /// so explicit `.config(..)`/builders still win.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> SplitPanel {
        (SplitPanel {
            id: id.into(),
            theme: None,
            orientation: Orientation::Horizontal,
            ratio: 0.5,
            ratio_persist: None,
            on_ratio_change: None,
            gap: None,
            first: None,
            second: None,
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Group,
            ),
        })
        .config((*crate::config::current().split_panel).clone())
    }

    /// Apply a reusable [`SplitPanelConfig`]: only set fields apply.
    #[must_use]
    #[allow(clippy::needless_pass_by_value)] // builder consumes config by value by design
    pub fn config(mut self, config: SplitPanelConfig) -> SplitPanel {
        if let Some(v) = config.orientation {
            self.orientation = v;
        }
        if let Some(v) = config.ratio {
            self.ratio = v.clamp(0.0, 1.0);
        }
        if let Some(v) = config.gap {
            self.gap = Some(v.max(0.0));
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(custom) = config.custom_variant {
            self.styles.style = custom.merge(self.styles.style);
        }
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> SplitPanel {
        self.theme = Some(theme);
        self
    }

    /// Reusable style overrides.
    #[must_use]
    pub fn style(mut self, style: Style) -> SplitPanel {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Custom visual variant style (merged under `.style(..)`).
    #[must_use]
    pub fn custom_variant(mut self, style: Style) -> SplitPanel {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Accessibility semantics.
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> SplitPanel {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> SplitPanel {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> SplitPanel {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Pane orientation: horizontal (side by side, default) or vertical.
    #[must_use]
    pub fn orientation(mut self, orientation: Orientation) -> SplitPanel {
        self.orientation = orientation;
        self
    }

    /// First pane share of the main axis (0.0–1.0, clamped).
    #[must_use]
    pub fn ratio(mut self, ratio: f32) -> SplitPanel {
        self.ratio = ratio.clamp(0.0, 1.0);
        self
    }

    /// Load the persisted ratio from `store` under `key`
    /// (synchronously, at this builder call; stored value wins
    /// over the current ratio — call after `.ratio(..)`).
    ///
    /// Save side: `SplitPanel` has no drag (and this panel
    /// never fakes one), so the only internal save trigger is
    /// change detection at render — and only when
    /// [`Self::on_ratio_change`] is registered: when the
    /// rendered ratio differs from the retained binding's
    /// cached value, the panel saves through the binding
    /// (deduped there: an unchanged value costs no store write)
    /// and invokes the handler once for that change. The
    /// caller drives the controlled ratio: for an external
    /// change to be detected, apply `.ratio(..)` *after*
    /// [`Self::persist_ratio_bound`] on rebuilds (when persist
    /// is applied after `.ratio(..)`, the binding's cached
    /// value wins — the existing load semantics — and no
    /// change fires). Without a registered handler there is
    /// no save trigger: persist app-driven changes with
    /// `save_layout_ratio` or the retained binding's `save`.
    /// For per-frame rebuilds use [`Self::persist_ratio_bound`]
    /// with a retained [`LayoutRatioPersistence`] so rebuilds
    /// return the binding's cached value instead of
    /// re-reading the store. For a draggable divider use
    /// `ResizablePanel`, whose drag end saves automatically.
    #[must_use]
    pub fn persist_ratio(self, store: Rc<dyn PersistStore>, key: impl Into<String>) -> SplitPanel {
        self.persist_ratio_bound(LayoutRatioPersistence::new(store, key))
    }

    /// [`Self::persist_ratio`] with a caller-retained binding;
    /// this panel keeps a clone of it for
    /// [`Self::persist_last_error`] and cache continuity.
    #[must_use]
    pub fn persist_ratio_bound(mut self, persist: LayoutRatioPersistence) -> SplitPanel {
        self.ratio = persist.load_or(self.ratio);
        self.ratio_persist = Some(persist);
        self
    }

    /// Last persistence save error recorded on the bound ratio
    /// persistence, when any save through it failed.
    #[must_use]
    pub fn persist_last_error(&self) -> Option<String> {
        self.ratio_persist
            .as_ref()
            .and_then(LayoutRatioPersistence::last_error)
    }

    /// Ratio-change handler (see [`Self::persist_ratio`] for
    /// the detection/save semantics). Fires at render, once
    /// per detected change, only when a retained binding from
    /// [`Self::persist_ratio`] / [`Self::persist_ratio_bound`]
    /// is present to compare against — without one there is
    /// no retained previous value across stateless rebuilds,
    /// so the handler is not invoked. Plain `Fn(f32)` (no
    /// `Window`/`App` in the build pass).
    #[must_use]
    pub fn on_ratio_change(mut self, handler: impl Fn(f32) + 'static) -> SplitPanel {
        self.on_ratio_change = Some(Rc::new(handler));
        self
    }

    /// Gap between panes in logical px.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> SplitPanel {
        self.gap = Some(gap.max(0.0));
        self
    }

    /// First pane content.
    #[must_use]
    pub fn first(mut self, content: impl IntoElement) -> SplitPanel {
        self.first = Some(content.into_any_element());
        self
    }

    /// Second pane content.
    #[must_use]
    pub fn second(mut self, content: impl IntoElement) -> SplitPanel {
        self.second = Some(content.into_any_element());
        self
    }
}

impl IntoElement for SplitPanel {
    type Element = AnyElement;

    fn into_element(mut self) -> AnyElement {
        // Change-detected save (see `persist_ratio` docs):
        // only with a registered handler and a retained
        // binding whose cached value differs from the ratio
        // being rendered. The binding dedupes the store write.
        #[allow(clippy::float_cmp)] // exact compare is the change detector (persist dedupe)
        if let Some(handler) = &self.on_ratio_change
            && let Some(persist) = &self.ratio_persist
            && persist
                .current()
                .is_some_and(|previous| previous != self.ratio)
        {
            let _ = persist.save(self.ratio);
            handler(self.ratio);
        }
        let theme = resolve_theme(self.theme.clone());
        let mut split = match self.orientation {
            Orientation::Horizontal => Split::horizontal(),
            Orientation::Vertical => Split::vertical(),
        }
        .ratio(self.ratio);
        if let Some(gap) = self.gap {
            split = split.gap(gap);
        }
        if let Some(first) = self.first.take() {
            split = split.first(first);
        }
        if let Some(second) = self.second.take() {
            split = split.second(second);
        }
        let root = div().id(self.id.clone()).flex().size_full().child(split);
        let a11y_info = self.accessibility.clone();
        let styled = self.styles.apply_all(root, &theme, false);
        crate::accessibility::wrap_accessible(styled.into_any_element(), a11y_info, None)
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for SplitPanelConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}
