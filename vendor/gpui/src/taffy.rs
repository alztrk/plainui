use crate::{
    AbsoluteLength, App, Bounds, DefiniteLength, Edges, ElementId, Length, Pixels, Point, Size,
    Style, Window, point, size,
};
use collections::{FxHashMap, FxHashSet};
use smallvec::SmallVec;
use stacksafe::{StackSafe, stacksafe};
use std::{fmt::Debug, ops::Range};
use taffy::{
    TaffyTree, TraversePartialTree as _,
    geometry::{Point as TaffyPoint, Rect as TaffyRect, Size as TaffySize},
    style::AvailableSpace as TaffyAvailableSpace,
    tree::NodeId,
};

type NodeMeasureFn = StackSafe<
    Box<
        dyn FnMut(
            Size<Option<Pixels>>,
            Size<AvailableSpace>,
            &mut Window,
            &mut App,
        ) -> Size<Pixels>,
    >,
>;

struct NodeContext {
    measure: NodeMeasureFn,
}

/// PlainUI patch: resolution context for viewport/container
/// relative units during style conversion. The layout pass is
/// depth-first on the main thread, so a thread-local stack is
/// exact: containers push their (previous-frame) size before
/// requesting child layouts and pop afterwards.
pub(crate) struct UnitContext {
    viewport: Size<Pixels>,
    containers: Vec<Size<Pixels>>,
}

thread_local! {
    static UNIT_CONTEXT: std::cell::RefCell<UnitContext> = std::cell::RefCell::new(UnitContext {
        viewport: Size::default(),
        containers: Vec::new(),
    });
}

pub(crate) fn set_unit_viewport(viewport: Size<Pixels>) {
    UNIT_CONTEXT.with(|ctx| ctx.borrow_mut().viewport = viewport);
}

pub fn push_container_context(size: Size<Pixels>) {
    UNIT_CONTEXT.with(|ctx| ctx.borrow_mut().containers.push(size));
}

pub fn pop_container_context() {
    UNIT_CONTEXT.with(|ctx| {
        ctx.borrow_mut().containers.pop();
    });
}

fn unit_viewport() -> Size<Pixels> {
    UNIT_CONTEXT.with(|ctx| ctx.borrow().viewport)
}

fn unit_container() -> Size<Pixels> {
    UNIT_CONTEXT.with(|ctx| {
        let ctx = ctx.borrow();
        ctx.containers.last().copied().unwrap_or(ctx.viewport)
    })
}

/// Unscaled px base for a viewport/container unit variant.
fn unit_base_px(length: &DefiniteLength) -> Option<f32> {
    let viewport = unit_viewport();
    let container = unit_container();
    let (fraction, base) = match length {
        DefiniteLength::ViewportWidth(f) => (*f, f32::from(viewport.width)),
        DefiniteLength::ViewportHeight(f) => (*f, f32::from(viewport.height)),
        DefiniteLength::ViewportMin(f) => (
            *f,
            f32::from(viewport.width).min(f32::from(viewport.height)),
        ),
        DefiniteLength::ViewportMax(f) => (
            *f,
            f32::from(viewport.width).max(f32::from(viewport.height)),
        ),
        DefiniteLength::ContainerWidth(f) => (*f, f32::from(container.width)),
        DefiniteLength::ContainerHeight(f) => (*f, f32::from(container.height)),
        DefiniteLength::ContainerMin(f) => (
            *f,
            f32::from(container.width).min(f32::from(container.height)),
        ),
        DefiniteLength::ContainerMax(f) => (
            *f,
            f32::from(container.width).max(f32::from(container.height)),
        ),
        DefiniteLength::ContainerInline(f) => (*f, f32::from(container.width)),
        DefiniteLength::ContainerBlock(f) => (*f, f32::from(container.height)),
        _ => return None,
    };
    Some(fraction * base)
}

/// PlainUI patch: intrinsic sizing mode for one axis (limit is
/// in scaled layout units).
#[derive(Clone, Copy, Debug)]
enum IntrinsicAxis {
    MinContent,
    MaxContent,
    FitContent(f32),
}

fn intrinsic_axis(
    length: &Length,
    rem_size: Pixels,
    scale_factor: f32,
) -> Option<IntrinsicAxis> {
    match length {
        Length::MinContent => Some(IntrinsicAxis::MinContent),
        Length::MaxContent => Some(IntrinsicAxis::MaxContent),
        Length::FitContent(limit) => {
            let logical = match limit {
                DefiniteLength::Absolute(abs) => f32::from(abs.to_pixels(rem_size)),
                _ => unit_base_px(limit)?,
            };
            Some(IntrinsicAxis::FitContent(logical * scale_factor))
        }
        _ => None,
    }
}

pub struct TaffyLayoutEngine {
    taffy: TaffyTree<NodeContext>,
    absolute_layout_bounds: FxHashMap<LayoutId, Bounds<Pixels>>,
    computed_layouts: FxHashSet<LayoutId>,
    /// PlainUI patch: stacking level per layout node.
    z_indices: FxHashMap<LayoutId, i32>,
    /// PlainUI patch: intrinsic sizing modes per layout node.
    intrinsic_modes: FxHashMap<LayoutId, (Option<IntrinsicAxis>, Option<IntrinsicAxis>)>,
    in_intrinsic_pass: bool,
    /// PlainUI patch: element-id path -> layout node (for
    /// parent-bounds queries during prepaint).
    element_layouts: FxHashMap<Vec<ElementId>, LayoutId>,
}

const EXPECT_MESSAGE: &str = "we should avoid taffy layout errors by construction if possible";

impl TaffyLayoutEngine {
    pub fn new() -> Self {
        let mut taffy = TaffyTree::new();
        taffy.enable_rounding();
        TaffyLayoutEngine {
            taffy,
            absolute_layout_bounds: FxHashMap::default(),
            computed_layouts: FxHashSet::default(),
            z_indices: FxHashMap::default(),
            intrinsic_modes: FxHashMap::default(),
            in_intrinsic_pass: false,
            element_layouts: FxHashMap::default(),
        }
    }

    pub fn clear(&mut self) {
        self.taffy.clear();
        self.absolute_layout_bounds.clear();
        self.computed_layouts.clear();
        self.z_indices.clear();
        self.intrinsic_modes.clear();
        self.in_intrinsic_pass = false;
        self.element_layouts.clear();
    }

    /// PlainUI patch: record the layout node for an element path.
    pub fn record_element_layout(&mut self, path: Vec<ElementId>, layout_id: LayoutId) {
        self.element_layouts.insert(path, layout_id);
    }

    /// PlainUI patch: layout node for an element path, if any.
    pub fn element_layout(&self, path: &[ElementId]) -> Option<LayoutId> {
        self.element_layouts.get(path).copied()
    }

    /// PlainUI patch: stacking level recorded for a layout node
    /// (0 = auto).
    pub fn z_index(&self, layout_id: LayoutId) -> i32 {
        self.z_indices.get(&layout_id).copied().unwrap_or(0)
    }

    pub fn request_layout(
        &mut self,
        style: Style,
        rem_size: Pixels,
        scale_factor: f32,
        children: &[LayoutId],
        viewport: Size<Pixels>,
    ) -> LayoutId {
        set_unit_viewport(viewport);
        let z_index = style.z_index;
        let taffy_style = style.to_taffy(rem_size, scale_factor);

        let layout_id = if children.is_empty() {
            self.taffy
                .new_leaf(taffy_style)
                .expect(EXPECT_MESSAGE)
                .into()
        } else {
            self.taffy
                // This is safe because LayoutId is repr(transparent) to taffy::tree::NodeId.
                .new_with_children(taffy_style, LayoutId::to_taffy_slice(children))
                .expect(EXPECT_MESSAGE)
                .into()
        };
        if let Some(z) = z_index {
            self.z_indices.insert(layout_id, z);
        }
        let width_mode = intrinsic_axis(&style.size.width, rem_size, scale_factor);
        let height_mode = intrinsic_axis(&style.size.height, rem_size, scale_factor);
        if width_mode.is_some() || height_mode.is_some() {
            self.intrinsic_modes.insert(layout_id, (width_mode, height_mode));
        }
        layout_id
    }

    pub fn request_measured_layout(
        &mut self,
        style: Style,
        rem_size: Pixels,
        scale_factor: f32,
        measure: impl FnMut(
            Size<Option<Pixels>>,
            Size<AvailableSpace>,
            &mut Window,
            &mut App,
        ) -> Size<Pixels>
        + 'static,
        viewport: Size<Pixels>,
    ) -> LayoutId {
        set_unit_viewport(viewport);
        let z_index = style.z_index;
        let taffy_style = style.to_taffy(rem_size, scale_factor);

        let layout_id = self
            .taffy
            .new_leaf_with_context(
                taffy_style,
                NodeContext {
                    measure: StackSafe::new(Box::new(measure)),
                },
            )
            .expect(EXPECT_MESSAGE)
            .into();
        if let Some(z) = z_index {
            self.z_indices.insert(layout_id, z);
        }
        let width_mode = intrinsic_axis(&style.size.width, rem_size, scale_factor);
        let height_mode = intrinsic_axis(&style.size.height, rem_size, scale_factor);
        if width_mode.is_some() || height_mode.is_some() {
            self.intrinsic_modes.insert(layout_id, (width_mode, height_mode));
        }
        layout_id
    }

    // Used to understand performance
    #[allow(dead_code)]
    fn count_all_children(&self, parent: LayoutId) -> anyhow::Result<u32> {
        let mut count = 0;

        for child in self.taffy.children(parent.0)? {
            // Count this child.
            count += 1;

            // Count all of this child's children.
            count += self.count_all_children(LayoutId(child))?
        }

        Ok(count)
    }

    // Used to understand performance
    #[allow(dead_code)]
    fn max_depth(&self, depth: u32, parent: LayoutId) -> anyhow::Result<u32> {
        println!(
            "{parent:?} at depth {depth} has {} children",
            self.taffy.child_count(parent.0)
        );

        let mut max_child_depth = 0;

        for child in self.taffy.children(parent.0)? {
            max_child_depth = std::cmp::max(max_child_depth, self.max_depth(0, LayoutId(child))?);
        }

        Ok(depth + 1 + max_child_depth)
    }

    // Used to understand performance
    #[allow(dead_code)]
    fn get_edges(&self, parent: LayoutId) -> anyhow::Result<Vec<(LayoutId, LayoutId)>> {
        let mut edges = Vec::new();

        for child in self.taffy.children(parent.0)? {
            edges.push((parent, LayoutId(child)));

            edges.extend(self.get_edges(LayoutId(child))?);
        }

        Ok(edges)
    }

    #[stacksafe]
    pub fn compute_layout(
        &mut self,
        id: LayoutId,
        available_space: Size<AvailableSpace>,
        window: &mut Window,
        cx: &mut App,
    ) {
        // Leaving this here until we have a better instrumentation approach.
        // println!("Laying out {} children", self.count_all_children(id)?);
        // println!("Max layout depth: {}", self.max_depth(0, id)?);

        // Output the edges (branches) of the tree in Mermaid format for visualization.
        // println!("Edges:");
        // for (a, b) in self.get_edges(id)? {
        //     println!("N{} --> N{}", u64::from(a), u64::from(b));
        // }
        //

        if !self.computed_layouts.insert(id) {
            let mut stack = SmallVec::<[LayoutId; 64]>::new();
            stack.push(id);
            while let Some(id) = stack.pop() {
                self.absolute_layout_bounds.remove(&id);
                stack.extend(
                    self.taffy
                        .children(id.into())
                        .expect(EXPECT_MESSAGE)
                        .into_iter()
                        .map(Into::into),
                );
            }
        }

        let scale_factor = window.scale_factor();

        let transform = |v: AvailableSpace| match v {
            AvailableSpace::Definite(pixels) => {
                AvailableSpace::Definite(Pixels(pixels.0 * scale_factor))
            }
            AvailableSpace::MinContent => AvailableSpace::MinContent,
            AvailableSpace::MaxContent => AvailableSpace::MaxContent,
        };
        let available_space = size(
            transform(available_space.width),
            transform(available_space.height),
        );

        self.taffy
            .compute_layout_with_measure(
                id.into(),
                available_space.into(),
                |known_dimensions, available_space, _id, node_context, _style| {
                    let Some(node_context) = node_context else {
                        return taffy::geometry::Size::default();
                    };

                    let known_dimensions = Size {
                        width: known_dimensions.width.map(|e| Pixels(e / scale_factor)),
                        height: known_dimensions.height.map(|e| Pixels(e / scale_factor)),
                    };

                    let available_space: Size<AvailableSpace> = available_space.into();
                    let untransform = |ev: AvailableSpace| match ev {
                        AvailableSpace::Definite(pixels) => {
                            AvailableSpace::Definite(Pixels(pixels.0 / scale_factor))
                        }
                        AvailableSpace::MinContent => AvailableSpace::MinContent,
                        AvailableSpace::MaxContent => AvailableSpace::MaxContent,
                    };
                    let available_space = size(
                        untransform(available_space.width),
                        untransform(available_space.height),
                    );

                    let a: Size<Pixels> =
                        (node_context.measure)(known_dimensions, available_space, window, cx);
                    size(a.width.0 * scale_factor, a.height.0 * scale_factor).into()
                },
            )
            .expect(EXPECT_MESSAGE);

        // PlainUI patch: intrinsic sizing post-pass. Taffy 0.9
        // `Dimension` has no min/max/fit-content keywords, so
        // intrinsic sizes are resolved here: measure each flagged
        // subtree under its intrinsic available space, pin the
        // measured size into its style, then recompute the root
        // once. Only runs when intrinsic sizes are actually used.
        if !self.in_intrinsic_pass && !self.intrinsic_modes.is_empty() {
            self.intrinsic_pass(id, available_space, window, cx);
        }
    }

    fn intrinsic_pass(
        &mut self,
        root: LayoutId,
        available_space: Size<AvailableSpace>,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.in_intrinsic_pass = true;
        let mut nodes: Vec<LayoutId> = Vec::new();
        let mut stack = vec![root];
        while let Some(node) = stack.pop() {
            if self.intrinsic_modes.contains_key(&node) {
                nodes.push(node);
            }
            if let Ok(children) = self.taffy.children(node.into()) {
                stack.extend(children.into_iter().map(LayoutId::from));
            }
        }
        let depth_of = |engine: &Self, mut node: LayoutId| -> usize {
            let mut depth = 0;
            while let Some(parent) = engine.taffy.parent(node.into()) {
                depth += 1;
                node = parent.into();
            }
            depth
        };
        nodes.sort_by_key(|node| std::cmp::Reverse(depth_of(self, *node)));
        let scale_factor = window.scale_factor();
        for node in nodes {
            let Some((width_mode, height_mode)) = self.intrinsic_modes.get(&node).copied()
            else {
                continue;
            };
            let current = self.taffy.layout(node.into()).expect(EXPECT_MESSAGE).size;
            let to_available = |mode: Option<IntrinsicAxis>, current_scaled: f32| {
                match mode {
                    Some(IntrinsicAxis::MinContent) => AvailableSpace::MinContent,
                    Some(IntrinsicAxis::MaxContent) => AvailableSpace::MaxContent,
                    Some(IntrinsicAxis::FitContent(limit)) => {
                        AvailableSpace::Definite(Pixels(limit / scale_factor))
                    }
                    None => AvailableSpace::Definite(Pixels(current_scaled / scale_factor)),
                }
            };
            let available = Size {
                width: to_available(width_mode, current.width),
                height: to_available(height_mode, current.height),
            };
            self.compute_layout(node, available, window, cx);
            let measured = self.taffy.layout(node.into()).expect(EXPECT_MESSAGE).size;
            if let Ok(mut style) = self.taffy.style(node.into()).cloned() {
                if width_mode.is_some() {
                    style.size.width = taffy::style::Dimension::length(measured.width);
                }
                if height_mode.is_some() {
                    style.size.height = taffy::style::Dimension::length(measured.height);
                }
                let _ = self.taffy.set_style(node.into(), style);
            }
        }
        self.compute_layout(root, available_space, window, cx);
        self.absolute_layout_bounds.clear();
        self.in_intrinsic_pass = false;
    }

    pub fn layout_bounds(&mut self, id: LayoutId, scale_factor: f32) -> Bounds<Pixels> {
        if let Some(layout) = self.absolute_layout_bounds.get(&id).cloned() {
            return layout;
        }

        let layout = self.taffy.layout(id.into()).expect(EXPECT_MESSAGE);
        let mut bounds = Bounds {
            origin: point(
                Pixels(layout.location.x / scale_factor),
                Pixels(layout.location.y / scale_factor),
            ),
            size: size(
                Pixels(layout.size.width / scale_factor),
                Pixels(layout.size.height / scale_factor),
            ),
        };

        if let Some(parent_id) = self.taffy.parent(id.0) {
            let parent_bounds = self.layout_bounds(parent_id.into(), scale_factor);
            bounds.origin += parent_bounds.origin;
        }
        self.absolute_layout_bounds.insert(id, bounds);

        bounds
    }
}

/// A unique identifier for a layout node, generated when requesting a layout from Taffy
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
#[repr(transparent)]
pub struct LayoutId(NodeId);

impl LayoutId {
    fn to_taffy_slice(node_ids: &[Self]) -> &[taffy::NodeId] {
        // SAFETY: LayoutId is repr(transparent) to taffy::tree::NodeId.
        unsafe { std::mem::transmute::<&[LayoutId], &[taffy::NodeId]>(node_ids) }
    }
}

impl std::hash::Hash for LayoutId {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        u64::from(self.0).hash(state);
    }
}

impl From<NodeId> for LayoutId {
    fn from(node_id: NodeId) -> Self {
        Self(node_id)
    }
}

impl From<LayoutId> for NodeId {
    fn from(layout_id: LayoutId) -> NodeId {
        layout_id.0
    }
}

trait ToTaffy<Output> {
    fn to_taffy(&self, rem_size: Pixels, scale_factor: f32) -> Output;
}

impl ToTaffy<taffy::style::Style> for Style {
    fn to_taffy(&self, rem_size: Pixels, scale_factor: f32) -> taffy::style::Style {
        use taffy::prelude::{
            FromFr, FromLength, FromPercent, TaffyAuto, TaffyFitContent, TaffyMaxContent,
            TaffyMinContent,
        };
        use taffy::style_helpers::{fr, length, minmax, repeat};

        fn to_grid_line(
            placement: &Range<crate::GridPlacement>,
        ) -> taffy::Line<taffy::GridPlacement> {
            taffy::Line {
                start: placement.start.into(),
                end: placement.end.into(),
            }
        }

        fn to_grid_repeat<T: taffy::style::CheapCloneStr>(
            unit: &Option<u16>,
        ) -> Vec<taffy::GridTemplateComponent<T>> {
            // grid-template-columns: repeat(<number>, minmax(0, 1fr));
            unit.map(|count| vec![repeat(count, vec![minmax(length(0.0), fr(1.0))])])
                .unwrap_or_default()
        }

        // PlainUI patch: explicit track templates (take precedence
        // over the count repeat above when non-empty).
        fn to_track_sizing(
            track: &crate::GridTrackSizingFunction,
            rem_size: Pixels,
            scale_factor: f32,
        ) -> taffy::style::TrackSizingFunction {
            use taffy::style::LengthPercentage;
            let scaled = |px: Pixels| AbsoluteLength::Pixels(px).to_taffy(rem_size, scale_factor);
            match track {
                crate::GridTrackSizingFunction::Length(px) => taffy::style::TrackSizingFunction {
                    min: taffy::style::MinTrackSizingFunction::from_length(scaled(*px)),
                    max: taffy::style::MaxTrackSizingFunction::from_length(scaled(*px)),
                },
                crate::GridTrackSizingFunction::Percent(fraction) => {
                    taffy::style::TrackSizingFunction {
                        min: taffy::style::MinTrackSizingFunction::from_percent(*fraction),
                        max: taffy::style::MaxTrackSizingFunction::from_percent(*fraction),
                    }
                }
                crate::GridTrackSizingFunction::Fr(flex) => taffy::style::TrackSizingFunction {
                    min: taffy::style::MinTrackSizingFunction::AUTO,
                    max: taffy::style::MaxTrackSizingFunction::from_fr(*flex),
                },
                crate::GridTrackSizingFunction::Auto => taffy::style::TrackSizingFunction {
                    min: taffy::style::MinTrackSizingFunction::AUTO,
                    max: taffy::style::MaxTrackSizingFunction::AUTO,
                },
                crate::GridTrackSizingFunction::MinContent => taffy::style::TrackSizingFunction {
                    min: taffy::style::MinTrackSizingFunction::MIN_CONTENT,
                    max: taffy::style::MaxTrackSizingFunction::MIN_CONTENT,
                },
                crate::GridTrackSizingFunction::MaxContent => taffy::style::TrackSizingFunction {
                    min: taffy::style::MinTrackSizingFunction::MAX_CONTENT,
                    max: taffy::style::MaxTrackSizingFunction::MAX_CONTENT,
                },
                crate::GridTrackSizingFunction::FitContent(px) => {
                    taffy::style::TrackSizingFunction {
                        min: taffy::style::MinTrackSizingFunction::AUTO,
                        max: taffy::style::MaxTrackSizingFunction::fit_content(
                            LengthPercentage::length(scaled(*px)),
                        ),
                    }
                }
                crate::GridTrackSizingFunction::MinMax(min, max) => {
                    let min_fn = to_track_sizing(min, rem_size, scale_factor);
                    let max_fn = to_track_sizing(max, rem_size, scale_factor);
                    taffy::style::TrackSizingFunction {
                        min: min_fn.min_sizing_function(),
                        max: max_fn.max_sizing_function(),
                    }
                }
            }
        }

        fn to_grid_template<S: taffy::style::CheapCloneStr>(
            template: &[crate::GridTemplateComponent],
            rem_size: Pixels,
            scale_factor: f32,
        ) -> Vec<taffy::GridTemplateComponent<S>> {
            template
                .iter()
                .map(|component| match component {
                    crate::GridTemplateComponent::Single(track) => {
                        taffy::GridTemplateComponent::Single(to_track_sizing(
                            track,
                            rem_size,
                            scale_factor,
                        ))
                    }
                    crate::GridTemplateComponent::Repeat(count, tracks) => {
                        let repetition_count = match count {
                            crate::GridRepeatCount::Count(n) => {
                                taffy::style::RepetitionCount::Count(*n)
                            }
                            crate::GridRepeatCount::AutoFill => {
                                taffy::style::RepetitionCount::AutoFill
                            }
                            crate::GridRepeatCount::AutoFit => {
                                taffy::style::RepetitionCount::AutoFit
                            }
                        };
                        taffy::GridTemplateComponent::Repeat(taffy::style::GridTemplateRepetition {
                            count: repetition_count,
                            tracks: tracks
                                .iter()
                                .map(|track| to_track_sizing(track, rem_size, scale_factor))
                                .collect(),
                            line_names: Vec::new(),
                        })
                    }
                })
                .collect()
        }

        fn to_auto_tracks(
            tracks: &[crate::GridTrackSizingFunction],
            rem_size: Pixels,
            scale_factor: f32,
        ) -> Vec<taffy::style::TrackSizingFunction> {
            tracks
                .iter()
                .map(|track| to_track_sizing(track, rem_size, scale_factor))
                .collect()
        }

        // PlainUI patch: RTL grid — reverse column tracks so
        // explicit placements, named areas (translated to lines),
        // spans, and auto placement all mirror through the same
        // Taffy algorithm (no post-layout mutation).
        let mut grid_template_columns = if self.grid_template_columns.is_empty() {
            to_grid_repeat(&self.grid_cols)
        } else {
            to_grid_template(&self.grid_template_columns, rem_size, scale_factor)
        };
        if self.grid_rtl {
            grid_template_columns.reverse();
            for component in grid_template_columns.iter_mut() {
                if let taffy::GridTemplateComponent::Repeat(repetition) = component {
                    repetition.tracks.reverse();
                }
            }
        }

        taffy::style::Style {
            display: self.display.into(),
            overflow: self.overflow.into(),
            scrollbar_width: self.scrollbar_width.to_taffy(rem_size, scale_factor),
            position: self.position.into(),
            inset: self.inset.to_taffy(rem_size, scale_factor),
            size: self.size.to_taffy(rem_size, scale_factor),
            min_size: self.min_size.to_taffy(rem_size, scale_factor),
            max_size: self.max_size.to_taffy(rem_size, scale_factor),
            aspect_ratio: self.aspect_ratio,
            margin: self.margin.to_taffy(rem_size, scale_factor),
            padding: self.padding.to_taffy(rem_size, scale_factor),
            border: self.border_widths.to_taffy(rem_size, scale_factor),
            align_items: self.align_items.map(|x| x.into()),
            align_self: self.align_self.map(|x| x.into()),
            align_content: self.align_content.map(|x| x.into()),
            justify_content: self.justify_content.map(|x| x.into()),
            // PlainUI patch: grid item inline alignment.
            justify_items: self.justify_items.map(|x| x.into()),
            justify_self: self.justify_self.map(|x| x.into()),
            gap: self.gap.to_taffy(rem_size, scale_factor),
            flex_direction: self.flex_direction.into(),
            flex_wrap: self.flex_wrap.into(),
            flex_basis: self.flex_basis.to_taffy(rem_size, scale_factor),
            flex_grow: self.flex_grow,
            flex_shrink: self.flex_shrink,
            grid_template_rows: if self.grid_template_rows.is_empty() {
                to_grid_repeat(&self.grid_rows)
            } else {
                to_grid_template(&self.grid_template_rows, rem_size, scale_factor)
            },
            grid_template_columns,
            grid_auto_rows: to_auto_tracks(&self.grid_auto_rows, rem_size, scale_factor),
            grid_auto_columns: to_auto_tracks(&self.grid_auto_columns, rem_size, scale_factor),
            grid_auto_flow: match self.grid_auto_flow {
                crate::GridAutoFlow::Row => taffy::style::GridAutoFlow::Row,
                crate::GridAutoFlow::Column => taffy::style::GridAutoFlow::Column,
                crate::GridAutoFlow::RowDense => taffy::style::GridAutoFlow::RowDense,
                crate::GridAutoFlow::ColumnDense => taffy::style::GridAutoFlow::ColumnDense,
            },
            grid_row: self
                .grid_location
                .as_ref()
                .map(|location| to_grid_line(&location.row))
                .unwrap_or_default(),
            grid_column: self
                .grid_location
                .as_ref()
                .map(|location| to_grid_line(&location.column))
                .unwrap_or_default(),
            ..Default::default()
        }
    }
}

impl ToTaffy<f32> for AbsoluteLength {
    fn to_taffy(&self, rem_size: Pixels, scale_factor: f32) -> f32 {
        match self {
            AbsoluteLength::Pixels(pixels) => {
                let pixels: f32 = pixels.into();
                pixels * scale_factor
            }
            AbsoluteLength::Rems(rems) => {
                let pixels: f32 = (*rems * rem_size).into();
                pixels * scale_factor
            }
        }
    }
}

impl ToTaffy<taffy::style::LengthPercentageAuto> for Length {
    fn to_taffy(
        &self,
        rem_size: Pixels,
        scale_factor: f32,
    ) -> taffy::prelude::LengthPercentageAuto {
        match self {
            Length::Definite(length) => length.to_taffy(rem_size, scale_factor),
            // PlainUI patch: Taffy 0.9 has no intrinsic keywords
            // here; the layout engine re-measures intrinsic sizes
            // after compute (see `compute_layout` post-pass).
            Length::Auto | Length::MinContent | Length::MaxContent | Length::FitContent(_) => {
                taffy::prelude::LengthPercentageAuto::auto()
            }
        }
    }
}

impl ToTaffy<taffy::style::Dimension> for Length {
    fn to_taffy(&self, rem_size: Pixels, scale_factor: f32) -> taffy::prelude::Dimension {
        match self {
            Length::Definite(length) => length.to_taffy(rem_size, scale_factor),
            // PlainUI patch: intrinsic keywords start as auto and
            // are resolved by the engine post-pass.
            Length::Auto | Length::MinContent | Length::MaxContent | Length::FitContent(_) => {
                taffy::prelude::Dimension::auto()
            }
        }
    }
}

impl ToTaffy<taffy::style::LengthPercentage> for DefiniteLength {
    fn to_taffy(&self, rem_size: Pixels, scale_factor: f32) -> taffy::style::LengthPercentage {
        // PlainUI patch: viewport/container units resolve to px.
        if let Some(px) = unit_base_px(self) {
            return taffy::style::LengthPercentage::length(px * scale_factor);
        }
        match self {
            DefiniteLength::Absolute(length) => match length {
                AbsoluteLength::Pixels(pixels) => {
                    let pixels: f32 = pixels.into();
                    taffy::style::LengthPercentage::length(pixels * scale_factor)
                }
                AbsoluteLength::Rems(rems) => {
                    let pixels: f32 = (*rems * rem_size).into();
                    taffy::style::LengthPercentage::length(pixels * scale_factor)
                }
            },
            DefiniteLength::Fraction(fraction) => {
                taffy::style::LengthPercentage::percent(*fraction)
            }
            _ => unreachable!("viewport/container units handled by unit_base_px above"),
        }
    }
}

impl ToTaffy<taffy::style::LengthPercentageAuto> for DefiniteLength {
    fn to_taffy(&self, rem_size: Pixels, scale_factor: f32) -> taffy::style::LengthPercentageAuto {
        // PlainUI patch: viewport/container units resolve to px.
        if let Some(px) = unit_base_px(self) {
            return taffy::style::LengthPercentageAuto::length(px * scale_factor);
        }
        match self {
            DefiniteLength::Absolute(length) => match length {
                AbsoluteLength::Pixels(pixels) => {
                    let pixels: f32 = pixels.into();
                    taffy::style::LengthPercentageAuto::length(pixels * scale_factor)
                }
                AbsoluteLength::Rems(rems) => {
                    let pixels: f32 = (*rems * rem_size).into();
                    taffy::style::LengthPercentageAuto::length(pixels * scale_factor)
                }
            },
            DefiniteLength::Fraction(fraction) => {
                taffy::style::LengthPercentageAuto::percent(*fraction)
            }
            _ => unreachable!("viewport/container units handled by unit_base_px above"),
        }
    }
}

impl ToTaffy<taffy::style::Dimension> for DefiniteLength {
    fn to_taffy(&self, rem_size: Pixels, scale_factor: f32) -> taffy::style::Dimension {
        // PlainUI patch: viewport/container units resolve to px.
        if let Some(px) = unit_base_px(self) {
            return taffy::style::Dimension::length(px * scale_factor);
        }
        match self {
            DefiniteLength::Absolute(length) => match length {
                AbsoluteLength::Pixels(pixels) => {
                    let pixels: f32 = pixels.into();
                    taffy::style::Dimension::length(pixels * scale_factor)
                }
                AbsoluteLength::Rems(rems) => {
                    taffy::style::Dimension::length((*rems * rem_size * scale_factor).into())
                }
            },
            DefiniteLength::Fraction(fraction) => taffy::style::Dimension::percent(*fraction),
            _ => unreachable!("viewport/container units handled by unit_base_px above"),
        }
    }
}

impl ToTaffy<taffy::style::LengthPercentage> for AbsoluteLength {
    fn to_taffy(&self, rem_size: Pixels, scale_factor: f32) -> taffy::style::LengthPercentage {
        match self {
            AbsoluteLength::Pixels(pixels) => {
                let pixels: f32 = pixels.into();
                taffy::style::LengthPercentage::length(pixels * scale_factor)
            }
            AbsoluteLength::Rems(rems) => {
                let pixels: f32 = (*rems * rem_size).into();
                taffy::style::LengthPercentage::length(pixels * scale_factor)
            }
        }
    }
}

impl<T, T2> From<TaffyPoint<T>> for Point<T2>
where
    T: Into<T2>,
    T2: Clone + Debug + Default + PartialEq,
{
    fn from(point: TaffyPoint<T>) -> Point<T2> {
        Point {
            x: point.x.into(),
            y: point.y.into(),
        }
    }
}

impl<T, T2> From<Point<T>> for TaffyPoint<T2>
where
    T: Into<T2> + Clone + Debug + Default + PartialEq,
{
    fn from(val: Point<T>) -> Self {
        TaffyPoint {
            x: val.x.into(),
            y: val.y.into(),
        }
    }
}

impl<T, U> ToTaffy<TaffySize<U>> for Size<T>
where
    T: ToTaffy<U> + Clone + Debug + Default + PartialEq,
{
    fn to_taffy(&self, rem_size: Pixels, scale_factor: f32) -> TaffySize<U> {
        TaffySize {
            width: self.width.to_taffy(rem_size, scale_factor),
            height: self.height.to_taffy(rem_size, scale_factor),
        }
    }
}

impl<T, U> ToTaffy<TaffyRect<U>> for Edges<T>
where
    T: ToTaffy<U> + Clone + Debug + Default + PartialEq,
{
    fn to_taffy(&self, rem_size: Pixels, scale_factor: f32) -> TaffyRect<U> {
        TaffyRect {
            top: self.top.to_taffy(rem_size, scale_factor),
            right: self.right.to_taffy(rem_size, scale_factor),
            bottom: self.bottom.to_taffy(rem_size, scale_factor),
            left: self.left.to_taffy(rem_size, scale_factor),
        }
    }
}

impl<T, U> From<TaffySize<T>> for Size<U>
where
    T: Into<U>,
    U: Clone + Debug + Default + PartialEq,
{
    fn from(taffy_size: TaffySize<T>) -> Self {
        Size {
            width: taffy_size.width.into(),
            height: taffy_size.height.into(),
        }
    }
}

impl<T, U> From<Size<T>> for TaffySize<U>
where
    T: Into<U> + Clone + Debug + Default + PartialEq,
{
    fn from(size: Size<T>) -> Self {
        TaffySize {
            width: size.width.into(),
            height: size.height.into(),
        }
    }
}

/// The space available for an element to be laid out in
#[derive(Copy, Clone, Default, Debug, Eq, PartialEq)]
pub enum AvailableSpace {
    /// The amount of space available is the specified number of pixels
    Definite(Pixels),
    /// The amount of space available is indefinite and the node should be laid out under a min-content constraint
    #[default]
    MinContent,
    /// The amount of space available is indefinite and the node should be laid out under a max-content constraint
    MaxContent,
}

impl AvailableSpace {
    /// Returns a `Size` with both width and height set to `AvailableSpace::MinContent`.
    ///
    /// This function is useful when you want to create a `Size` with the minimum content constraints
    /// for both dimensions.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui::AvailableSpace;
    /// let min_content_size = AvailableSpace::min_size();
    /// assert_eq!(min_content_size.width, AvailableSpace::MinContent);
    /// assert_eq!(min_content_size.height, AvailableSpace::MinContent);
    /// ```
    pub const fn min_size() -> Size<Self> {
        Size {
            width: Self::MinContent,
            height: Self::MinContent,
        }
    }
}

impl From<AvailableSpace> for TaffyAvailableSpace {
    fn from(space: AvailableSpace) -> TaffyAvailableSpace {
        match space {
            AvailableSpace::Definite(Pixels(value)) => TaffyAvailableSpace::Definite(value),
            AvailableSpace::MinContent => TaffyAvailableSpace::MinContent,
            AvailableSpace::MaxContent => TaffyAvailableSpace::MaxContent,
        }
    }
}

impl From<TaffyAvailableSpace> for AvailableSpace {
    fn from(space: TaffyAvailableSpace) -> AvailableSpace {
        match space {
            TaffyAvailableSpace::Definite(value) => AvailableSpace::Definite(Pixels(value)),
            TaffyAvailableSpace::MinContent => AvailableSpace::MinContent,
            TaffyAvailableSpace::MaxContent => AvailableSpace::MaxContent,
        }
    }
}

impl From<Pixels> for AvailableSpace {
    fn from(pixels: Pixels) -> Self {
        AvailableSpace::Definite(pixels)
    }
}

impl From<Size<Pixels>> for Size<AvailableSpace> {
    fn from(size: Size<Pixels>) -> Self {
        Size {
            width: AvailableSpace::Definite(size.width),
            height: AvailableSpace::Definite(size.height),
        }
    }
}
