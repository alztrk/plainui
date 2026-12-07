//! # PlainUI
//!
//! PlainUI is a planned native UI library built on top of
//! [GPUI](https://gpui.rs), the GPU-accelerated UI framework developed
//! for the Zed editor.
//!
//! **Status: Phase 0 (Project Foundation).** This crate intentionally
//! exposes no components, styling, theming, animation, or layout APIs
//! yet. Phase 0 establishes the workspace, dependency pin, development
//! configuration, and documentation/architecture baseline described in
//! the repository (`ARCHITECTURE.md`, `ROADMAP.md`, and
//! `GPUI_CAPABILITIES.md`). Higher-level systems will be added phase by
//! phase, only once their GPUI foundations have been verified.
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
