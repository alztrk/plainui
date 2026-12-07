//! # PlainUI
//!
//! PlainUI is a planned native UI library built on top of
//! [GPUI](https://gpui.rs), the GPU-accelerated UI framework developed
//! for the Zed editor.
//!
//! **Status: Phase 2 — Core components (in progress).** Phase 1 delivered:
//! the OKLCH colour system ([`colors`]), design tokens and semantic
//! colours ([`tokens`], [`semantic`]), the theme engine ([`theme`]), and
//! the GPUI styling bridge ([`styling`]). A native GPUI showcase binary
//! (`crates/showcase`) exercises the public API. No components, animation
//! engine, responsive engine, or event engine exists yet — those arrive
//! in later phases (see `ROADMAP.md`), only once their GPUI foundations
//! have been verified (see `GPUI_CAPABILITIES.md`).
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
//! design system: a curated `plainui` prelude and component APIs are
//! planned for later phases and are deliberately absent here rather than
//! shipped as placeholders.
//!
//! ## Design commitments (see `DESIGN_PRINCIPLES.md`)
//!
//! - Native GPUI rendering and events only: no HTML, CSS, JavaScript,
//!   WebView, or browser engine, and no runtime CSS parser.
//! - Static, type-safe APIs that lean on Rust's type system.
//! - No unnecessary `unsafe`, allocation, cloning, or idle CPU/GPU work.
//! - Visual style and component behaviour stay separable, so users can
//!   restyle and extend components without forking the library.

pub use gpui;

/// Original OKLCH-based colour system (see module documentation).
pub mod colors;
/// UI components built on the design system (see module documentation).
pub mod components;
/// Semantic colour roles separated from the raw palette.
pub mod semantic;
/// Styling bridge from PlainUI tokens/themes onto GPUI `Styled` elements.
pub mod styling;
/// Theme engine: light/dark/system/custom themes, overrides, density.
pub mod theme;
/// Design tokens: spacing, typography, radii, shadows, motion, and more.
pub mod tokens;
