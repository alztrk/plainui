//! scope_peer (split from `responsive.rs`; see the parent module docs).

use crate::style::Style;
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, Bounds, Element, FocusHandle, GlobalElementId, InspectorElementId,
    InteractiveElement, IntoElement, LayoutId, ParentElement, Pixels, Refineable,
    StatefulInteractiveElement, Style as GpuiStyle, Window,
};
use std::cell::RefCell;
use std::collections::HashMap;

use super::wrapper::*;

/// Condition evaluated against a [`StyleScope`] snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScopeCondition {
    /// Always applies.
    Always,
    /// The scope subtree is hovered.
    Hover,
    /// The scope's focus handle (if provided) is focused.
    Focus,
    /// A descendant of the scope (via its focus handle's group)
    /// is focused.
    FocusWithin,
    /// Owner-supplied checked state.
    Checked,
    /// Owner-supplied selected state.
    Selected,
    /// Owner-supplied open state.
    Open,
    /// Owner-supplied disabled state.
    Disabled,
    /// Owner-supplied invalid state.
    Invalid,
    /// Owner-supplied loading state.
    Loading,
    /// Data attribute equals a value.
    DataEquals(&'static str, &'static str),
    /// Data attribute is present.
    DataPresent(&'static str),
    /// Both conditions match.
    And(Box<ScopeCondition>, Box<ScopeCondition>),
    /// Either condition matches.
    Or(Box<ScopeCondition>, Box<ScopeCondition>),
    /// The inner condition does not match.
    Not(Box<ScopeCondition>),
    /// A peer element published under `id` is in `state`.
    Peer {
        /// Peer registry id (see [`publish_peer_state`]).
        id: &'static str,
        /// Required peer state.
        state: PeerState,
    },
    /// First child (1-based position 1).
    FirstChild,
    /// Last child.
    LastChild,
    /// Only child.
    OnlyChild,
    /// Odd-positioned child (1-based).
    OddChild,
    /// Even-positioned child (1-based).
    EvenChild,
    /// Child at 1-based position `n`.
    NthChild(usize),
    /// Child matching `An+B` (1-based; exists k ≥ 0 with
    /// `a·k + b = position`).
    NthChildAnB {
        /// Step.
        a: i32,
        /// Offset.
        b: i32,
    },
}

impl ScopeCondition {
    /// Logical AND combinator.
    #[must_use]
    pub fn and(self, other: ScopeCondition) -> ScopeCondition {
        ScopeCondition::And(Box::new(self), Box::new(other))
    }

    /// Logical OR combinator.
    #[must_use]
    pub fn or(self, other: ScopeCondition) -> ScopeCondition {
        ScopeCondition::Or(Box::new(self), Box::new(other))
    }

    /// Logical NOT.
    #[must_use]
    #[allow(clippy::should_implement_trait)] // builder combinator named to mirror `and`/`or` (not the std `Not` trait)
    pub fn not(self) -> ScopeCondition {
        ScopeCondition::Not(Box::new(self))
    }

    fn collect_peer_ids<'a>(&'a self, out: &mut Vec<&'a str>) {
        match self {
            ScopeCondition::And(a, b) | ScopeCondition::Or(a, b) => {
                a.collect_peer_ids(out);
                b.collect_peer_ids(out);
            }
            ScopeCondition::Not(inner) => inner.collect_peer_ids(out),
            ScopeCondition::Peer { id, .. } if !out.contains(id) => {
                out.push(id);
            }
            _ => {}
        }
    }
}

/// A single peer state (for [`ScopeCondition::Peer`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PeerState {
    /// Peer hovered.
    Hover,
    /// Peer focused.
    Focus,
    /// Peer focus-visible.
    FocusVisible,
    /// Peer checked.
    Checked,
    /// Peer selected.
    Selected,
    /// Peer open.
    Open,
    /// Peer disabled.
    Disabled,
    /// Peer invalid.
    Invalid,
    /// Peer loading.
    Loading,
    /// Peer indeterminate (tri-state).
    Indeterminate,
}

/// Published peer state snapshot (see [`publish_peer_state`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // independent peer-state flags
pub struct PeerSnapshot {
    /// Hovered.
    pub hovered: bool,
    /// Focused.
    pub focused: bool,
    /// Focus-visible.
    pub focus_visible: bool,
    /// Checked.
    pub checked: bool,
    /// Selected.
    pub selected: bool,
    /// Open.
    pub open: bool,
    /// Disabled.
    pub disabled: bool,
    /// Invalid.
    pub invalid: bool,
    /// Loading.
    pub loading: bool,
    /// Indeterminate (tri-state mid).
    pub indeterminate: bool,
}

impl PeerSnapshot {
    fn matches(self, state: PeerState) -> bool {
        match state {
            PeerState::Hover => self.hovered,
            PeerState::Focus => self.focused,
            PeerState::FocusVisible => self.focus_visible,
            PeerState::Checked => self.checked,
            PeerState::Selected => self.selected,
            PeerState::Open => self.open,
            PeerState::Disabled => self.disabled,
            PeerState::Invalid => self.invalid,
            PeerState::Loading => self.loading,
            PeerState::Indeterminate => self.indeterminate,
        }
    }

    /// Builder-style setter for `hovered`.
    #[must_use]
    pub const fn hovered(mut self, value: bool) -> PeerSnapshot {
        self.hovered = value;
        self
    }

    /// Builder-style setter for `focused`.
    #[must_use]
    pub const fn focused(mut self, value: bool) -> PeerSnapshot {
        self.focused = value;
        self
    }

    /// Builder-style setter for `checked`.
    #[must_use]
    pub const fn checked(mut self, value: bool) -> PeerSnapshot {
        self.checked = value;
        self
    }

    /// Builder-style setter for `selected`.
    #[must_use]
    pub const fn selected(mut self, value: bool) -> PeerSnapshot {
        self.selected = value;
        self
    }

    /// Builder-style setter for `open`.
    #[must_use]
    pub const fn open(mut self, value: bool) -> PeerSnapshot {
        self.open = value;
        self
    }

    /// Builder-style setter for `disabled`.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> PeerSnapshot {
        self.disabled = value;
        self
    }

    /// Builder-style setter for `invalid`.
    #[must_use]
    pub const fn invalid(mut self, value: bool) -> PeerSnapshot {
        self.invalid = value;
        self
    }

    /// Builder-style setter for `loading`.
    #[must_use]
    pub const fn loading(mut self, value: bool) -> PeerSnapshot {
        self.loading = value;
        self
    }
}

pub(super) const PEER_REGISTRY_CAP: usize = 256;

/// Bounded peer registry (snapshots by key with generation,
/// FIFO eviction order).
pub(crate) type PeerRegistry = (
    HashMap<String, (PeerSnapshot, u64)>,
    std::collections::VecDeque<String>,
);

thread_local! {
    static PEER_REGISTRY: RefCell<PeerRegistry> =
        RefCell::new((HashMap::new(), std::collections::VecDeque::new()));
}

/// Lifecycle sweep: drop peer entries neither published nor
/// looked up within the last frame generation (their scopes
/// stopped rendering). Mounted scopes look their peers up
/// every frame, so live peers are never evicted; the FIFO cap
/// remains as a backstop.
pub(crate) fn sweep_peers(generation: u64) {
    PEER_REGISTRY.with(|registry| {
        let mut registry = registry.borrow_mut();
        let (map, order) = &mut *registry;
        map.retain(|_, (_, gen_val)| generation.saturating_sub(*gen_val) <= 1);
        order.retain(|k| map.contains_key(k));
    });
}

/// Publish (or replace) the state of a peer element under `id`
/// for [`ScopeCondition::Peer`] resolution. Publishers should
/// call this on state changes (hover/focus/check events) and
/// [`clear_peer_state`] on unmount. Bounded registry.
pub fn publish_peer_state(window: &Window, id: &str, snapshot: PeerSnapshot) {
    let key = format!("{:?}:{id}", window.window_handle().window_id());
    let generation = crate::lifecycle::current_generation();
    let changed = PEER_REGISTRY.with(|registry| {
        let mut registry = registry.borrow_mut();
        let is_new = !registry.0.contains_key(&key);
        let changed = registry
            .0
            .get(&key)
            .is_none_or(|(existing, _)| *existing != snapshot);
        registry.0.insert(key, (snapshot, generation));
        if is_new {
            registry.1.push_back({
                let key = format!("{:?}:{id}", window.window_handle().window_id());
                key
            });
            while registry.0.len() > PEER_REGISTRY_CAP {
                match registry.1.pop_front() {
                    Some(evict) => {
                        registry.0.remove(&evict);
                    }
                    None => break,
                }
            }
        }
        changed
    });
    // Conditional invalidation: a changed peer snapshot
    // schedules one coalesced frame so dependent scopes
    // re-evaluate promptly (no polling; unchanged publishes
    // schedule nothing).
    if changed {
        crate::motion::request_frame_coalesced(window);
    }
}

/// Clear a peer's published state (unmount cleanup).
pub fn clear_peer_state(window: &Window, id: &str) {
    let key = format!("{:?}:{id}", window.window_handle().window_id());
    PEER_REGISTRY.with(|registry| {
        registry.borrow_mut().0.remove(&key);
    });
}

pub(super) fn lookup_peer_state(window: &Window, id: &str) -> Option<PeerSnapshot> {
    let key = format!("{:?}:{id}", window.window_handle().window_id());
    let generation = crate::lifecycle::current_generation();
    PEER_REGISTRY.with(|registry| {
        let mut registry = registry.borrow_mut();
        // Touch: a scope evaluating this peer each frame keeps
        // the entry alive across lifecycle sweeps.
        match registry.0.get_mut(&key) {
            Some((snapshot, gen_val)) => {
                *gen_val = generation;
                Some(*snapshot)
            }
            None => None,
        }
    })
}

/// Current published peer snapshot, if any.
#[must_use]
pub fn peer_state(window: &Window, id: &str) -> Option<PeerSnapshot> {
    lookup_peer_state(window, id)
}

/// Mutate a peer's published snapshot in place (creating it when
/// absent), preserving sibling fields — the automatic-publishing
/// entry point for standard components.
pub fn update_peer_state(window: &Window, id: &str, update: impl FnOnce(&mut PeerSnapshot)) {
    let key = format!("{:?}:{id}", window.window_handle().window_id());
    let generation = crate::lifecycle::current_generation();
    let changed = PEER_REGISTRY.with(|registry| {
        let mut registry = registry.borrow_mut();
        let is_new = !registry.0.contains_key(&key);
        let before = registry.0.get(&key).map(|(snapshot, _)| *snapshot);
        let entry = registry
            .0
            .entry(key.clone())
            .or_insert((PeerSnapshot::default(), generation));
        update(&mut entry.0);
        entry.1 = generation;
        let changed = before != Some(entry.0);
        if is_new {
            registry.1.push_back(key);
            while registry.0.len() > PEER_REGISTRY_CAP {
                match registry.1.pop_front() {
                    Some(evict) => {
                        registry.0.remove(&evict);
                    }
                    None => break,
                }
            }
        }
        changed
    });
    if changed {
        crate::motion::request_frame_coalesced(window);
    }
}

pub(super) fn update_peer_hover(window: &Window, id: &str, hovered: bool) {
    update_peer_state(window, id, |peer| {
        peer.hovered = hovered;
    });
}

/// Runtime snapshot a [`ScopeCondition`] matches against.
#[derive(Clone, Debug, Default, PartialEq)]
#[allow(clippy::struct_excessive_bools)] // independent snapshot state flags
pub struct ScopeSnapshot {
    /// Scope hovered.
    pub hovered: bool,
    /// Scope focus handle focused.
    pub focused: bool,
    /// Checked state supplied by the owner.
    pub checked: bool,
    /// Selected state supplied by the owner.
    pub selected: bool,
    /// Open state supplied by the owner.
    pub open: bool,
    /// Disabled state supplied by the owner.
    pub disabled: bool,
    /// Invalid state supplied by the owner.
    pub invalid: bool,
    /// Loading state supplied by the owner.
    pub loading: bool,
    /// A descendant (focus group) is focused.
    pub focus_within: bool,
    /// 0-based structural index within the parent, if supplied.
    pub index: Option<usize>,
    /// Sibling count for structural selectors, if supplied.
    pub sibling_count: Option<usize>,
    /// Resolved peer snapshots for `Peer` conditions in scope.
    pub peers: Vec<(String, PeerSnapshot)>,
    /// Data attributes supplied by the owner.
    pub data: Vec<(String, String)>,
}

impl ScopeCondition {
    /// Whether this condition matches `snapshot`.
    #[must_use]
    /// # Panics
    ///
    /// The `LastChild` arm unwraps `index`/`sibling_count` only after
    /// checking both are `Some`, so it does not panic for snapshots
    /// produced by the scope system.
    pub fn matches(&self, snapshot: &ScopeSnapshot) -> bool {
        match self {
            ScopeCondition::Always => true,
            ScopeCondition::Hover => snapshot.hovered,
            ScopeCondition::Focus => snapshot.focused,
            ScopeCondition::Checked => snapshot.checked,
            ScopeCondition::Selected => snapshot.selected,
            ScopeCondition::Open => snapshot.open,
            ScopeCondition::Disabled => snapshot.disabled,
            ScopeCondition::Invalid => snapshot.invalid,
            ScopeCondition::FocusWithin => snapshot.focus_within,
            ScopeCondition::Loading => snapshot.loading,
            ScopeCondition::DataEquals(key, value) => {
                snapshot.data.iter().any(|(k, v)| k == key && v == value)
            }
            ScopeCondition::DataPresent(key) => snapshot.data.iter().any(|(k, _)| k == key),
            ScopeCondition::And(a, b) => a.matches(snapshot) && b.matches(snapshot),
            ScopeCondition::Or(a, b) => a.matches(snapshot) || b.matches(snapshot),
            ScopeCondition::Not(inner) => !inner.matches(snapshot),
            ScopeCondition::Peer { id, state } => snapshot
                .peers
                .iter()
                .find(|(peer_id, _)| peer_id == id)
                .is_some_and(|(_, peer)| peer.matches(*state)),
            ScopeCondition::FirstChild => snapshot.index == Some(0),
            ScopeCondition::LastChild => match (snapshot.index, snapshot.sibling_count) {
                (Some(index), Some(count)) => index + 1 == count,
                _ => false,
            },
            ScopeCondition::OnlyChild => snapshot.sibling_count == Some(1),
            ScopeCondition::OddChild => snapshot.index.is_some_and(|ix| ix % 2 == 0),
            ScopeCondition::EvenChild => snapshot.index.is_some_and(|ix| ix % 2 == 1),
            ScopeCondition::NthChild(n) => snapshot.index.is_some_and(|ix| ix + 1 == *n),
            ScopeCondition::NthChildAnB { a, b } => snapshot.index.is_some_and(|ix| {
                let position = i32::try_from(ix + 1).unwrap_or(i32::MAX);
                if *a == 0 {
                    position == *b
                } else {
                    let k = position - *b;
                    k % *a == 0 && k / *a >= 0
                }
            }),
        }
    }
}

pub(super) const SCOPE_REGISTRY_CAP: usize = 256;

thread_local! {
    static SCOPE_HOVER: RefCell<(HashMap<String, bool>, std::collections::VecDeque<String>)> =
        RefCell::new((HashMap::new(), std::collections::VecDeque::new()));
}

pub(super) fn scope_key(window: &Window, id: &str) -> String {
    format!("{:?}:{id}", window.window_handle().window_id())
}

pub(super) fn set_scope_hover(key: String, hovered: bool) {
    SCOPE_HOVER.with(|registry| {
        let mut registry = registry.borrow_mut();
        let is_new = !registry.0.contains_key(&key);
        registry.0.insert(key.clone(), hovered);
        if is_new {
            registry.1.push_back(key);
            while registry.0.len() > SCOPE_REGISTRY_CAP {
                match registry.1.pop_front() {
                    Some(evict) => {
                        registry.0.remove(&evict);
                    }
                    None => break,
                }
            }
        }
    });
}

pub(super) fn scope_hovered(key: &str) -> bool {
    SCOPE_HOVER.with(|registry| registry.borrow().0.get(key).copied().unwrap_or(false))
}

/// Parent/group conditional styling: styles applied to the scope
/// root when conditions match. Hover is tracked live (pointer
/// over the subtree); focus uses the optional handle; checked/
/// selected/open/disabled/invalid and data attributes are
/// owner-supplied values re-read every frame (the owner rebuilds
/// the scope when they change). Sibling ("peer") styling is not
/// provided — compose scopes explicitly instead.
#[allow(clippy::struct_excessive_bools)] // independent owner-supplied state flags
pub struct StyleScope {
    pub(super) id: String,
    pub(super) child: Option<AnyElement>,
    pub(super) theme: Option<Theme>,
    pub(super) base: Style,
    pub(super) rules: Vec<(ScopeCondition, Style)>,
    pub(super) data: Vec<(String, String)>,
    pub(super) checked: bool,
    pub(super) selected: bool,
    pub(super) open: bool,
    pub(super) disabled: bool,
    pub(super) invalid: bool,
    pub(super) loading: bool,
    pub(super) index: Option<usize>,
    pub(super) sibling_count: Option<usize>,
    pub(super) focus_handle: Option<FocusHandle>,
}

impl StyleScope {
    /// New scope with a stable registry id.
    #[must_use]
    pub fn new(id: impl Into<String>) -> StyleScope {
        StyleScope {
            id: id.into(),
            child: None,
            theme: None,
            base: Style::new(),
            rules: Vec::new(),
            data: Vec::new(),
            checked: false,
            selected: false,
            open: false,
            disabled: false,
            invalid: false,
            loading: false,
            index: None,
            sibling_count: None,
            focus_handle: None,
        }
    }

    /// Scoped child content.
    #[must_use]
    pub fn child(mut self, child: impl IntoElement) -> StyleScope {
        self.child = Some(child.into_any_element());
        self
    }

    /// Explicit theme for resolving rule styles.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> StyleScope {
        self.theme = Some(theme);
        self
    }

    /// Unconditional base style for the scope root.
    #[must_use]
    pub fn style(mut self, style: Style) -> StyleScope {
        self.base = self.base.merge(style);
        self
    }

    /// Apply a named style preset: its base style becomes the
    /// scope base (merged), and every typed condition rule
    /// (from `[styles.<name>.conditions.*]` TOML or
    /// programmatic `StylePreset::condition`) is appended in
    /// preset order.
    #[must_use]
    pub fn preset(mut self, preset: &crate::config::StylePreset) -> StyleScope {
        self.base = self.base.merge(preset.style);
        for (condition, style) in &preset.conditions {
            self.rules.push((condition.clone(), *style));
        }
        self
    }

    /// Add a conditional style (later rules win per field).
    #[must_use]
    pub fn when(mut self, condition: ScopeCondition, style: Style) -> StyleScope {
        self.rules.push((condition, style));
        self
    }

    /// Hover style shorthand.
    #[must_use]
    pub fn hover_style(self, style: Style) -> StyleScope {
        self.when(ScopeCondition::Hover, style)
    }

    /// Focus style shorthand (needs [`StyleScope::focus_handle`]).
    #[must_use]
    pub fn focus_style(self, style: Style) -> StyleScope {
        self.when(ScopeCondition::Focus, style)
    }

    /// Focus handle read for the `Focus` condition.
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> StyleScope {
        self.focus_handle = Some(handle);
        self
    }

    /// Data attribute for `DataEquals`/`DataPresent` conditions.
    #[must_use]
    pub fn data(mut self, key: impl Into<String>, value: impl Into<String>) -> StyleScope {
        self.data.push((key.into(), value.into()));
        self
    }

    /// Owner-supplied checked state.
    #[must_use]
    pub const fn checked(mut self, value: bool) -> StyleScope {
        self.checked = value;
        self
    }

    /// Owner-supplied selected state.
    #[must_use]
    pub const fn selected(mut self, value: bool) -> StyleScope {
        self.selected = value;
        self
    }

    /// Owner-supplied open state.
    #[must_use]
    pub const fn open(mut self, value: bool) -> StyleScope {
        self.open = value;
        self
    }

    /// Owner-supplied disabled state.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> StyleScope {
        self.disabled = value;
        self
    }

    /// Owner-supplied invalid state.
    #[must_use]
    pub const fn invalid(mut self, value: bool) -> StyleScope {
        self.invalid = value;
        self
    }

    /// Owner-supplied loading state.
    #[must_use]
    pub const fn loading(mut self, value: bool) -> StyleScope {
        self.loading = value;
        self
    }

    /// Structural position (0-based index + sibling count) for
    /// First/Last/Odd/Even/Nth conditions.
    #[must_use]
    pub const fn at(mut self, index: usize, sibling_count: usize) -> StyleScope {
        self.index = Some(index);
        self.sibling_count = Some(sibling_count);
        self
    }

    /// Structural index (0-based) without a known sibling count.
    #[must_use]
    pub const fn index(mut self, index: usize) -> StyleScope {
        self.index = Some(index);
        self
    }

    /// Sibling count for structural selectors.
    #[must_use]
    pub const fn sibling_count(mut self, count: usize) -> StyleScope {
        self.sibling_count = Some(count);
        self
    }

    /// Peer-state style shorthand (see [`ScopeCondition::Peer`]).
    #[must_use]
    pub fn when_peer(self, peer_id: &'static str, state: PeerState, style: Style) -> StyleScope {
        self.when(ScopeCondition::Peer { id: peer_id, state }, style)
    }
}

pub(super) struct ScopedStyleElement {
    pub(super) id: String,
    pub(super) child: Option<AnyElement>,
    pub(super) theme: Option<Theme>,
    pub(super) base: Style,
    pub(super) rules: Vec<(ScopeCondition, Style)>,
    pub(super) snapshot: ScopeSnapshot,
    pub(super) focus_handle: Option<FocusHandle>,
}

impl Element for ScopedStyleElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<gpui::ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut snapshot = self.snapshot.clone();
        snapshot.hovered = scope_hovered(&scope_key(window, &self.id));
        snapshot.focused = self
            .focus_handle
            .as_ref()
            .is_some_and(|handle| handle.is_focused(window));
        snapshot.focus_within = self
            .focus_handle
            .as_ref()
            .is_some_and(|handle| handle.within_focused(window, cx));
        // Resolve peer states referenced by this scope's rules
        // (skipped entirely when no rule references a peer).
        {
            fn has_peer(condition: &ScopeCondition) -> bool {
                match condition {
                    ScopeCondition::Peer { .. } => true,
                    ScopeCondition::And(a, b) | ScopeCondition::Or(a, b) => {
                        has_peer(a) || has_peer(b)
                    }
                    ScopeCondition::Not(inner) => has_peer(inner),
                    _ => false,
                }
            }
            if self.rules.iter().any(|(condition, _)| has_peer(condition)) {
                let mut peer_ids: Vec<&str> = Vec::new();
                for (condition, _) in &self.rules {
                    condition.collect_peer_ids(&mut peer_ids);
                }
                snapshot.peers = peer_ids
                    .iter()
                    .filter_map(|id| {
                        lookup_peer_state(window, id).map(|state| (id.to_string(), state))
                    })
                    .collect();
            }
        }
        let mut merged = self.base;
        for (condition, style) in &self.rules {
            if condition.matches(&snapshot) {
                merged = merged.merge(*style);
            }
        }
        let theme = resolve_theme(self.theme.clone());
        let refinement = merged.to_refinement(&theme);
        let mut style = GpuiStyle::default();
        style.refine(&refinement);
        match &mut self.child {
            Some(child) => {
                let child_layout = child.request_layout(window, cx);
                (window.request_layout(style, [child_layout], cx), ())
            }
            None => (window.request_layout(style, [], cx), ()),
        }
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(child) = &mut self.child {
            child.prepaint(window, cx);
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
        if let Some(child) = &mut self.child {
            child.paint(window, cx);
        }
    }
}

impl IntoElement for StyleScope {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let snapshot = ScopeSnapshot {
            hovered: false,
            focused: false,
            checked: self.checked,
            selected: self.selected,
            open: self.open,
            disabled: self.disabled,
            invalid: self.invalid,
            loading: self.loading,
            focus_within: false,
            index: self.index,
            sibling_count: self.sibling_count,
            peers: Vec::new(),
            data: self.data.clone(),
        };
        let inner = ScopedStyleElement {
            id: self.id.clone(),
            child: self.child,
            theme: self.theme,
            base: self.base,
            rules: self.rules,
            snapshot,
            focus_handle: self.focus_handle,
        };
        let scope_id = self.id.clone();
        <gpui::Div as InteractiveElement>::id(
            gpui::div().child(inner),
            gpui::ElementId::Name(format!("plainui-style-scope-{scope_id}").into()),
        )
        .on_hover(move |hovered, window, cx| {
            set_scope_hover(scope_key(window, &scope_id), *hovered);
            // Scopes also publish themselves as peers under their
            // id (hover bit merged into any existing peer state).
            update_peer_hover(window, &scope_id, *hovered);
            crate::motion::request_frame_coalesced(window);
            let _ = cx;
        })
        .into_any_element()
    }
}

/// Convenience: a plain div used as a named query container root
/// (prefer `Container::query_container` in the layout module).
#[must_use]
pub fn query_container_div(
    name: impl Into<String>,
    id_hint: Option<gpui::ElementId>,
    child: impl IntoElement,
) -> ContainerMeasure {
    ContainerMeasure::new(name, id_hint, child.into_any_element())
}
