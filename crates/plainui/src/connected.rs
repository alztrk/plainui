//! Connected-component geometry: one shared outer shape for
//! grouped segments (SplitButton, ButtonGroup, segmented/input
//! groups, attached controls).
//!
//! The defect this module exists to prevent: composing a joined
//! control from independently-styled rounded boxes. Rounded inner
//! corners show page background as notches at the junction, each
//! segment paints its own border (double seam), and negative-margin
//! hacks on wrapper divs leave the junction to chance. Instead,
//! every segment is styled from one [`ConnectedGeometry`]:
//!
//! - **Outer corners** keep the group radius; **inner (junction)
//!   corners are exactly zero** — the junction is square by
//!   construction on both axes.
//! - **Shared border**: consecutive segments overlap by exactly one
//!   border width (`-border_width` leading margin), so the two 1px
//!   borders coincide into a single seam at any DPI (overlap is in
//!   logical px, the unit borders are specified in). No gap, no
//!   double border, no uncontrolled overlap.
//! - Segments keep independent hover/active/focus/disabled state;
//!   only the geometry is shared.
//!
//! Orientation is explicit: horizontal groups square the
//! left/right inner corners and overlap on the left margin;
//! vertical groups square top/bottom and overlap on the top margin
//! (a horizontal-only implementation silently produces wrong
//! corners when a group is stacked vertically).

use gpui::{AbsoluteLength, Corners, Pixels, StyleRefinement, px};

/// Position of a segment inside its connected group.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum GroupPosition {
    /// The only segment (all corners rounded).
    #[default]
    Single,
    /// First segment (leading outer corners rounded).
    First,
    /// Middle segment (all junction corners square).
    Middle,
    /// Last segment (trailing outer corners rounded).
    Last,
}

impl GroupPosition {
    /// Position for child `index` of `count`.
    #[must_use]
    pub const fn for_index(index: usize, count: usize) -> GroupPosition {
        if count <= 1 {
            GroupPosition::Single
        } else if index == 0 {
            GroupPosition::First
        } else if index + 1 >= count {
            GroupPosition::Last
        } else {
            GroupPosition::Middle
        }
    }
}

/// Axis along which segments connect.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum GroupOrientation {
    /// Segments side by side (junction is a vertical seam).
    #[default]
    Horizontal,
    /// Segments stacked (junction is a horizontal seam).
    Vertical,
}

/// How adjacent segment borders compose at the junction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum GroupSeparator {
    /// Segments share one border: the trailing segment overlaps by
    /// exactly the border width, collapsing two borders into one
    /// controlled seam (default).
    #[default]
    SharedBorder,
    /// No overlap: each segment keeps its full border (seam reads
    /// as a double-weight divider). Use when a visible divider is
    /// the intent.
    None,
}

/// Shared outer geometry for one segment of a connected group.
/// Plain data (radius is normally a design-token value resolved by
/// the caller, so radius changes via tokens/TOML flow through).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConnectedGeometry {
    /// Outer corner radius (logical px).
    pub radius: Pixels,
    /// This segment's position in the group.
    pub position: GroupPosition,
    /// Connection axis.
    pub orientation: GroupOrientation,
    /// Segment border width (logical px); the shared-border
    /// overlap equals exactly this.
    pub border_width: Pixels,
    /// Junction border policy.
    pub separator: GroupSeparator,
}

impl ConnectedGeometry {
    /// Geometry for one segment.
    #[must_use]
    pub const fn new(
        radius: Pixels,
        position: GroupPosition,
        orientation: GroupOrientation,
    ) -> ConnectedGeometry {
        ConnectedGeometry {
            radius,
            position,
            orientation,
            border_width: px(1.0),
            separator: GroupSeparator::SharedBorder,
        }
    }

    /// Border width (logical px) for the shared-border overlap.
    #[must_use]
    pub const fn border_width(mut self, width: Pixels) -> ConnectedGeometry {
        self.border_width = width;
        self
    }

    /// Junction border policy.
    #[must_use]
    pub const fn separator(mut self, separator: GroupSeparator) -> ConnectedGeometry {
        self.separator = separator;
        self
    }

    /// Corner radii (top-left, top-right, bottom-right, bottom-left)
    /// for this segment: outer corners get `radius`, junction
    /// corners get exactly zero.
    #[must_use]
    pub fn corners(self) -> Corners<Pixels> {
        let r = self.radius;
        let z = px(0.0);
        let (tl, tr, br, bl) = match (self.orientation, self.position) {
            (_, GroupPosition::Single) => (r, r, r, r),
            (GroupOrientation::Horizontal, GroupPosition::First) => (r, z, z, r),
            (GroupOrientation::Horizontal, GroupPosition::Last) => (z, r, r, z),
            (GroupOrientation::Horizontal, GroupPosition::Middle) => (z, z, z, z),
            (GroupOrientation::Vertical, GroupPosition::First) => (r, r, z, z),
            (GroupOrientation::Vertical, GroupPosition::Last) => (z, z, r, r),
            (GroupOrientation::Vertical, GroupPosition::Middle) => (z, z, z, z),
        };
        Corners {
            top_left: tl,
            top_right: tr,
            bottom_right: br,
            bottom_left: bl,
        }
    }

    /// Leading margin (logical px, ≤ 0) that collapses the shared
    /// border: `-border_width` on the connection axis for
    /// `Middle`/`Last` under `SharedBorder`, else 0. Apply to
    /// `margin.left` (horizontal) or `margin.top` (vertical).
    #[must_use]
    pub fn leading_overlap(self) -> Pixels {
        if self.separator != GroupSeparator::SharedBorder {
            return px(0.0);
        }
        match self.position {
            GroupPosition::Middle | GroupPosition::Last => -self.border_width,
            GroupPosition::Single | GroupPosition::First => px(0.0),
        }
    }

    /// Whether this segment has a leading junction (preceded by
    /// another segment).
    #[must_use]
    pub const fn has_leading_junction(self) -> bool {
        matches!(self.position, GroupPosition::Middle | GroupPosition::Last)
    }

    /// Write this geometry into a GPUI style refinement: corner
    /// radii (absolute px) plus the leading shared-border margin.
    /// Call AFTER user styles are applied so junction integrity
    /// survives style/effect overrides.
    pub fn apply(self, style: &mut StyleRefinement) {
        let corners = self.corners();
        let to_abs = |v: Pixels| Some(AbsoluteLength::Pixels(v));
        style.corner_radii.top_left = to_abs(corners.top_left);
        style.corner_radii.top_right = to_abs(corners.top_right);
        style.corner_radii.bottom_right = to_abs(corners.bottom_right);
        style.corner_radii.bottom_left = to_abs(corners.bottom_left);
        if self.has_leading_junction() && self.separator == GroupSeparator::SharedBorder {
            let overlap = self.leading_overlap();
            match self.orientation {
                GroupOrientation::Horizontal => {
                    style.margin.left = Some(overlap.into());
                }
                GroupOrientation::Vertical => {
                    style.margin.top = Some(overlap.into());
                }
            }
        }
    }
}
