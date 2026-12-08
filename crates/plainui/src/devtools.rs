//! Developer experience & DevTools: diagnostics snapshots,
//! bounded perf sampling, accessibility-tree inspection and
//! metadata browser panels for in-app dev surfaces.
//!
//! Everything here reads existing registries (metadata,
//! accessibility tree, renderer capabilities, resource
//! diagnostics) at render/call time — no background work, no
//! timers, no idle cost. Perf sampling is explicit:
//! [`measure`] wraps a closure and records its wall-clock
//! duration into a bounded ring (128 samples); numbers are
//! per-call durations on this machine, never presented as
//! frame-rate or memory claims.

use crate::semantic::SemanticColor;
use crate::theme::{Theme, resolve_theme};
use gpui::{AnyElement, IntoElement, ParentElement, Styled, Window, WindowId, div, px};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::time::Instant;

/// One recorded perf sample.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PerfSample {
    /// Sample name (free-form label).
    pub name: String,
    /// Wall-clock duration in microseconds.
    pub micros: u64,
}

/// Maximum retained perf samples (oldest evicted first).
pub const MAX_PERF_SAMPLES: usize = 128;

thread_local! {
    static PERF_SAMPLES: RefCell<VecDeque<PerfSample>> = RefCell::new(VecDeque::new());
}

/// Run `f`, recording its wall-clock duration under `name`.
/// Returns `f`'s result unchanged.
pub fn measure<R>(name: impl Into<String>, f: impl FnOnce() -> R) -> R {
    let start = Instant::now();
    let result = f();
    let micros = start.elapsed().as_micros() as u64;
    PERF_SAMPLES.with(|samples| {
        let mut samples = samples.borrow_mut();
        samples.push_back(PerfSample {
            name: name.into(),
            micros,
        });
        while samples.len() > MAX_PERF_SAMPLES {
            samples.pop_front();
        }
    });
    result
}

/// Snapshot of retained perf samples (oldest first).
#[must_use]
pub fn perf_samples() -> Vec<PerfSample> {
    PERF_SAMPLES.with(|samples| samples.borrow().iter().cloned().collect())
}

/// Clear all retained perf samples.
pub fn clear_perf_samples() {
    PERF_SAMPLES.with(|samples| samples.borrow_mut().clear());
}

/// Count accessibility-tree nodes per role name for `window_id`
/// (sorted by count desc, then name).
#[must_use]
pub fn tree_summary(window_id: WindowId) -> Vec<(String, usize)> {
    let nodes = crate::accessibility::accessibility_tree(window_id);
    let mut counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for node in &nodes {
        *counts.entry(node.info.role.name().to_string()).or_default() += 1;
    }
    let mut out: Vec<(String, usize)> = counts.into_iter().collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    out
}

/// Total accessibility-tree node count for `window_id`.
#[must_use]
pub fn tree_node_count(window_id: WindowId) -> usize {
    crate::accessibility::accessibility_tree(window_id).len()
}

/// One metadata line per registered component
/// (`Name — role (interactive/focusable/disabled) — docs — headless`).
#[must_use]
pub fn metadata_lines() -> Vec<String> {
    crate::metadata::component_metadata()
        .iter()
        .map(|entry| {
            let flags = [
                entry.interactive.then_some("interactive"),
                entry.focusable.then_some("focusable"),
                entry.has_disabled.then_some("disabled"),
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join("+");
            format!(
                "{} — {} [{}] — {} — headless: {}",
                entry.name,
                entry.role.name(),
                if flags.is_empty() { "static" } else { &flags },
                entry.docs,
                entry.headless.unwrap_or("-")
            )
        })
        .collect()
}

/// Full diagnostics text lines for `window` (platform facts,
/// renderer capabilities, resource estimates, registry
/// counts, recent perf samples). Estimates are labeled as
/// estimates — driver memory is never measured here.
#[must_use]
pub fn diagnostics_lines(window: &Window) -> Vec<String> {
    let mut lines = crate::shell::PlatformInfo::current().about_lines();
    let caps = crate::rendering::RendererCapabilities::current_for(window);
    lines.push(format!(
        "Capabilities: fx {}, backdrop {}, content blur {}, backdrop blur {}, colour filters {}",
        yes_no(window.fx_supported()),
        yes_no(caps.backdrop_sampling),
        yes_no(caps.content_blur),
        yes_no(caps.backdrop_blur),
        yes_no(caps.subtree_color_filter)
    ));
    lines.push(format!(
        "Capabilities: custom shaders {}, blend modes {}, subtree transforms {}, gradient cache {} entries",
        yes_no(caps.custom_shader),
        yes_no(caps.blend_modes),
        yes_no(caps.subtree_transform),
        crate::rendering::gradient_cache_len()
    ));
    let resources = crate::rendering::resource_diagnostics(window);
    lines.push(format!(
        "Resources (estimates): gradient cache {} entries / {} B, shader textures {:?}, fx targets ~{} B",
        resources.gradient_cache_entries,
        resources.gradient_cache_bytes,
        resources.shader_textures,
        resources.estimated_fx_bytes
    ));
    lines.push(format!(
        "Registries: {} components in metadata, {} accessibility nodes in this window's tree",
        crate::metadata::metadata_count(),
        tree_node_count(window.window_handle().window_id())
    ));
    let samples = perf_samples();
    lines.push(format!(
        "Perf samples retained: {} (max {MAX_PERF_SAMPLES})",
        samples.len()
    ));
    for sample in samples.iter().rev().take(5) {
        lines.push(format!("  · {} — {} µs", sample.name, sample.micros));
    }
    lines
}

fn yes_no(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}

/// Compact diagnostics panel for in-app dev surfaces
/// (reads registries at render; no timers or polling).
pub struct DiagnosticsPanel {
    window_id: Option<WindowId>,
    theme: Option<Theme>,
    max_perf_lines: usize,
}

impl std::fmt::Debug for DiagnosticsPanel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DiagnosticsPanel").finish_non_exhaustive()
    }
}

impl DiagnosticsPanel {
    /// New panel (window-scoped lines need `.window_id(..)`).
    #[must_use]
    pub fn new() -> DiagnosticsPanel {
        DiagnosticsPanel {
            window_id: None,
            theme: None,
            max_perf_lines: 5,
        }
    }

    /// Window whose tree/resources are summarized.
    #[must_use]
    pub fn window_id(mut self, window_id: WindowId) -> DiagnosticsPanel {
        self.window_id = Some(window_id);
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> DiagnosticsPanel {
        self.theme = Some(theme);
        self
    }

    /// Recent perf samples shown (default 5).
    #[must_use]
    pub const fn max_perf_lines(mut self, max: usize) -> DiagnosticsPanel {
        self.max_perf_lines = max;
        self
    }
}

impl Default for DiagnosticsPanel {
    fn default() -> DiagnosticsPanel {
        DiagnosticsPanel::new()
    }
}

impl IntoElement for DiagnosticsPanel {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let info = crate::shell::PlatformInfo::current();
        let caps = crate::rendering::RendererCapabilities::current();
        let mut lines: Vec<String> = info.about_lines();
        lines.push(format!(
            "Renderer: custom shaders {}, backdrop {}, blends {}",
            yes_no(caps.custom_shader),
            yes_no(caps.backdrop_sampling),
            yes_no(caps.blend_modes)
        ));
        lines.push(format!(
            "Registries: {} components · gradient cache {} entries",
            crate::metadata::metadata_count(),
            crate::rendering::gradient_cache_len()
        ));
        if let Some(window_id) = self.window_id {
            lines.push(format!(
                "Accessibility tree: {} nodes",
                tree_node_count(window_id)
            ));
            for (role, count) in tree_summary(window_id).iter().take(6) {
                lines.push(format!("  · {role}: {count}"));
            }
        }
        let samples = perf_samples();
        lines.push(format!("Perf samples: {} retained", samples.len()));
        for sample in samples.iter().rev().take(self.max_perf_lines) {
            lines.push(format!("  · {} — {} µs", sample.name, sample.micros));
        }
        let mut column = div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(1.0))
            .p(theme.tokens.spacing(3.0))
            .rounded(px(8.0))
            .bg(theme.colors.get(SemanticColor::Muted));
        for line in lines {
            column = column.child(
                div()
                    .text_color(theme.colors.get(SemanticColor::Foreground))
                    .child(line),
            );
        }
        column.into_any_element()
    }
}

/// Live accessibility-tree inspector (bounded row count).
pub struct AccessibilityTreeView {
    window_id: Option<WindowId>,
    max_nodes: usize,
    theme: Option<Theme>,
}

impl std::fmt::Debug for AccessibilityTreeView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AccessibilityTreeView")
            .field("max_nodes", &self.max_nodes)
            .finish_non_exhaustive()
    }
}

impl AccessibilityTreeView {
    /// New inspector (set `.window_id(..)` to inspect a tree).
    #[must_use]
    pub fn new() -> AccessibilityTreeView {
        AccessibilityTreeView {
            window_id: None,
            max_nodes: 120,
            theme: None,
        }
    }

    /// Window whose tree to inspect.
    #[must_use]
    pub fn window_id(mut self, window_id: WindowId) -> AccessibilityTreeView {
        self.window_id = Some(window_id);
        self
    }

    /// Maximum rows rendered (default 120; remainder noted).
    #[must_use]
    pub const fn max_nodes(mut self, max: usize) -> AccessibilityTreeView {
        self.max_nodes = max;
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> AccessibilityTreeView {
        self.theme = Some(theme);
        self
    }
}

impl Default for AccessibilityTreeView {
    fn default() -> AccessibilityTreeView {
        AccessibilityTreeView::new()
    }
}

impl IntoElement for AccessibilityTreeView {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let mut column = div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(1.0))
            .p(theme.tokens.spacing(3.0))
            .rounded(px(8.0))
            .bg(theme.colors.get(SemanticColor::Muted));
        let Some(window_id) = self.window_id else {
            return column
                .child(div().child("(no window id set)".to_string()))
                .into_any_element();
        };
        let nodes = crate::accessibility::accessibility_tree(window_id);
        let total = nodes.len();
        for node in nodes.iter().take(self.max_nodes) {
            let depth = node.path.len().saturating_sub(1);
            let label = node
                .info
                .name
                .as_ref()
                .map(|name| format!("{} {:?}", node.info.role.name(), name))
                .unwrap_or_else(|| node.info.role.name().to_string());
            let focused = node.focused;
            column = column.child(
                div()
                    .pl(px((depth * 14) as f32))
                    .text_color(if focused {
                        theme.colors.get(SemanticColor::Primary)
                    } else {
                        theme.colors.get(SemanticColor::Foreground)
                    })
                    .child(if focused {
                        format!("● {label}")
                    } else {
                        label
                    }),
            );
        }
        if total > self.max_nodes {
            column = column.child(
                div()
                    .text_color(theme.colors.get(SemanticColor::MutedForeground))
                    .child(format!("… +{} more nodes", total - self.max_nodes)),
            );
        }
        column.into_any_element()
    }
}
