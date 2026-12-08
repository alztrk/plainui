# CSS & Utility Coverage (pinned GPUI 0.2.2)

Honest capability matrix for PlainUI's typed utility/style surface.
PlainUI is a native Rust API — there is no CSS parser, no class-name
compatibility layer, and no runtime stylesheet. "Utility" means a
type-safe builder on [`Style`](crates/plainui/src/style.rs) or a
layout primitive in [`layout`](crates/plainui/src/layout.rs).

Status words: **supported** = implemented on pinned GPUI 0.2.2 and
compile-verified (runtime behaviour is owner-verified in the
showcase); **PlainUI-level** = emulated in PlainUI where GPUI lacks
the property; **not available** = GPUI 0.2.2 has no such property
and PlainUI does not fake it.

## Sizing & box model

| Capability | Status | API |
| --- | --- | --- |
| width / height / min / max (px) | supported | `Style::w/h/min_w/…` |
| percent of parent | supported | `w_percent`, `w_length(StyleLength::Percent(..))`, TOML `"50%"` |
| rem lengths | supported (GPUI `AbsoluteLength::Rems`) | `w_rem`, `StyleLength::Rems`, TOML `"2rem"` |
| explicit `auto` (clears inherited size) | supported | `w_auto/h_auto/size_auto`, `StyleLength::Auto`, TOML `"auto"` |
| viewport units (`vw`/`vh`/`vmin`/`vmax`) | supported (vendored GPUI patch) | `StyleLength::ViewportWidth(..)` etc., `w_vw(50)` builders, TOML `"50vw"`; resolved against the window's logical viewport at layout conversion, per window |
| container units (`cqw`/`cqh`/`cqi`…; inline axis = width, block = height) | supported (vendored GPUI patch) | `w_cqw(50)` builders, TOML `"50cqw"`; nearest `query_container` ancestor's previous-frame measured size (same lag/oscillation-freeze model as container queries); **fallback when no container is active: the viewport**, matching CSS. Box measured = border box (the container element's laid-out size). First-frame exact resolution for definite containers (px size, min==max px, or explicit `Container::known_size(..)`) |
| `min-content` / `max-content` / `fit-content` sizes | supported via `Intrinsic` wrapper + `Box` intrinsic builders | Taffy 0.9 `Dimension` has no intrinsic keywords, so PlainUI measures the child as a GPUI root under min/max-content available space (text shaping reused once) and sizes to the result. On plain GPUI elements the keywords degrade to auto (documented in `StyleLength`) |
| aspect-ratio | supported | `Style::aspect_ratio` |
| margin (incl. negative, logical `ms/me`) | supported | `Style::m/mx/my/mt/…/ms/me` |
| padding (non-negative; negatives clamp to 0) | supported | `Style::p/px/py/pt/…/ps/pe` |
| logical inline/block margins, padding, borders, radii, insets | PlainUI-level (scoped direction) | `ms/me/ps/pe`, `margin_block`/`padding_block`, `border_inline_*`, `radius_ss/se/es/ee`, `inset_inline/block_*`; resolved LTR/RTL under the active direction scope (physical wins on the same edge). GPUI has no logical properties; resolution happens in `Style::apply` against a build-time direction scope (`Container/Flex/Grid/Box::direction(..)`) |
| gap / row-gap / column-gap | supported | `Style::gap/row_gap/column_gap`, layout configs |
| border widths per side, radii per corner | supported | `Style::border_width/…/rounded/…` |
| overflow (visible/hidden/scroll per axis) | supported | `Style::overflow_x/y`, `overflow(..)` |
| box-sizing | not available | GPUI sizes include padding/border by construction; there is no `content-box` switch |

## Display, visibility, positioning

| Capability | Status | API |
| --- | --- | --- |
| display flex / grid / block / none | supported | GPUI `Display`; `Style::visible(false)` / `visibility(None)` ⇒ none |
| visibility hidden (space kept, not painted) | supported | `Style::visibility(StyleVisibility::Hidden)` |
| opacity (distinct from hidden) | supported | `Style::opacity` |
| position relative / absolute + insets | supported | `relative()/absolute()`, `top/right/bottom/left/inset/inset_x/inset_y` |
| position fixed | supported (PlainUI positioning engine + vendored GPUI patch) | `Box::fixed()`, `Fixed::wrapped(..)`, `Style::fixed()`; viewport-pinned at prepaint (ancestor scroll offsets cancelled, ancestor content masks cleared), out of flow, intrinsic/explicit/unit sizes. See `POSITIONING.md` |
| position sticky | supported (PlainUI positioning engine) | `Box::sticky()`, `Sticky::wrapped(..)`, `Style::sticky()`; in-flow, pins at insets inside the nearest ancestor `ScrollArea`, releases at parent bounds. See `POSITIONING.md` |
| stacking / z-index | supported (vendored GPUI patch + PlainUI containers) | `Style::z_index(i32)`, `Style::layer(StackingLayer)`, `Flex/Grid::child_z`; stable sibling paint+hit order, sibling-local contexts; negative-z children paint behind the parent's background (split-phase paint). See `STACKING.md` |
| pointer-events | supported (vendored GPUI patch) | `Style::pointer_events(StylePointerEvents::None)` — real hit-test transparency with inheritance (descendants may re-enable with `Auto`); paints/layout unchanged, focus & semantic actions unaffected. See `CONDITIONAL_STYLES.md` |

## Flexbox

| Capability | Status | API |
| --- | --- | --- |
| direction, wrap, wrap-reverse | supported | `Flex::row/column/row_reverse/column_reverse/wrap/wrap_reverse` |
| justify / align-items / align-content / align-self | supported | `LayoutConfig`, `Flex::items_*`, `justify_*` |
| align-items baseline | supported | `Flex::items_baseline` |
| grow / shrink / basis (px & %) | supported | `Flex::grow/shrink/basis_px/basis_percent` |
| gap / row-gap / column-gap | supported | `Flex::gap/row_gap/column_gap` |
| order | PlainUI-level | `Flex::child_ordered(order, child)` — Taffy 0.9 has no `order` field, so PlainUI stable-sorts children before layout. Focus/accessibility order follow the sorted order; there is no separate DOM order |
| responsive direction/gap changes | supported | `Flex::responsive`, `Flex::container_query` (layout-time) |

## Grid

| Capability | Status | API |
| --- | --- | --- |
| cols/rows counts | supported | `Grid::cols/rows` |
| explicit track templates (px/fr/%/auto/minmax/repeat incl. auto-fit/auto-fill) | supported (vendored GPUI grid patch) | `Grid::column_tracks/row_tracks/columns_auto_fit/…` |
| implicit tracks (`grid-auto-columns/rows`) | supported | `Grid::auto_columns/auto_rows` |
| auto-flow (row/column/dense) | supported | `Grid::auto_flow` |
| explicit placement by line/span | supported | `Grid::child_at` |
| named template areas | PlainUI-level | `Grid::areas(&["header header", …])` + `Grid::child_in_area(child, "header")`; GPUI exposes no template-areas field, so PlainUI validates rectangles and translates them to explicit GPUI grid lines, resolved against the effective (responsive) config at layout time. TOML `[grids.<name>] areas = [...]` is validated at load |
| responsive template/area changes | supported | `Grid::responsive`, `Grid::container_query` |

## Typography & text

| Capability | Status | API |
| --- | --- | --- |
| font family/size/weight/style, line-height, alignment | supported | `Style::font_*`, tokens |
| underline / strikethrough | supported | `Style::underline/strikethrough` |
| white-space normal / nowrap | supported (GPUI's full set) | `Style::white_space(StyleWhiteSpace::…)` |
| white-space pre / pre-wrap / pre-line / break-spaces | supported (vendored GPUI patch) | `Style::white_space(StyleWhiteSpace::Pre|PreWrap|PreLine|BreakSpaces)`; Normal/PreLine collapse in `shape_text` (see `TYPOGRAPHY.md` for index-mapping caveat in GPUI text elements; editable components never collapse) |
| line-clamp | supported | `Style::line_clamp(n)` (GPUI `TextStyle::line_clamp`) |
| text-overflow ellipsis / clip | supported | `Style::text_overflow(StyleTextOverflow::…)` (clip = empty truncate string) |
| text-transform | PlainUI-level (display only) | `Style::text_transform` — consumed by `Label`; document text and accessibility names keep the original |
| text-indent | PlainUI-level (limited) | `Style::text_indent` — GPUI has no first-line indent; `Label` applies it as leading padding, which is exact for single-line labels |
| letter-spacing / word-spacing | supported (vendored GPUI patch) | `Style::letter_spacing/word_spacing` applied cluster-wise during shaping (measurement/caret/hit-testing consistent); tokens carry defaults |
| user-select | supported where selection exists | honored by `TextInput`/`SelectableText` (gestures gated; caret movement/editing unaffected) |
| cursor | supported | `Style::cursor(CursorStyle)` over GPUI `CursorStyle` |

## Conditional & responsive styles

| Capability | Status | API |
| --- | --- | --- |
| hover / focus / active / disabled | supported | `StyleProps` (`hover_style`, `focus_style`, `active_style`, `disabled_style`) on interactive components; deterministic precedence variant → base+disabled → focus → hover → active |
| group (parent) conditions | PlainUI-level | `StyleScope` — hover tracked live over the subtree; focus via an optional `FocusHandle`; checked/selected/open/disabled/invalid and data attributes are owner-supplied per-frame values |
| peer (sibling) conditions | supported | `ScopeCondition::Peer` + `publish_peer_state`; `StyleScope`s auto-publish hover under their id |
| structural conditions (first/last/even…) | supported | `FirstChild/LastChild/OnlyChild/OddChild/EvenChild/NthChild/NthChildAnB` via `StyleScope::at(index, count)`; z-order/dense placement never change structural indices |
| data-attribute conditions | PlainUI-level | `StyleScope::data(k, v)` + `ScopeCondition::DataEquals/DataPresent` |
| viewport breakpoints / orientation / scale | supported | `ResponsiveCondition` (`min_width`, `portrait`, `breakpoint("md")`, …), evaluated at layout time |
| container queries | supported | `ContainerCondition` against measured ancestors (previous-frame, bucketed, oscillation-frozen) |
| reduced-motion / high-contrast queries | supported | `MotionPreference`, accessibility high-contrast queries (see `MOTION.md` / `ACCESSIBILITY.md`) |

## Scrolling & observation

| Capability | Status | API |
| --- | --- | --- |
| scrollbars (auto/always/auto-hide/hidden, classic/overlay) | supported | `Scrollbar`, `ScrollArea` |
| scroll snapping (periodic points, proximity/mandatory) | PlainUI-level | `ScrollArea::scroll_snap(ScrollSnapConfig)` + TOML `[scrollbar] snap_interval/snap_align`; a layout-time driver rests the offset on the nearest point after activity |
| smooth programmatic scrolling | PlainUI-level | `ScrollArea::smooth_scroll(true)` / `ScrollBehaviorConfig::smooth(ms)`; semantic `ScrollTo`/`ScrollIntoView` animate through the driver |
| scroll-linked animation (parallax progress) | supported | `ScrollLinked` element + `ScrollMotion` range/easing mapping against the nearest scroll ancestor (no extra loop; reduced-motion jumps to final state) |
| scroll padding | supported | `ScrollArea::scroll_padding(ScrollPadding)` (+ TOML `[scrollbar] scroll_padding_*`): shrinks effective viewport for scroll-into-view and supplies snap anchors |
| scroll margin | supported | `Style::scroll_margin_*` fields + `scroll_item_into_view(handle, ix, ScrollMargin::from_style(..))` helper |
| overscroll behavior | supported | `OverscrollBehavior::{Auto,Contain,None}` per axis (+ TOML): stop-propagation at boundaries; no elastic effect is faked on Windows |
| resize observation | supported | `Observed::on_resize` (1px deadband) |
| visibility observation | supported (viewport intersection only) | `Observed::on_visibility`; occlusion by ancestors is not detected |
| intersection observer with thresholds/root-margin | not available | viewport-intersection only, no threshold list |

## Inheritance & reset

- `Style` fields are optional: unset = inherit (variant/theme/merged
  base), set = override. `merge`/`+` compose field-wise.
- There is no CSS-wide `inherit`/`initial`/`unset` keyword layer.
  The equivalents are: merge an empty `Style` to keep inherited
  values, set `StyleLength::Auto` to clear a definite size, and
  build from `Style::new()` for a clean slate. `Style::reset()` is
  exactly `Style::new()`.
- Text properties inherit through GPUI's own text-style refinement
  chain; box properties do not inherit (same as GPUI).
