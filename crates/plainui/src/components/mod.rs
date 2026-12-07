//! PlainUI components, built on the Phase 1 design system (colours,
//! tokens, semantic roles, themes) and GPUI's native element/event
//! systems. Components are value-type GPUI elements: build them in
//! `render`, style them through variants/tokens/theme, and drive them
//! with closures or view listeners — raw GPUI remains accessible via
//! `crate::gpui` at every level.
//!
//! Layout/responsive/animation *engines* are deliberately not here yet
//! (deferred roadmap phases); components use GPUI's own layout and the
//! small set of GPUI-native animation mechanisms they need.

/// Button family (`Button`, `IconButton`, `ButtonGroup`, `SplitButton`,
/// `ToggleButton`).
pub mod button;
/// Rotating loading spinner (custom GPUI element).
pub mod spinner;

pub use button::{
    Button, ButtonGroup, ButtonSize, ButtonStyleOverride, ButtonVariant, ClickHandler, IconButton,
    SplitButton, ToggleButton, ToggleHandler,
};
pub use spinner::{Spinner, SpinnerElement};
