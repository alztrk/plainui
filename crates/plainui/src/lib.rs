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
//! Source organisation (Faz 0 reorganisation): modules are grouped
//! by responsibility (`core`, `headless`, `layout_engine`, `text`,
//! `graphics`, `state`, `app`, `platform`, `data`, plus the
//! single-engine directories `accessibility`, `motion`, `icons`,
//! `glass`, `config`, `styling`, and the `components` groups).
//! Every historical `plainui::<leaf>` path is preserved by the
//! root re-exports below, so existing imports keep working.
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
//! ## Design commitments (see `.dev/docs/policies/DESIGN_PRINCIPLES.md`)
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
/// Application infrastructure: commands, routing, persistence, shell.
pub mod app;
/// UI components built on the design system (see module documentation).
pub mod components;
/// Configuration engine: zero-config defaults, optional
/// `plainui.toml` discovery, programmatic overrides, atomic reload.
pub mod config;
#[cfg(feature = "toml-config")]
pub(crate) use config::schema as config_schema;
/// Core design-system foundations: colours, tokens, semantic
/// colours, themes, slots, context, design-system presets.
pub mod core;
/// Data presentation: virtualization windowing and charts.
pub mod data;
/// Independent Glass Engine: real optical glass materials
/// (backdrop blur, refraction, dispersion, fresnel/specular
/// terms) on the fx/custom-shader paths, with capability truth.
pub mod glass;
/// Graphics engines: effects, shaders, rendering layer, canvas.
pub mod graphics;
/// Headless interaction infrastructure: interaction handlers,
/// focus, overlay geometry, pointer capture, semantic actions,
/// drag & drop.
pub mod headless;
/// Original stroke-icon set served through GPUI's asset pipeline.
pub mod icons;
/// Layout engines: flex/grid/positioned primitives, responsive
/// and container queries, connected-component geometry.
pub mod layout_engine;
/// Shared Motion Engine: easings, transitions, springs,
/// keyframe animations, programmatic handles, stagger, and
/// enter/exit presence (see module documentation).
pub mod motion;
/// Platform-facing services: assets, fonts, i18n, component
/// metadata registry, developer tools.
pub mod platform;
/// State infrastructure: reactive signals and the form engine.
pub mod state;
/// Styling: the token/theme-to-GPUI bridge (`TokenStyleExt`) plus
/// the unified const-friendly `Style` bags (`style` submodule).
pub mod styling;
/// Text engines: rich text, shared editing buffer, index mapping.
pub mod text;

// ---------------------------------------------------------------------------
// Root compatibility re-exports: every historical `plainui::<leaf>`
// module path keeps working after the regrouping above.
// ---------------------------------------------------------------------------

pub use app::{command, persistence, routing, shell};
pub(crate) use core::lifecycle;
pub use core::prelude;
pub use core::{colors, context, design_systems, semantic, slots, theme, tokens};
pub use data::{charts, virtualization};
pub use graphics::{canvas, effects, rendering, shaders};
pub use headless::{dragdrop, focus, interaction, overlay, pointer_capture, semantic_actions};
pub use layout_engine::{connected, layout, responsive};
pub use platform::{assets, devtools, fonts, i18n, metadata};
pub use state::{forms, reactive};
pub use styling::style;
pub use text::{richtext, text_engine, text_mapping};
