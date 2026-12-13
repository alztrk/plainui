//! tests (split from `breadcrumb.rs`; see the parent module docs).
//! Test matrix T3.1–T3.10: width-aware overflow + `aria-current`.
#![allow(clippy::expect_used)] // assertion-style expects in test code

use super::*;
use crate::accessibility::{
    AccessibilityConfig, AriaCurrent, SemanticRole, accessibility_tree, uia_control_type,
};
use crate::config::ComponentConfigMerge;
use crate::text_engine::ParagraphDirection;
use gpui::{Context, Modifiers, TestAppContext, VisualTestContext, px};
use std::cell::RefCell;
use std::rc::Rc;

// T3.1: a wide container shows every item.
#[test]
fn t3_1_wide_container_shows_all_items() {
    let widths = [40.0, 50.0, 60.0, 45.0, 55.0];
    let plan = compute_width_overflow(&widths, 1000.0, 30.0, 12.0, 8.0, None);
    assert!(plan.hidden_range.is_empty(), "nothing may collapse");
    assert_eq!(plan.visible_prefix, 0);
    assert_eq!(plan.tail_start, 0);
    // Few items never collapse regardless of the budget.
    let small = [40.0, 50.0];
    let plan = compute_width_overflow(&small, 10.0, 30.0, 12.0, 8.0, None);
    assert!(plan.hidden_range.is_empty());
}

// T3.2: a narrowing container collapses middle items; item 0 and
// the last item survive, the tail keeps what fits from the right.
#[test]
fn t3_2_narrowing_collapses_middle_items_tail_first() {
    let widths = [40.0, 50.0, 60.0, 45.0, 55.0];
    // unit = sep + 2*gap = 28; full = 250 + 4*28 = 362.
    // core = 40 + 30 + 55 + 2*28 = 181; +item3 (45+28) = 254 fits
    // 300; +item2 (60+28) = 342 does not.
    let plan = compute_width_overflow(&widths, 300.0, 30.0, 12.0, 8.0, None);
    assert_eq!(plan.visible_prefix, 1);
    assert_eq!(plan.hidden_range, 1..3);
    assert_eq!(plan.tail_start, 3);
}

// T3.3: a very narrow container keeps the mandatory minimum core
// (first item + ellipsis + last item); no panic, no empty plan.
#[test]
fn t3_3_very_narrow_container_keeps_minimum_core() {
    let widths = [40.0, 50.0, 60.0, 45.0, 55.0];
    let plan = compute_width_overflow(&widths, 50.0, 30.0, 12.0, 8.0, None);
    assert_eq!(plan.visible_prefix, 1);
    assert_eq!(plan.tail_start, 4);
    assert_eq!(plan.hidden_range, 1..4);
    // The count-based plan shares the same collapsed shape.
    let plan = count_overflow_plan(5, Some(3));
    assert_eq!(plan.hidden_range, 1..3);
    assert_eq!(plan.tail_start, 3);
    let plan = count_overflow_plan(5, None);
    assert!(plan.hidden_range.is_empty());
}

// T3.4: `max_visible` caps the real visible item count even when
// the width budget would allow more.
#[test]
fn t3_4_responsive_respects_max_visible_cap() {
    let widths = [40.0, 50.0, 60.0, 45.0, 55.0, 35.0];
    let plan = compute_width_overflow(&widths, 1000.0, 30.0, 12.0, 8.0, Some(3));
    assert_eq!(plan.tail_start, 4);
    assert_eq!(plan.hidden_range, 1..4);
    let visible = plan.visible_prefix + (widths.len() - plan.tail_start);
    assert_eq!(visible, 3);
    // The cap also bounds the width-driven tail growth.
    let plan = compute_width_overflow(&widths, 362.0, 30.0, 12.0, 8.0, Some(3));
    let visible = plan.visible_prefix + (widths.len() - plan.tail_start);
    assert!(visible <= 3, "width may not exceed the count cap");
}

// T3.8: `AriaCurrent` name round-trip and the config merge rule
// (later config wins per set field).
#[test]
fn t3_8_aria_current_roundtrip_and_config_merge() {
    for value in AriaCurrent::ALL {
        assert_eq!(AriaCurrent::from_name(value.name()), Some(value));
    }
    assert_eq!(AriaCurrent::from_name("page"), Some(AriaCurrent::Page));
    assert_eq!(AriaCurrent::from_name("nope"), None);
    let first = AccessibilityConfig::new().current(Some(AriaCurrent::Page));
    let second = AccessibilityConfig::new().current(Some(AriaCurrent::Step));
    let merged = first.merged(second);
    assert_eq!(merged.current, Some(AriaCurrent::Step));
    // An unset later field never clears an earlier one.
    let merged = first.merged(AccessibilityConfig::new());
    assert_eq!(merged.current, Some(AriaCurrent::Page));
}

/// Shared mount: a breadcrumb inside a fixed-width container,
/// rebuilt from a closure every frame (handlers record clicks).
struct BreadcrumbRoot {
    width: f32,
    build: Rc<dyn Fn() -> Breadcrumb>,
}

impl gpui::Render for BreadcrumbRoot {
    fn render(
        &mut self,
        _window: &mut gpui::Window,
        _cx: &mut Context<Self>,
    ) -> impl gpui::IntoElement {
        gpui::div()
            .size_full()
            .child(gpui::div().w(px(self.width)).child((self.build)()))
    }
}

/// Drive frames until the responsive plan converges (the element
/// measures during prepaint and rebuilds on the next frame).
fn converge(vcx: &mut VisualTestContext) {
    for _ in 0..3 {
        vcx.run_until_parked();
        let _ = vcx.refresh();
    }
    vcx.run_until_parked();
}

/// Tree nodes for the mounted window, filtered by role.
fn role_nodes(
    vcx: &mut VisualTestContext,
    role: SemanticRole,
) -> Vec<crate::accessibility::AccessibilityNode> {
    let window_id = vcx.update(|window, _| window.window_handle().window_id());
    accessibility_tree(window_id)
        .into_iter()
        .filter(|node| node.info.role == role)
        .collect()
}

/// Tree of exactly the live (currently rendered) nodes: test
/// windows never run the per-frame lifecycle sweep, so nodes of
/// elements that stopped rendering (collapsed items, closed
/// menus) linger. Evicting everything and redrawing once leaves
/// only the nodes the current frame re-registers.
fn live_tree(vcx: &mut VisualTestContext) -> Vec<crate::accessibility::AccessibilityNode> {
    crate::accessibility::sweep_accessibility(u64::MAX - 2);
    let _ = vcx.refresh();
    let window_id = vcx.update(|window, _| window.window_handle().window_id());
    accessibility_tree(window_id)
}

/// Live nodes filtered by role.
fn live_role_nodes(
    vcx: &mut VisualTestContext,
    role: SemanticRole,
) -> Vec<crate::accessibility::AccessibilityNode> {
    live_tree(vcx)
        .into_iter()
        .filter(|node| node.info.role == role)
        .collect()
}

/// Centre of a node's bounds (window space; the test window's
/// origin is 0,0).
fn center(node: &crate::accessibility::AccessibilityNode) -> gpui::Point<gpui::Pixels> {
    node.bounds.center()
}

fn click(vcx: &mut VisualTestContext, point: gpui::Point<gpui::Pixels>) {
    vcx.simulate_click(point, Modifiers::default());
}

// T3.5: RTL keeps the logical slot order (overflow second) while
// the visual row mirrors.
#[gpui::test]
fn t3_5_rtl_keeps_logical_order_and_mirrors_visual_row(cx: &mut TestAppContext) {
    let build = Rc::new(|| {
        Breadcrumb::new()
            .responsive_overflow(true)
            .direction(ParagraphDirection::Rtl)
            .item(BreadcrumbItem::new("Home page"))
            .item(BreadcrumbItem::new("Library section"))
            .item(BreadcrumbItem::new("Components catalog"))
            .item(BreadcrumbItem::new("Navigation surface"))
            .item(BreadcrumbItem::new("Breadcrumb trail"))
    });
    let (_view, vcx) = cx.add_window_view(|_window, _cx| BreadcrumbRoot {
        width: 60.0,
        build: build.clone(),
    });
    converge(vcx);
    let links = live_role_nodes(vcx, SemanticRole::Link);
    let names: Vec<_> = links.iter().filter_map(|n| n.info.name.clone()).collect();
    // Logical survivors: first and last items only (the very
    // narrow container keeps the mandatory core).
    assert_eq!(names.len(), 2, "narrow RTL trail keeps first + last");
    assert!(names.iter().any(|n| &**n == "Home page"));
    assert!(names.iter().any(|n| &**n == "Breadcrumb trail"));
    let buttons = live_role_nodes(vcx, SemanticRole::Button);
    let overflow = buttons
        .iter()
        .find(|n| {
            n.info
                .name
                .as_ref()
                .is_some_and(|name| name.contains("more item"))
        })
        .expect("overflow ellipsis registered");
    let first = links
        .iter()
        .find(|n| n.info.name.as_ref().is_some_and(|name| name == "Home page"))
        .expect("first item node");
    let last = links
        .iter()
        .find(|n| {
            n.info
                .name
                .as_ref()
                .is_some_and(|name| name == "Breadcrumb trail")
        })
        .expect("last item node");
    // Visual order mirrored: first item rightmost, overflow
    // between the two (logical second slot), last item leftmost.
    assert!(
        f32::from(first.bounds.origin.x) > f32::from(overflow.bounds.origin.x),
        "RTL mirrors the trail: first item renders right of the ellipsis"
    );
    assert!(
        f32::from(overflow.bounds.origin.x) > f32::from(last.bounds.origin.x),
        "RTL keeps the ellipsis between the ends"
    );
}

// T3.6: the built-in overflow menu lists hidden items in logical
// order, forwards the click, disables current/handler-less
// entries, and closes on selection (observed through the
// uncontrolled open handle; the layer's exit animation keeps the
// rows mounted briefly after the close request).
#[gpui::test]
fn t3_6_builtin_overflow_menu_lists_and_forwards_clicks(cx: &mut TestAppContext) {
    let clicks: Rc<RefCell<Vec<&'static str>>> = Rc::new(RefCell::new(Vec::new()));
    let menu_handle = crate::components::DropdownMenuHandle::new(false);
    let build = {
        let clicks = clicks.clone();
        let menu_handle = menu_handle.clone();
        Rc::new(move || {
            let handler = |id: &'static str| {
                let clicks = clicks.clone();
                move |_window: &mut gpui::Window, _cx: &mut gpui::App| {
                    clicks.borrow_mut().push(id);
                }
            };
            Breadcrumb::new()
                .responsive_overflow(true)
                .overflow_menu_handle(menu_handle.clone())
                .item(BreadcrumbItem::new("Home page").on_click(handler("home")))
                .item(BreadcrumbItem::new("Library section").on_click(handler("library")))
                .item(BreadcrumbItem::current("Docs current page"))
                .item(BreadcrumbItem::new("Components catalog"))
                .item(BreadcrumbItem::new("Breadcrumb trail").on_click(handler("trail")))
        })
    };
    let (_view, vcx) = cx.add_window_view(|_window, _cx| BreadcrumbRoot { width: 60.0, build });
    converge(vcx);
    // Hidden middle items: 1 (library), 2 (current docs), 3 (no
    // handler). Visible: home + trail.
    let buttons = live_role_nodes(vcx, SemanticRole::Button);
    let overflow = buttons
        .iter()
        .find(|n| {
            n.info
                .name
                .as_ref()
                .is_some_and(|name| name.contains("more item"))
        })
        .expect("overflow ellipsis registered");
    assert_eq!(
        overflow.info.name.as_deref(),
        Some("3 more items"),
        "hidden count drives the accessible name"
    );
    let links = live_role_nodes(vcx, SemanticRole::Link);
    assert_eq!(
        links
            .iter()
            .filter(|n| n.info.name.as_deref() == Some("Library section"))
            .count(),
        0,
        "hidden items are not rendered"
    );
    assert!(!menu_handle.get(), "menu starts closed");
    click(vcx, center(overflow));
    converge(vcx);
    assert!(menu_handle.get(), "trigger click opens the built-in menu");
    let menu_items = live_role_nodes(vcx, SemanticRole::MenuItem);
    let names: Vec<_> = menu_items
        .iter()
        .filter_map(|n| n.info.name.clone())
        .collect();
    assert_eq!(
        names.iter().map(|n| &**n).collect::<Vec<_>>(),
        vec!["Library section", "Docs current page", "Components catalog"],
        "hidden items listed in logical trail order"
    );
    // Current and handler-less hidden items are disabled.
    for node in &menu_items {
        let disabled = !matches!(node.info.name.as_deref(), Some("Library section"));
        assert_eq!(node.info.disabled, disabled, "menu disabled state");
    }
    // Selecting a hidden item forwards its click handler and
    // closes the menu.
    let library = menu_items
        .iter()
        .find(|n| n.info.name.as_deref() == Some("Library section"))
        .expect("library menu row");
    click(vcx, center(library));
    converge(vcx);
    assert_eq!(
        *clicks.borrow(),
        vec!["library"],
        "selection forwards the item handler"
    );
    assert!(!menu_handle.get(), "selection closes the built-in menu");
}

// T3.7: a custom `.on_overflow_click` handler wins over the
// built-in menu.
#[gpui::test]
fn t3_7_custom_overflow_handler_takes_priority(cx: &mut TestAppContext) {
    let fired: Rc<RefCell<u32>> = Rc::new(RefCell::new(0));
    let build = {
        let fired = fired.clone();
        Rc::new(move || {
            let fired = fired.clone();
            Breadcrumb::new()
                .responsive_overflow(true)
                .item(BreadcrumbItem::new("Home page"))
                .item(BreadcrumbItem::new("Library section"))
                .item(BreadcrumbItem::new("Components catalog"))
                .item(BreadcrumbItem::new("Navigation surface"))
                .item(BreadcrumbItem::new("Breadcrumb trail"))
                .on_overflow_click(move |_window, _cx| {
                    *fired.borrow_mut() += 1;
                })
        })
    };
    let (_view, vcx) = cx.add_window_view(|_window, _cx| BreadcrumbRoot { width: 60.0, build });
    converge(vcx);
    let buttons = role_nodes(vcx, SemanticRole::Button);
    let overflow = buttons
        .iter()
        .find(|n| {
            n.info
                .name
                .as_ref()
                .is_some_and(|name| name.contains("more item"))
        })
        .expect("overflow ellipsis registered");
    click(vcx, center(overflow));
    converge(vcx);
    assert_eq!(*fired.borrow(), 1, "custom handler fired directly");
    assert!(
        role_nodes(vcx, SemanticRole::MenuItem).is_empty(),
        "no built-in menu mounts while a custom handler is registered"
    );
}

// T3.10: the current item carries `aria-current = page` in the
// accessibility tree and the UIA snapshot (`aria_properties`).
#[gpui::test]
fn t3_10_current_item_exposes_aria_current_in_tree_and_uia(cx: &mut TestAppContext) {
    let build = Rc::new(|| {
        Breadcrumb::new()
            .item(BreadcrumbItem::new("Home page"))
            .item(BreadcrumbItem::new("Library section"))
            .item(BreadcrumbItem::current("Breadcrumb trail"))
    });
    let (_view, vcx) = cx.add_window_view(|_window, _cx| BreadcrumbRoot {
        width: 2000.0,
        build,
    });
    converge(vcx);
    let window_id = vcx.update(|window, _| window.window_handle().window_id());
    let nodes = accessibility_tree(window_id);
    // Root: Navigation role (UIA Group 50026), default name.
    let root = nodes
        .iter()
        .find(|n| n.info.role == SemanticRole::Navigation)
        .expect("navigation root registered");
    assert_eq!(root.info.name.as_deref(), Some("Breadcrumb"));
    assert_eq!(uia_control_type(SemanticRole::Navigation), 50026);
    // Current item: aria-current = page, no synthetic selected
    // state or description pollution.
    let current = nodes
        .iter()
        .find(|n| n.info.name.as_deref() == Some("Breadcrumb trail"))
        .expect("current item node");
    assert_eq!(current.info.current, Some(AriaCurrent::Page));
    assert_eq!(current.info.selected, None);
    assert_eq!(current.info.description, None);
    // Other items: no aria-current.
    for node in nodes.iter().filter(|n| n.info.role == SemanticRole::Link) {
        if node.info.name.as_deref() != Some("Breadcrumb trail") {
            assert_eq!(node.info.current, None);
        }
    }
    // UIA snapshot: the current node publishes
    // AriaProperties = "current=page"; others publish none.
    let snapshot = vcx.update(|window, _| crate::accessibility::build_uia_snapshot(window));
    let current_uia = snapshot
        .iter()
        .find(|n| n.name == "Breadcrumb trail")
        .expect("current item in UIA snapshot");
    assert_eq!(current_uia.aria_properties.as_deref(), Some("current=page"));
    let other_uia = snapshot
        .iter()
        .find(|n| n.name == "Home page")
        .expect("other item in UIA snapshot");
    assert_eq!(other_uia.aria_properties, None);
    assert_eq!(
        snapshot
            .iter()
            .find(|n| n.name == "Breadcrumb")
            .expect("navigation root in UIA snapshot")
            .control_type,
        50026
    );
}

// Responsive + count-cap interplay through the public builder
// (config path): `.responsive_overflow(false)` restores the
// count-only mode.
#[test]
fn overflow_mode_builders_and_config_roundtrip() {
    let mut breadcrumb = Breadcrumb::new().responsive_overflow(true);
    assert_eq!(breadcrumb.overflow, BreadcrumbOverflow::Responsive);
    breadcrumb = breadcrumb.responsive_overflow(false);
    assert_eq!(breadcrumb.overflow, BreadcrumbOverflow::Count);
    let config = BreadcrumbConfig::new().overflow(BreadcrumbOverflow::Responsive);
    let merged = BreadcrumbConfig::new().merged(config);
    assert_eq!(merged.overflow, Some(BreadcrumbOverflow::Responsive));
    for mode in BreadcrumbOverflow::ALL {
        assert_eq!(BreadcrumbOverflow::from_name(mode.name()), Some(mode));
    }
    assert_eq!(BreadcrumbOverflow::from_name("nope"), None);
    // The `Breadcrumb` struct itself is not directly assertable
    // here; the config application path is exercised by the GPUI
    // tests above via `Breadcrumb::new()`'s auto-apply.
    let _ = breadcrumb;
}
