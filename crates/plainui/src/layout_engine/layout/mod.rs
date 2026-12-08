//! Layout primitives on GPUI's Flex/Grid (Taffy) layout: [`Flex`],
//! [`Grid`], [`Stack`]/[`HStack`]/[`VStack`], [`Center`], [`Spacer`],
//! [`Wrap`], [`Split`], [`Box`], and the theme/config-scoping
//! [`Container`].
//!
//! GPUI 0.2.2 exposes flex fully; grid shipped as counts only
//! upstream, so PlainUI's vendored GPUI carries a minimal patch
//! adding explicit track templates (`Style::grid_template_*`,
//! see `vendor/gpui/README-PLAINUI.md`) — [`Grid`] exposes
//! px/fr/percent/auto/min-content/max-content/minmax tracks,
//! repeats (count/auto-fit/auto-fill), implicit tracks, and
//! auto-flow on top of the existing count/placement APIs.
//!
//! Layout definitions are reusable const data ([`LayoutConfig`]),
//! the same definitions load from `plainui.toml` presets
//! (`[layouts.<name>]`), and every layout component accepts the
//! unified [`Style`] plus scoped theme/config overrides.
//!
//! Responsive behaviour is integrated: [`Flex`] accepts viewport
//! and container-query rules evaluated at layout time (see
//! [`crate::responsive`]).

use gpui::{Element, InteractiveElement, IntoElement, ParentElement, Refineable, Styled};

mod container;
mod flex;
mod grid;
mod intrinsic_inline;
mod positioned;
mod primitives;
mod stack_box;
pub use container::Container;
pub use flex::{Flex, FlexRule};
pub use grid::{
    Grid, GridAreaPlacement, GridConfig, GridFlow, GridRepeat, GridRule, GridTemplatePart,
    GridTrackSize, grid_area_bounds, validate_grid_areas,
};
pub use intrinsic_inline::{ComputedInline, Inline, InlinePiece, InlinePieceKind, Intrinsic};
pub(crate) use positioned::nearest_scroll_bounds;
pub use positioned::{Fixed, ScrollLinked, ScrollLinkedAxis, Sticky};
pub use primitives::{
    LayoutAlignContent, LayoutAlignItems, LayoutConfig, LayoutDirection, LayoutJustify,
    ScrollHandler,
};
pub use stack_box::{Box, Center, HStack, Spacer, Split, Stack, VStack, Wrap};
