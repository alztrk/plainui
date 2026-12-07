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
/// Checkbox (controlled + state helper).
pub mod checkbox;
/// Form label.
pub mod label;
/// Radio button and group.
pub mod radio;
/// Controlled select dropdown.
pub mod select;
/// Read-only selectable text entity.
pub mod selectable_text;
/// Draggable slider.
pub mod slider;
/// Rotating loading spinner (custom GPUI element).
pub mod spinner;
/// Toggle switch.
pub mod switch;
/// Editable text input / textarea entity with IME, selection, clipboard.
pub mod text_input;

pub use button::{
    Button, ButtonGroup, ButtonSize, ButtonStyleOverride, ButtonVariant, ClickHandler, IconButton,
    SplitButton, ToggleButton, ToggleHandler,
};
pub use checkbox::{Checkbox, CheckboxState};
pub use label::Label;
pub use radio::{RadioButton, RadioGroup};
pub use select::Select;
pub use selectable_text::SelectableTextState;
pub use slider::Slider;
pub use spinner::{Spinner, SpinnerElement};
pub use switch::Switch;
pub use text_input::{
    Input, TextInputState, Textarea, ValidationState, bind_keys as bind_text_input_keys,
};
