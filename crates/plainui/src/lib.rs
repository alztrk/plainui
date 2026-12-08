//! # PlainUI
//!
//! PlainUI is a planned native UI library built on top of
//! [GPUI](https://gpui.rs), the GPU-accelerated UI framework developed
//! for the Zed editor.
//!
//! **Status: v1.0 (API stabilized).** The OKLCH colour system
//! ([`colors`]), design tokens and semantic colours ([`tokens`],
//! [`semantic`]), the theme engine ([`theme`]) and GPUI styling
//! bridge ([`styling`]) carry the full component set
//! (`components` module) plus the shared engines: Motion/Effects,
//! the advanced GPU renderer layer ([`rendering`]/[`shaders`]),
//! the independent Glass Engine ([`glass`]), reactive state and
//! forms ([`reactive`]/[`forms`]), commands ([`command`]),
//! routing/persistence ([`routing`]/[`persistence`]), drag & drop
//! ([`dragdrop`]), virtualization and data ([`virtualization`]),
//! charts ([`charts`]), rich text ([`richtext`]), canvas/vector
//! ([`canvas`]), assets/fonts/i18n ([`assets`]/[`fonts`]/[`i18n`]),
//! application shell ([`shell`]), DevTools ([`devtools`]) and
//! multi-design-system presets ([`design_systems`]). See
//! `ROADMAP.md` for the delivery record and documented limits.
//!
//! ## Why GPUI types are re-exported
//!
//! PlainUI is a library *on* GPUI, not a replacement for it. GPUI types
//! such as `App`, `Window`, `Context`, and the `div` element will appear
//! in PlainUI's public signatures. Re-exporting `gpui` lets downstream
//! users depend on a single crate (`plainui`) and still name those types
//! without adding a second, independently versioned GPUI dependency of
//! their own — which, for a pre-1.0 framework, would risk two
//! incompatible GPUI versions in one dependency graph.
//!
//! This re-export is a dependency-wiring decision, not a user-facing
//! design system. For everyday component construction, prefer the
//! curated [`prelude`] module (`use plainui::prelude::*;`), which
//! brings the main builders in with a single import.
//!
//! ## Design commitments (see `.dev/docs/DESIGN_PRINCIPLES.md`)
//!
//! - Native GPUI rendering and events only: no HTML, CSS, JavaScript,
//!   WebView, or browser engine, and no runtime CSS parser.
//! - Static, type-safe APIs that lean on Rust's type system.
//! - No unnecessary `unsafe`, allocation, cloning, or idle CPU/GPU work.
//! - Visual style and component behaviour stay separable, so users can
//!   restyle and extend components without forking the library.

pub use gpui;

/// Accessibility Engine: semantic roles, naming/state, the live
/// accessibility tree, high-contrast queries (see module docs for
/// the honest native-bridge boundary).
pub mod accessibility;
/// Asset sources: embedded/memory/directory/chained GPUI
/// `AssetSource` implementations.
pub mod assets;
/// Native Canvas & Vector Graphics: paint-callback canvas
/// with a vector-path vocabulary.
pub mod canvas;
/// Charts & Visualization: bar/line/area/pie charts on GPUI
/// canvas with pure scale math.
pub mod charts;
/// Original OKLCH-based colour system (see module documentation).
pub mod colors;
/// Command & Interaction Engine: named command registry on
/// GPUI actions/keybindings + semantic invocation.
pub mod command;
/// UI components built on the design system (see module documentation).
pub mod components;
/// Configuration engine: zero-config defaults, optional
/// `plainui.toml` discovery, programmatic overrides, atomic reload.
pub mod config;
#[cfg(feature = "toml-config")]
mod config_schema;
/// Connected-component geometry: shared outer shape (radius,
/// shared border, square junctions) for grouped segments.
pub mod connected;
/// Typed context propagation: type-keyed scoped values resolved
/// nearest-provider-first at conversion or layout time.
pub mod context;
/// Multi-design systems: named token/theme/variant presets
/// over the shared behaviour engines.
pub mod design_systems;
/// Developer tools: diagnostics snapshots, bounded perf
/// sampling, accessibility-tree inspection panels.
pub mod devtools;
/// Typed drag sources/drop targets on GPUI drag sessions +
/// the Pointer Capture Engine (Drag & Drop Engine).
pub mod dragdrop;
/// Visual Effects Engine: gradients, layered shadows,
/// glass/glow compositions, transforms, and colour filters
/// (see module documentation for capability truth).
pub mod effects;
/// Window-scoped focus management: scopes, history, trap cycling,
/// and shared roving-navigation math.
pub mod focus;
/// FontStacks, runtime font registration from bytes, and
/// platform font discovery helpers.
pub mod fonts;
/// Form engine: validated fields on reactive signals + aggregation.
pub mod forms;
/// Independent Glass Engine: real optical glass materials
/// (backdrop blur, refraction, dispersion, fresnel/specular
/// terms) on the fx/custom-shader paths, with capability truth.
pub mod glass;
/// Internationalization: locales, string tables with fallback
/// chains, reactive translator, locale number formatting.
pub mod i18n;
/// Original stroke-icon set served through GPUI's asset pipeline.
pub mod icons;
/// Unified interaction handlers (`InteractionConfig`/`InteractionExt`).
pub mod interaction;
/// Flex/Grid layout primitives and reusable layout configs.
pub mod layout;
/// Frame-generation lifecycle sweeps for path-keyed registries.
pub(crate) mod lifecycle;
/// Built-in component metadata registry (roles, interactivity,
/// focus/disabled behaviour, documentation anchors).
pub mod metadata;
/// Shared Motion Engine: easings, transitions, springs,
/// keyframe animations, programmatic handles, stagger, and
/// enter/exit presence (see module documentation).
pub mod motion;
/// Shared overlay positioning engine (tooltips now; popovers,
/// dropdowns, selects, and context menus can reuse it).
pub mod overlay;
/// Persistence: string stores (memory/file) + signal binding.
pub mod persistence;
/// Native pointer-capture ownership for drag interactions
/// (drawer drags, slider/scrollbar drags, custom compositions).
pub mod pointer_capture;
/// Ergonomic prelude: the commonly used builders in one import line.
pub mod prelude;
/// Reactive state: signals, derived signals, batching, view binding.
pub mod reactive;
/// Native Rendering Engine layer: renderer capabilities,
/// affine transform math, bounded paint-resource caches, and
/// gradient rasterization on GPUI's public paint API.
pub mod rendering;
/// Responsive engine: viewport conditions and container queries.
pub mod responsive;
/// Advanced text & content: rich text spans, measurement,
/// links, code blocks, callouts.
pub mod richtext;
/// Routing: path patterns + history router on a signal.
pub mod routing;
/// Semantic colour roles separated from the raw palette.
pub mod semantic;
/// Unified Semantic Action Engine: shared activation contract for
/// mouse, keyboard, accessibility and programmatic dispatch.
pub mod semantic_actions;
/// User custom fragment shaders (DirectX backend; see module docs
/// for the binding contract and capability boundary).
pub mod shaders;
/// Application Shell: window config helpers, data-driven menu
/// bar on the Command engine, platform capability snapshots.
pub mod shell;
/// Reusable slot factories (element/view/factory content slots).
pub mod slots;
/// Unified reusable styling: const-friendly `Style` bags shared by
/// every component (see module docs).
pub mod style;
/// Styling bridge from PlainUI tokens/themes onto GPUI `Styled` elements.
pub mod styling;
/// Independent text-editing engine (buffer/selection/IME/undo)
/// shared by Input/Textarea and custom headless editors.
pub mod text_engine;
/// Source-to-rendered text index mapping (password display,
/// shaped-line locals, UTF-16 for IME/UIA).
pub mod text_mapping;
/// Theme engine: light/dark/system/custom themes, overrides, density.
pub mod theme;
/// Design tokens: spacing, typography, radii, shadows, motion, and more.
pub mod tokens;
/// Virtualization: headless windowing math + GPUI-backed
/// virtual list components (fixed and variable heights).
pub mod virtualization;
