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
/// Form label.
pub mod label;
/// Read-only selectable text entity.
pub mod selectable_text;
/// Rotating loading spinner (custom GPUI element).
pub mod spinner;
/// Editable text input / textarea entity with IME, selection, clipboard.
pub mod text_input;

pub use button::{
    Button, ButtonGroup, ButtonSize, ButtonStyleOverride, ButtonVariant, ClickHandler, IconButton,
    SplitButton, ToggleButton, ToggleHandler,
};
pub use label::Label;
pub use selectable_text::SelectableTextState;
pub use spinner::{Spinner, SpinnerElement};
pub use text_input::{
    Input, TextInputState, Textarea, ValidationState, bind_keys as bind_text_input_keys,
};
