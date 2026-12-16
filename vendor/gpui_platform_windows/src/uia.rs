//! PlainUI patch: Windows UI Automation provider.
//!
//! The provider serves the snapshot published through
//! [`UiaSnapshotNode`]s (PlainUI's accessibility tree, synced per
//! frame) as a raw-element fragment tree: `WM_GETOBJECT` returns
//! the root provider, `Navigate` walks parents/children/siblings,
//! and simple properties expose name/control-type/bounds/state.
//! Control patterns (Invoke/Toggle/SelectionItem/ExpandCollapse/
//! Value/RangeValue) dispatch semantic actions through the GPUI
//! input pipeline (`PlatformInput::SemanticAction`) directly to
//! the PlainUI Semantic Action Engine — no synthetic pointer
//! coordinates are involved. Providers re-resolve their node by
//! automation id against the window's *current* snapshot on every
//! call, so stale providers for removed elements report
//! element-not-available instead of serving dead data. Patterns
//! without a snapshot equivalent report "no such pattern"
//! instead of being faked.

use std::rc::Rc;
use std::sync::Arc;

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::WindowsAndMessaging::OBJID_CLIENT;
use windows::core::{BSTR, Error, HRESULT, PCWSTR, implement};

use crate::window::WindowsWindowInner;
use gpui::*;

const E_INVALIDARG: i32 = 0x8007_0057u32 as i32;
const E_NOTIMPL: i32 = 0x8000_4001u32 as i32;
const E_ACCESSDENIED: i32 = 0x8007_0005u32 as i32;
// PlainUI patch: UIA_GridControlTypeId (50029); PlainUI maps its
// SemanticRole::Grid to this id, so the nearest ancestor carrying
// it is the containing grid for nested grid items.
const UIA_GRID_CONTROL_TYPE: i32 = 50029;

fn uia_error(code: i32) -> Error {
    Error::from_hresult(HRESULT(code))
}

impl WindowsWindowInner {
    pub(crate) fn handle_get_object(
        self: &Rc<Self>,
        handle: HWND,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> Option<isize> {
        // UI Automation requests UiaRootObjectId (-25), while MSAA clients
        // request OBJID_CLIENT (-4). Some clients send lParam == 0 for the
        // window itself.
        let raw = lparam.0 as i32;
        let object_id = raw as u16;
        let is_uia_root = object_id == UiaRootObjectId as u16;
        let is_client = object_id == OBJID_CLIENT.0 as u16;
        if raw != 0 && !is_uia_root && !is_client {
            return None;
        }
        let child = if is_client {
            ((raw >> 16) & 0xFFFF) as usize
        } else {
            0
        };
        let snapshot = self.state.uia_snapshot.borrow().clone();
        if snapshot.is_empty() {
            return None;
        }
        let index = if child < snapshot.len() { child } else { 0 };
        let provider: IRawElementProviderSimple = UiaProvider {
            window: self.clone(),
            snapshot,
            index,
        }
        .into();
        let result = unsafe { UiaReturnRawElementProvider(handle, wparam, lparam, &provider) };
        Some(result.0)
    }
}

/// UIA scroll percent: -1 (NoScroll) when content fits.
fn scroll_percent(offset: f64, viewport: f64, content: f64) -> f64 {
    let max = content - viewport;
    if max <= 0.0 {
        UIA_ScrollPatternNoScroll
    } else {
        (offset / max * 100.0).clamp(0.0, 100.0)
    }
}

fn view_size_percent(viewport: f64, content: f64) -> f64 {
    if content <= 0.0 {
        100.0
    } else {
        (viewport / content * 100.0).clamp(0.0, 100.0)
    }
}

/// Read a VT_BSTR variant as a String (None for other types).
fn variant_bstr_string(value: &windows::Win32::System::Variant::VARIANT) -> Option<String> {
    use windows::Win32::System::Variant::VT_BSTR;
    unsafe {
        if (*value.Anonymous.Anonymous).vt != VT_BSTR {
            return None;
        }
        Some(
            (*(*value.Anonymous.Anonymous).Anonymous.bstrVal)
                .clone()
                .to_string(),
        )
    }
}

fn fnv1a(text: &str) -> i32 {
    let mut hash: u32 = 0x811c_9dc5;
    for byte in text.as_bytes() {
        hash ^= u32::from(*byte);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash as i32
}

/// SAFEARRAY of VT_I4 (runtime ids).
/// # Safety: caller owns the returned pointer (COM convention).
unsafe fn i32_safearray(values: &[i32]) -> *mut windows::Win32::System::Com::SAFEARRAY {
    use windows::Win32::System::Ole::{
        SafeArrayAccessData, SafeArrayCreateVector, SafeArrayUnaccessData,
    };
    use windows::Win32::System::Variant::VT_I4;
    unsafe {
        let array = SafeArrayCreateVector(VT_I4, 0, values.len() as u32);
        if array.is_null() {
            return std::ptr::null_mut();
        }
        let mut data: *mut core::ffi::c_void = std::ptr::null_mut();
        if SafeArrayAccessData(array, &mut data).is_ok() && !data.is_null() {
            let out = data as *mut i32;
            for (index, value) in values.iter().enumerate() {
                *out.add(index) = *value;
            }
            let _ = SafeArrayUnaccessData(array);
        }
        array
    }
}

/// SAFEARRAY of VT_R8 as a VARIANT (bounding rectangles).
/// # Safety: caller owns the array (variant owns it on success paths).
unsafe fn f64_array_variant(values: &[f64]) -> windows::Win32::System::Variant::VARIANT {
    use windows::Win32::System::Ole::{
        SafeArrayAccessData, SafeArrayCreateVector, SafeArrayUnaccessData,
    };
    use windows::Win32::System::Variant::{VARENUM, VARIANT, VT_ARRAY, VT_R8};
    unsafe {
        let mut variant = VARIANT::default();
        let array = SafeArrayCreateVector(VT_R8, 0, values.len() as u32);
        if !array.is_null() {
            let mut data: *mut core::ffi::c_void = std::ptr::null_mut();
            if SafeArrayAccessData(array, &mut data).is_ok() && !data.is_null() {
                let out = data as *mut f64;
                for (index, value) in values.iter().enumerate() {
                    *out.add(index) = *value;
                }
                let _ = SafeArrayUnaccessData(array);
            }
            (*variant.Anonymous.Anonymous).vt = VARENUM(VT_ARRAY.0 | VT_R8.0);
            (*variant.Anonymous.Anonymous).Anonymous.parray = array;
        }
        variant
    }
}

/// SAFEARRAY of VT_UNKNOWN holding the given interface pointers
/// (ownership transferred into the array). Empty when `values` is empty.
/// # Safety: caller owns the returned pointer.
unsafe fn unknown_safearray(
    values: &[windows::core::IUnknown],
) -> *mut windows::Win32::System::Com::SAFEARRAY {
    use windows::Win32::System::Ole::{
        SafeArrayAccessData, SafeArrayCreateVector, SafeArrayUnaccessData,
    };
    use windows::Win32::System::Variant::VT_UNKNOWN;
    use windows::core::Interface;
    unsafe {
        let array = SafeArrayCreateVector(VT_UNKNOWN, 0, values.len() as u32);
        if array.is_null() {
            return std::ptr::null_mut();
        }
        if !values.is_empty() {
            let mut data: *mut core::ffi::c_void = std::ptr::null_mut();
            if SafeArrayAccessData(array, &mut data).is_ok() && !data.is_null() {
                let out = data as *mut *mut core::ffi::c_void;
                for (index, value) in values.iter().enumerate() {
                    // Transfer one reference into the array (COM
                    // safearray of unknowns owns its elements).
                    *out.add(index) = value.as_raw();
                    std::mem::forget(value.clone());
                }
                let _ = SafeArrayUnaccessData(array);
            }
        }
        array
    }
}

#[implement(
    IRawElementProviderSimple,
    IRawElementProviderFragment,
    IRawElementProviderFragmentRoot,
    IInvokeProvider,
    IToggleProvider,
    ISelectionItemProvider,
    IExpandCollapseProvider,
    IValueProvider,
    IRangeValueProvider,
    ITextProvider,
    IScrollProvider,
    IScrollItemProvider,
    ISelectionProvider,
    IGridProvider,
    IGridItemProvider
)]
struct UiaProvider {
    window: Rc<WindowsWindowInner>,
    snapshot: Arc<Vec<UiaSnapshotNode>>,
    index: usize,
}

impl UiaProvider {
    fn node(&self) -> UiaSnapshotNode {
        // Current-snapshot resolution first (stale-index safe);
        // falls back to the provider's pinned snapshot only for
        // internal geometry helpers when the node is gone.
        self.current_node()
            .unwrap_or_else(|| self.snapshot[self.index].clone())
    }

    fn provider_in(
        &self,
        snapshot: &Arc<Vec<UiaSnapshotNode>>,
        index: usize,
    ) -> IRawElementProviderFragment {
        UiaProvider {
            window: self.window.clone(),
            snapshot: snapshot.clone(),
            index,
        }
        .into()
    }

    fn screen_origin(&self) -> (f64, f64, f32) {
        let scale = self.window.state.scale_factor.get();
        let mut point = windows::Win32::Foundation::POINT { x: 0, y: 0 };
        unsafe {
            let _ = ClientToScreen(self.window.platform_window_handle, &mut point);
        }
        (f64::from(point.x), f64::from(point.y), scale)
    }

    fn bounds_rect(&self) -> UiaRect {
        let bounds = self.node().bounds;
        let (origin_x, origin_y, scale) = self.screen_origin();
        UiaRect {
            left: origin_x + f64::from(f32::from(bounds.origin.x)) * f64::from(scale),
            top: origin_y + f64::from(f32::from(bounds.origin.y)) * f64::from(scale),
            width: f64::from(f32::from(bounds.size.width)) * f64::from(scale),
            height: f64::from(f32::from(bounds.size.height)) * f64::from(scale),
        }
    }

    /// Resolve this provider against the window's current
    /// snapshot by automation id. Returns the current index and
    /// a snapshot Arc pinned for this call, or `None` when the
    /// element no longer exists (stale provider).
    fn resolve(&self) -> Option<(usize, Arc<Vec<UiaSnapshotNode>>)> {
        let automation_id = &self.snapshot[self.index].automation_id;
        let current = self.window.state.uia_snapshot.borrow().clone();
        let index = current
            .iter()
            .position(|node| &node.automation_id == automation_id)?;
        Some((index, current))
    }

    fn current_node(&self) -> Option<UiaSnapshotNode> {
        let (index, snapshot) = self.resolve()?;
        snapshot.get(index).cloned()
    }

    fn unavailable() -> Error {
        uia_error(0x8004_0201u32 as i32) // UIA_E_ELEMENTNOTAVAILABLE
    }

    // PlainUI patch: grid lookup helpers. PlainUI's DataGrid (and
    // any authored grid with row intermediaries) registers cells
    // under GridRow nodes below the grid container, so the grid
    // patterns must search *descendants*, not direct children.
    // The snapshot is a flat vec with parent indices; ancestor
    // walks are bounded by the snapshot length so a corrupt
    // parent cycle cannot spin. A grid item belongs to the grid
    // that is its nearest Grid-control-type ancestor when one
    // exists (nested grids do not leak items to an outer grid);
    // without any such ancestor it belongs to any ancestor grid
    // (legacy direct-child containers without the Grid type).
    // Source-verified only: Windows UIA runtime unverifiable here.
    fn nearest_grid_container(snapshot: &[UiaSnapshotNode], mut index: usize) -> Option<usize> {
        for _ in 0..=snapshot.len() {
            let parent = snapshot.get(index).and_then(|node| node.parent)?;
            if snapshot
                .get(parent)
                .is_some_and(|node| node.control_type == UIA_GRID_CONTROL_TYPE)
            {
                return Some(parent);
            }
            index = parent;
        }
        None
    }

    fn belongs_to_grid(snapshot: &[UiaSnapshotNode], index: usize, grid_index: usize) -> bool {
        let mut cursor = index;
        let mut found = false;
        for _ in 0..=snapshot.len() {
            let Some(parent) = snapshot.get(cursor).and_then(|node| node.parent) else {
                break;
            };
            if parent == grid_index {
                found = true;
                break;
            }
            cursor = parent;
        }
        if !found {
            return false;
        }
        match Self::nearest_grid_container(snapshot, index) {
            Some(container) => container == grid_index,
            None => true,
        }
    }

    /// Snapshot indices of grid items belonging to `grid_index`
    /// at any depth (includes header items with row < 0; callers
    /// apply the row/column filtering their pattern requires).
    fn grid_descendant_indices(snapshot: &[UiaSnapshotNode], grid_index: usize) -> Vec<usize> {
        snapshot
            .iter()
            .enumerate()
            .filter(|(index, node)| {
                node.grid.is_some() && Self::belongs_to_grid(snapshot, *index, grid_index)
            })
            .map(|(index, _)| index)
            .collect()
    }

    /// Dispatch a semantic action for this node through the GPUI
    /// input pipeline and map the handler's HRESULT-style result.
    fn dispatch_semantic(
        &self,
        kind: SemanticActionKind,
        value: Option<f64>,
        value2: Option<f64>,
        text: Option<String>,
    ) -> windows::core::Result<()> {
        let automation_id = self.snapshot[self.index].automation_id.clone();
        if self.resolve().is_none() {
            return Err(UiaProvider::unavailable());
        }
        let result = std::rc::Rc::new(std::cell::Cell::new(0x8004_0201u32 as i32));
        let request = SemanticActionRequest {
            automation_id,
            kind,
            value,
            value2,
            text,
            result: result.clone(),
        };
        let Some(mut input) = self.window.state.callbacks.input.take() else {
            return Err(UiaProvider::unavailable());
        };
        input(PlatformInput::SemanticAction(request));
        self.window.state.callbacks.input.set(Some(input));
        let code = result.get();
        if code == 0 {
            Ok(())
        } else {
            Err(uia_error(code))
        }
    }
}

#[allow(non_snake_case)]
impl IRawElementProviderSimple_Impl for UiaProvider_Impl {
    fn ProviderOptions(&self) -> windows::core::Result<ProviderOptions> {
        Ok(ProviderOptions_ClientSideProvider)
    }

    fn GetPatternProvider(
        &self,
        patternid: UIA_PATTERN_ID,
    ) -> windows::core::Result<windows::core::IUnknown> {
        let node = self.node();
        // PlainUI patch: cells live under row intermediaries, so
        // the Grid pattern is offered when any *descendant* grid
        // item belongs to this element (header items included:
        // a header-only grid still reports its columns).
        let has_grid_children =
            !UiaProvider::grid_descendant_indices(&self.snapshot, self.index).is_empty();
        let supported = patternid == UIA_InvokePatternId && node.has_invoke
            || patternid == UIA_TogglePatternId && node.toggle_state.is_some()
            || patternid == UIA_SelectionItemPatternId && node.is_selected.is_some()
            || patternid == UIA_ExpandCollapsePatternId && node.has_expand_collapse
            || patternid == UIA_ValuePatternId && node.value_text.is_some()
            || patternid == UIA_RangeValuePatternId && node.range_value.is_some()
            || patternid == UIA_TextPatternId && node.text.is_some()
            || patternid == UIA_ScrollPatternId && node.scroll.is_some()
            || patternid == UIA_ScrollItemPatternId && node.scroll_container.is_some()
            || patternid == UIA_SelectionPatternId && node.has_selection_container
            || patternid == UIA_GridPatternId && has_grid_children
            // PlainUI patch: header cells carry row = -1 in the
            // source metadata; UIA grid indices are 0-based, so
            // they do not expose GridItem (still reachable via
            // fragment navigation). Body cells (row >= 0) map 1:1.
            || patternid == UIA_GridItemPatternId
                && node
                    .grid
                    .is_some_and(|grid| grid.row >= 0 && grid.column >= 0);
        if supported {
            Ok(UiaProvider {
                window: self.window.clone(),
                snapshot: self.snapshot.clone(),
                index: self.index,
            }
            .into())
        } else {
            Err(uia_error(E_INVALIDARG))
        }
    }

    fn GetPropertyValue(
        &self,
        propertyid: UIA_PROPERTY_ID,
    ) -> windows::core::Result<windows::Win32::System::Variant::VARIANT> {
        use windows::Win32::System::Variant::VARIANT;
        let node = self.node();
        let bool_value = |value: bool| -> VARIANT { value.into() };
        Ok(if propertyid == UIA_NamePropertyId {
            let name = if node.is_window_root {
                self.window_title()
            } else {
                node.name.clone()
            };
            VARIANT::from(BSTR::from(name.as_str()))
        } else if propertyid == UIA_ControlTypePropertyId {
            node.control_type.into()
        } else if propertyid == UIA_AutomationIdPropertyId {
            VARIANT::from(BSTR::from(node.automation_id.as_str()))
        } else if propertyid == UIA_ClassNamePropertyId {
            VARIANT::from(BSTR::from(if node.is_window_root {
                "PlainUIWindow"
            } else {
                "PlainUIElement"
            }))
        } else if propertyid == UIA_FrameworkIdPropertyId {
            VARIANT::from(BSTR::from("PlainUI"))
        } else if propertyid == UIA_IsEnabledPropertyId {
            bool_value(node.is_enabled)
        } else if propertyid == UIA_IsKeyboardFocusablePropertyId {
            bool_value(node.is_keyboard_focusable)
        } else if propertyid == UIA_HasKeyboardFocusPropertyId {
            bool_value(node.has_keyboard_focus)
        } else if propertyid == UIA_IsOffscreenPropertyId {
            bool_value(node.is_offscreen)
        } else if propertyid == UIA_IsControlElementPropertyId {
            bool_value(node.is_control_element)
        } else if propertyid == UIA_ValueValuePropertyId {
            match &node.value_text {
                Some(text) => VARIANT::from(BSTR::from(text.as_str())),
                None => VARIANT::default(),
            }
        } else if propertyid == UIA_ValueIsReadOnlyPropertyId {
            bool_value(node.value_text.is_some() && node.value_is_read_only)
        } else if propertyid == UIA_RangeValueValuePropertyId {
            match node.range_value {
                Some((_, _, now, _)) => now.into(),
                None => VARIANT::default(),
            }
        } else if propertyid == UIA_RangeValueMinimumPropertyId {
            match node.range_value {
                Some((min, _, _, _)) => min.into(),
                None => VARIANT::default(),
            }
        } else if propertyid == UIA_RangeValueMaximumPropertyId {
            match node.range_value {
                Some((_, max, _, _)) => max.into(),
                None => VARIANT::default(),
            }
        } else if propertyid == UIA_RangeValueIsReadOnlyPropertyId {
            match node.range_value {
                Some((_, _, _, read_only)) => bool_value(read_only),
                None => bool_value(false),
            }
        } else if propertyid == UIA_ToggleToggleStatePropertyId {
            match node.toggle_state {
                Some(state) => state.into(),
                None => VARIANT::default(),
            }
        } else if propertyid == UIA_ExpandCollapseExpandCollapseStatePropertyId {
            let state = self.expand_collapse_state();
            state.0.into()
        } else if propertyid == UIA_BoundingRectanglePropertyId {
            // VT_R8 safearray [left, top, width, height] in screen
            // physical pixels — consistent with the fragment
            // BoundingRectangle method.
            let rect = self.bounds_rect();
            unsafe { f64_array_variant(&[rect.left, rect.top, rect.width, rect.height]) }
        } else if propertyid == UIA_NativeWindowHandlePropertyId {
            if node.is_window_root {
                (self.window.platform_window_handle.0 as isize as i32).into()
            } else {
                VARIANT::default()
            }
        } else if propertyid == UIA_SelectionItemIsSelectedPropertyId {
            match node.is_selected {
                Some(selected) => bool_value(selected),
                None => VARIANT::default(),
            }
        } else if propertyid == UIA_ScrollHorizontalScrollPercentPropertyId {
            match node.scroll {
                Some(scroll) => {
                    scroll_percent(scroll.offset_x, scroll.viewport_width, scroll.content_width)
                        .into()
                }
                None => VARIANT::default(),
            }
        } else if propertyid == UIA_ScrollVerticalScrollPercentPropertyId {
            match node.scroll {
                Some(scroll) => scroll_percent(
                    scroll.offset_y,
                    scroll.viewport_height,
                    scroll.content_height,
                )
                .into(),
                None => VARIANT::default(),
            }
        } else if propertyid == UIA_ScrollHorizontalViewSizePropertyId {
            match node.scroll {
                Some(scroll) => {
                    view_size_percent(scroll.viewport_width, scroll.content_width).into()
                }
                None => VARIANT::default(),
            }
        } else if propertyid == UIA_ScrollVerticalViewSizePropertyId {
            match node.scroll {
                Some(scroll) => {
                    view_size_percent(scroll.viewport_height, scroll.content_height).into()
                }
                None => VARIANT::default(),
            }
        } else if propertyid == UIA_ScrollHorizontallyScrollablePropertyId {
            match node.scroll {
                Some(scroll) => bool_value(scroll.content_width > scroll.viewport_width),
                None => bool_value(false),
            }
        } else if propertyid == UIA_ScrollVerticallyScrollablePropertyId {
            match node.scroll {
                Some(scroll) => bool_value(scroll.content_height > scroll.viewport_height),
                None => bool_value(false),
            }
        } else if propertyid == UIA_GridItemRowPropertyId {
            match node.grid {
                Some(grid) => grid.row.into(),
                None => VARIANT::default(),
            }
        } else if propertyid == UIA_GridItemColumnPropertyId {
            match node.grid {
                Some(grid) => grid.column.into(),
                None => VARIANT::default(),
            }
        } else if propertyid == UIA_GridItemRowSpanPropertyId {
            match node.grid {
                Some(grid) => grid.row_span.into(),
                None => VARIANT::default(),
            }
        } else if propertyid == UIA_GridItemColumnSpanPropertyId {
            match node.grid {
                Some(grid) => grid.column_span.into(),
                None => VARIANT::default(),
            }
        } else if propertyid == UIA_AriaPropertiesPropertyId {
            // PlainUI patch: AriaProperties publishes the
            // accessibility tree's aria state (aria-current).
            match &node.aria_properties {
                Some(properties) => VARIANT::from(BSTR::from(properties.as_str())),
                None => VARIANT::default(),
            }
        } else {
            VARIANT::default()
        })
    }

    fn HostRawElementProvider(&self) -> windows::core::Result<IRawElementProviderSimple> {
        Err(uia_error(E_NOTIMPL))
    }
}

impl UiaProvider_Impl {
    fn window_title(&self) -> String {
        let mut buffer = [0u16; 512];
        let length = unsafe {
            windows::Win32::UI::WindowsAndMessaging::GetWindowTextW(
                self.window.platform_window_handle,
                &mut buffer,
            )
        };
        String::from_utf16_lossy(&buffer[..length as usize])
    }

    fn expand_collapse_state(&self) -> ExpandCollapseState {
        let node = self.node();
        if !node.has_expand_collapse {
            ExpandCollapseState_LeafNode
        } else if node.is_expanded {
            ExpandCollapseState_Expanded
        } else {
            ExpandCollapseState_Collapsed
        }
    }

    fn navigate_error() -> Error {
        uia_error(E_INVALIDARG)
    }
}

#[allow(non_snake_case)]
impl IRawElementProviderFragment_Impl for UiaProvider_Impl {
    fn Navigate(
        &self,
        direction: NavigateDirection,
    ) -> windows::core::Result<IRawElementProviderFragment> {
        // Navigate within the window's *current* snapshot so
        // providers stay correct across republishes; a removed
        // element reports element-not-available.
        let Some((index, snapshot)) = self.resolve() else {
            return Err(UiaProvider::unavailable());
        };
        let node = snapshot[index].clone();
        let children_of = |parent: usize| -> Vec<usize> {
            snapshot
                .iter()
                .enumerate()
                .filter(|(_, child)| child.parent == Some(parent))
                .map(|(child_index, _)| child_index)
                .collect()
        };
        if direction == NavigateDirection_Parent {
            return match node.parent {
                Some(parent) => Ok(self.provider_in(&snapshot, parent)),
                None => Err(Self::navigate_error()),
            };
        }
        if direction == NavigateDirection_FirstChild {
            return children_of(index)
                .first()
                .map(|&child| Ok(self.provider_in(&snapshot, child)))
                .unwrap_or_else(|| Err(Self::navigate_error()));
        }
        if direction == NavigateDirection_LastChild {
            return children_of(index)
                .last()
                .map(|&child| Ok(self.provider_in(&snapshot, child)))
                .unwrap_or_else(|| Err(Self::navigate_error()));
        }
        // Siblings walk the shared parent's child list.
        let Some(parent) = node.parent else {
            return Err(Self::navigate_error());
        };
        let siblings = children_of(parent);
        let position = siblings
            .iter()
            .position(|&sibling| sibling == index)
            .ok_or_else(Self::navigate_error)?;
        if direction == NavigateDirection_NextSibling {
            siblings
                .get(position + 1)
                .map(|&next| Ok(self.provider_in(&snapshot, next)))
                .unwrap_or_else(|| Err(Self::navigate_error()))
        } else if direction == NavigateDirection_PreviousSibling {
            if position == 0 {
                Err(Self::navigate_error())
            } else {
                Ok(self.provider_in(&snapshot, siblings[position - 1]))
            }
        } else {
            Err(Self::navigate_error())
        }
    }

    fn GetRuntimeId(&self) -> windows::core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        // Stable per automation id (path key): survives snapshot
        // republishes and sibling insertions.
        let automation_id = &self.snapshot[self.index].automation_id;
        let primary = fnv1a(automation_id);
        let secondary = fnv1a(&format!("{automation_id}::plainui-window"));
        Ok(unsafe { i32_safearray(&[primary, secondary]) })
    }

    fn BoundingRectangle(&self) -> windows::core::Result<UiaRect> {
        Ok(self.bounds_rect())
    }

    fn GetEmbeddedFragmentRoots(
        &self,
    ) -> windows::core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        // No embedded fragment roots in the PlainUI tree.
        Ok(unsafe { unknown_safearray(&[]) })
    }

    fn SetFocus(&self) -> windows::core::Result<()> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        if !node.is_keyboard_focusable {
            return Err(uia_error(E_ACCESSDENIED));
        }
        self.dispatch_semantic(SemanticActionKind::Focus, None, None, None)
    }

    fn FragmentRoot(&self) -> windows::core::Result<IRawElementProviderFragmentRoot> {
        // Every UiaProvider carries the FragmentRoot interface.
        Ok(UiaProvider {
            window: self.window.clone(),
            snapshot: self.snapshot.clone(),
            index: 0,
        }
        .into())
    }
}

#[allow(non_snake_case)]
impl IRawElementProviderFragmentRoot_Impl for UiaProvider_Impl {
    fn ElementProviderFromPoint(
        &self,
        x: f64,
        y: f64,
    ) -> windows::core::Result<IRawElementProviderFragment> {
        let (_origin_x, _origin_y, scale) = self.screen_origin();
        let logical = point(
            px(((x - _origin_x) / f64::from(scale)) as f32),
            px(((y - _origin_y) / f64::from(scale)) as f32),
        );
        // Deepest (last registered) node under the point wins,
        // matching paint order for overlapping elements. Tested
        // against the current snapshot, not the pinned one.
        let current = self.window.state.uia_snapshot.borrow().clone();
        for index in (0..current.len()).rev() {
            if current[index].bounds.contains(&logical) {
                return Ok(self.provider_in(&current, index));
            }
        }
        Ok(self.provider_in(&current, 0))
    }

    fn GetFocus(&self) -> windows::core::Result<IRawElementProviderFragment> {
        let current = self.window.state.uia_snapshot.borrow().clone();
        for (index, node) in current.iter().enumerate() {
            if node.has_keyboard_focus {
                return Ok(self.provider_in(&current, index));
            }
        }
        Ok(self.provider_in(&current, 0))
    }
}

#[allow(non_snake_case)]
impl IInvokeProvider_Impl for UiaProvider_Impl {
    fn Invoke(&self) -> windows::core::Result<()> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        if !node.has_invoke {
            return Err(uia_error(E_INVALIDARG));
        }
        self.dispatch_semantic(SemanticActionKind::Invoke, None, None, None)
    }
}

#[allow(non_snake_case)]
impl IToggleProvider_Impl for UiaProvider_Impl {
    fn Toggle(&self) -> windows::core::Result<()> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        if node.toggle_state.is_none() {
            return Err(uia_error(E_INVALIDARG));
        }
        self.dispatch_semantic(SemanticActionKind::Toggle, None, None, None)
    }

    fn ToggleState(&self) -> windows::core::Result<ToggleState> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        Ok(match node.toggle_state {
            Some(1) => ToggleState_On,
            Some(2) => ToggleState_Indeterminate,
            Some(_) => ToggleState_Off,
            None => return Err(uia_error(E_INVALIDARG)),
        })
    }
}

#[allow(non_snake_case)]
impl ISelectionItemProvider_Impl for UiaProvider_Impl {
    fn Select(&self) -> windows::core::Result<()> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        if node.is_selected.is_none() {
            return Err(uia_error(E_INVALIDARG));
        }
        self.dispatch_semantic(SemanticActionKind::Select, None, None, None)
    }

    fn AddToSelection(&self) -> windows::core::Result<()> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        if node.is_selected.is_none() {
            return Err(uia_error(E_INVALIDARG));
        }
        self.dispatch_semantic(SemanticActionKind::AddToSelection, None, None, None)
    }

    fn RemoveFromSelection(&self) -> windows::core::Result<()> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        if node.is_selected.is_none() {
            return Err(uia_error(E_INVALIDARG));
        }
        self.dispatch_semantic(SemanticActionKind::RemoveFromSelection, None, None, None)
    }

    fn IsSelected(&self) -> windows::core::Result<windows::core::BOOL> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        match node.is_selected {
            Some(selected) => Ok(selected.into()),
            None => Err(uia_error(E_INVALIDARG)),
        }
    }

    fn SelectionContainer(&self) -> windows::core::Result<IRawElementProviderSimple> {
        let (index, snapshot) = self.resolve().ok_or_else(UiaProvider::unavailable)?;
        let parent = snapshot[index].parent.unwrap_or(0);
        Ok(UiaProvider {
            window: self.window.clone(),
            snapshot,
            index: parent,
        }
        .into())
    }
}

#[allow(non_snake_case)]
impl IExpandCollapseProvider_Impl for UiaProvider_Impl {
    fn Expand(&self) -> windows::core::Result<()> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        if !node.has_expand_collapse {
            return Err(uia_error(E_INVALIDARG));
        }
        if node.is_expanded {
            return Ok(());
        }
        self.dispatch_semantic(SemanticActionKind::Expand, None, None, None)
    }

    fn Collapse(&self) -> windows::core::Result<()> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        if !node.has_expand_collapse {
            return Err(uia_error(E_INVALIDARG));
        }
        if !node.is_expanded {
            return Ok(());
        }
        self.dispatch_semantic(SemanticActionKind::Collapse, None, None, None)
    }

    fn ExpandCollapseState(&self) -> windows::core::Result<ExpandCollapseState> {
        Ok(self.expand_collapse_state())
    }
}

fn pcwstr_to_string(value: PCWSTR) -> String {
    let mut units = Vec::new();
    let mut cursor = value.0;
    while !cursor.is_null() {
        let unit = unsafe { *cursor };
        if unit == 0 {
            break;
        }
        units.push(unit);
        cursor = unsafe { cursor.add(1) };
    }
    String::from_utf16_lossy(&units)
}

#[allow(non_snake_case)]
impl IValueProvider_Impl for UiaProvider_Impl {
    fn SetValue(&self, val: &PCWSTR) -> windows::core::Result<()> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        if node.value_text.is_none() {
            return Err(uia_error(E_INVALIDARG));
        }
        if node.value_is_read_only {
            return Err(uia_error(E_ACCESSDENIED));
        }
        let text = pcwstr_to_string(*val);
        self.dispatch_semantic(SemanticActionKind::SetValue, None, None, Some(text))
    }

    fn Value(&self) -> windows::core::Result<BSTR> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        match &node.value_text {
            Some(text) => Ok(BSTR::from(text.as_str())),
            None => Err(uia_error(E_INVALIDARG)),
        }
    }

    fn IsReadOnly(&self) -> windows::core::Result<windows::core::BOOL> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        match &node.value_text {
            Some(_) => Ok(node.value_is_read_only.into()),
            None => Err(uia_error(E_INVALIDARG)),
        }
    }
}

#[allow(non_snake_case)]
impl IRangeValueProvider_Impl for UiaProvider_Impl {
    fn SetValue(&self, val: f64) -> windows::core::Result<()> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        let Some((min, max, _now, read_only)) = node.range_value else {
            return Err(uia_error(E_INVALIDARG));
        };
        if read_only {
            return Err(uia_error(E_ACCESSDENIED));
        }
        let _ = (min, max);
        self.dispatch_semantic(SemanticActionKind::SetValue, Some(val), None, None)
    }

    fn Value(&self) -> windows::core::Result<f64> {
        match self.node().range_value {
            Some((_, _, now, _)) => Ok(now),
            None => Err(uia_error(E_INVALIDARG)),
        }
    }

    fn IsReadOnly(&self) -> windows::core::Result<windows::core::BOOL> {
        match self.node().range_value {
            Some((_, _, _, read_only)) => Ok(read_only.into()),
            None => Err(uia_error(E_INVALIDARG)),
        }
    }

    fn Maximum(&self) -> windows::core::Result<f64> {
        match self.node().range_value {
            Some((_, max, _, _)) => Ok(max),
            None => Err(uia_error(E_INVALIDARG)),
        }
    }

    fn Minimum(&self) -> windows::core::Result<f64> {
        match self.node().range_value {
            Some((min, _, _, _)) => Ok(min),
            None => Err(uia_error(E_INVALIDARG)),
        }
    }

    fn LargeChange(&self) -> windows::core::Result<f64> {
        match self.node().range_value {
            // The snapshot carries no step model; decimate the span.
            Some((min, max, _, _)) => Ok((max - min) / 10.0),
            None => Err(uia_error(E_INVALIDARG)),
        }
    }

    fn SmallChange(&self) -> windows::core::Result<f64> {
        match self.node().range_value {
            Some((min, max, _, _)) => Ok((max - min) / 100.0),
            None => Err(uia_error(E_INVALIDARG)),
        }
    }
}

/// Dispatch a semantic action for an arbitrary automation id
/// (shared by the text-range provider).
fn dispatch_for(
    window: &Rc<WindowsWindowInner>,
    automation_id: &str,
    kind: SemanticActionKind,
    value: Option<f64>,
    value2: Option<f64>,
    text: Option<String>,
) -> windows::core::Result<()> {
    let current = window.state.uia_snapshot.borrow().clone();
    if !current
        .iter()
        .any(|node| node.automation_id == automation_id)
    {
        return Err(UiaProvider::unavailable());
    }
    let result = std::rc::Rc::new(std::cell::Cell::new(0x8004_0201u32 as i32));
    let request = SemanticActionRequest {
        automation_id: automation_id.to_owned(),
        kind,
        value,
        value2,
        text,
        result: result.clone(),
    };
    let Some(mut input) = window.state.callbacks.input.take() else {
        return Err(UiaProvider::unavailable());
    };
    input(PlatformInput::SemanticAction(request));
    window.state.callbacks.input.set(Some(input));
    let code = result.get();
    if code == 0 {
        Ok(())
    } else {
        Err(uia_error(code))
    }
}

fn utf16_len(text: &str) -> i32 {
    text.encode_utf16().count() as i32
}

fn utf16_offset_at_utf8(text: &str, offset: usize) -> i32 {
    let clamped = offset.min(text.len());
    let boundary = if text.is_char_boundary(clamped) {
        clamped
    } else {
        text[..clamped]
            .char_indices()
            .next_back()
            .map_or(0, |(index, _)| index)
    };
    text[..boundary].encode_utf16().count() as i32
}

fn utf8_offset_at_utf16(text: &str, utf16_offset: i32) -> usize {
    let target = utf16_offset.max(0) as usize;
    let mut units = 0usize;
    for (index, ch) in text.char_indices() {
        if units >= target {
            return index;
        }
        units += ch.len_utf16();
    }
    text.len()
}

/// Sorted UTF-16 boundary offsets for a text unit. Character =
/// grapheme clusters; Word = word/non-word transitions; Line/
/// Paragraph/Page = newline boundaries (Page is documented as
/// line-based here — no page geometry in the snapshot);
/// Format/Document = whole document.
fn unit_boundaries(unit: TextUnit, text: &str) -> Vec<i32> {
    let len = utf16_len(text);
    let mut boundaries = vec![0, len];
    if unit == TextUnit_Character {
        // Grapheme-cluster approximation without a segmentation
        // dependency: boundaries before every char except
        // combining marks, variation selectors, emoji modifiers,
        // the char after ZWJ, paired regional indicators, and
        // LF after CR.
        let mut utf16 = 0i32;
        let mut previous: Option<char> = None;
        let mut regional_indicator_run = 0usize;
        for ch in text.chars() {
            let code = ch as u32;
            let is_regional = (0x1F1E6..=0x1F1FF).contains(&code);
            let no_boundary = (0x0300..=0x036F).contains(&code)
                || (0x1AB0..=0x1AFF).contains(&code)
                || (0x1DC0..=0x1DFF).contains(&code)
                || (0x20D0..=0x20FF).contains(&code)
                || (0xFE20..=0xFE2F).contains(&code)
                || (0xFE00..=0xFE0F).contains(&code)
                || (0xE0100..=0xE01EF).contains(&code)
                || (0x1F3FB..=0x1F3FF).contains(&code)
                || previous == Some('\u{200D}')
                || code == 0x200D
                || (previous == Some('\r') && ch == '\n')
                || (is_regional && regional_indicator_run % 2 == 1);
            if utf16 > 0 && !no_boundary {
                boundaries.push(utf16);
            }
            if is_regional {
                regional_indicator_run += 1;
            } else {
                regional_indicator_run = 0;
            }
            previous = Some(ch);
            utf16 += ch.len_utf16() as i32;
        }
    } else if unit == TextUnit_Word {
        let is_word = |ch: char| ch.is_alphanumeric() || ch == '_';
        let mut utf16 = 0i32;
        let mut previous: Option<bool> = None;
        for ch in text.chars() {
            let word = is_word(ch);
            if previous == Some(true) && !word {
                boundaries.push(utf16);
            }
            if previous == Some(false) && word {
                boundaries.push(utf16);
            }
            previous = Some(word);
            utf16 += ch.len_utf16() as i32;
        }
    } else if unit == TextUnit_Line || unit == TextUnit_Paragraph || unit == TextUnit_Page {
        let mut utf16 = 0i32;
        for ch in text.chars() {
            utf16 += ch.len_utf16() as i32;
            if ch == '\n' {
                boundaries.push(utf16);
            }
        }
    }
    boundaries.sort_unstable();
    boundaries.dedup();
    boundaries
}

/// Move `pos` by `count` unit boundaries; returns (new pos, units moved).
fn step_boundaries(boundaries: &[i32], mut pos: i32, count: i32) -> (i32, i32) {
    let mut moved = 0i32;
    if count > 0 {
        for _ in 0..count {
            match boundaries.iter().find(|&&boundary| boundary > pos) {
                Some(&next) => {
                    pos = next;
                    moved += 1;
                }
                None => break,
            }
        }
    } else if count < 0 {
        for _ in 0..count.unsigned_abs() {
            match boundaries.iter().rev().find(|&&boundary| boundary < pos) {
                Some(&prev) => {
                    pos = prev;
                    moved -= 1;
                }
                None => break,
            }
        }
    }
    (pos, moved)
}

#[allow(non_snake_case)]
impl ITextProvider_Impl for UiaProvider_Impl {
    fn GetSelection(&self) -> windows::core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        let automation_id = node.automation_id.clone();
        let selected = node.text_selection_utf16;
        let ranges: Vec<windows::core::IUnknown> = match selected {
            Some((start, end)) => {
                let range: ITextRangeProvider = UiaTextRangeProvider {
                    window: self.window.clone(),
                    snapshot: self.snapshot.clone(),
                    automation_id,
                    start: std::cell::Cell::new(start),
                    end: std::cell::Cell::new(end),
                }
                .into();
                vec![range.into()]
            }
            None => Vec::new(),
        };
        Ok(unsafe { unknown_safearray(&ranges) })
    }

    fn GetVisibleRanges(
        &self,
    ) -> windows::core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        if node.is_offscreen {
            return Ok(unsafe { unknown_safearray(&[]) });
        }
        let range: ITextRangeProvider = UiaTextRangeProvider {
            window: self.window.clone(),
            snapshot: self.snapshot.clone(),
            automation_id: node.automation_id.clone(),
            start: std::cell::Cell::new(0),
            end: std::cell::Cell::new(utf16_len(node.text.as_deref().unwrap_or_default())),
        }
        .into();
        let ranges: Vec<windows::core::IUnknown> = vec![range.into()];
        Ok(unsafe { unknown_safearray(&ranges) })
    }

    fn RangeFromChild(
        &self,
        childelement: windows::core::Ref<'_, IRawElementProviderSimple>,
    ) -> windows::core::Result<ITextRangeProvider> {
        let child = childelement.ok()?;
        let id_value = unsafe { child.GetPropertyValue(UIA_AutomationIdPropertyId)? };
        let id_string = variant_bstr_string(&id_value).ok_or_else(|| uia_error(E_INVALIDARG))?;
        let current = self.window.state.uia_snapshot.borrow().clone();
        let Some(child_node) = current.iter().find(|node| node.automation_id == id_string) else {
            return Err(uia_error(E_INVALIDARG));
        };
        if child_node.text.is_none() {
            return Err(uia_error(E_INVALIDARG));
        }
        Ok(UiaTextRangeProvider {
            window: self.window.clone(),
            snapshot: current.clone(),
            automation_id: id_string,
            start: std::cell::Cell::new(0),
            end: std::cell::Cell::new(utf16_len(child_node.text.as_deref().unwrap_or_default())),
        }
        .into())
    }

    fn RangeFromPoint(&self, point: &UiaPoint) -> windows::core::Result<ITextRangeProvider> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        let text = node.text.clone().unwrap_or_default();
        let (origin_x, origin_y, scale) = self.screen_origin();
        let logical_x = (point.x - origin_x) / f64::from(scale);
        let width = f64::from(f32::from(node.bounds.size.width));
        // Single-line proportional mapping; multiline geometry is
        // not in the snapshot, so multi-line documents anchor at
        // the document start (documented limitation).
        let offset = if !text.contains('\n') && width > 0.0 {
            let local = logical_x - f64::from(f32::from(node.bounds.origin.x));
            let fraction = (local / width).clamp(0.0, 1.0);
            (fraction * f64::from(utf16_len(&text))) as i32
        } else {
            0
        };
        let _ = origin_y;
        Ok(UiaTextRangeProvider {
            window: self.window.clone(),
            snapshot: self.snapshot.clone(),
            automation_id: node.automation_id.clone(),
            start: std::cell::Cell::new(offset),
            end: std::cell::Cell::new(offset),
        }
        .into())
    }

    fn DocumentRange(&self) -> windows::core::Result<ITextRangeProvider> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        let text = node.text.clone().unwrap_or_default();
        Ok(UiaTextRangeProvider {
            window: self.window.clone(),
            snapshot: self.snapshot.clone(),
            automation_id: node.automation_id.clone(),
            start: std::cell::Cell::new(0),
            end: std::cell::Cell::new(utf16_len(&text)),
        }
        .into())
    }

    fn SupportedTextSelection(&self) -> windows::core::Result<SupportedTextSelection> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        Ok(if node.text_selection_utf16.is_some() {
            SupportedTextSelection_Single
        } else {
            SupportedTextSelection_None
        })
    }
}

#[implement(ITextRangeProvider)]
struct UiaTextRangeProvider {
    window: Rc<WindowsWindowInner>,
    snapshot: Arc<Vec<UiaSnapshotNode>>,
    automation_id: String,
    start: std::cell::Cell<i32>,
    end: std::cell::Cell<i32>,
}

impl UiaTextRangeProvider {
    fn resolve_node(&self) -> Option<UiaSnapshotNode> {
        let current = self.window.state.uia_snapshot.borrow().clone();
        current
            .iter()
            .find(|node| node.automation_id == self.automation_id)
            .cloned()
    }

    fn text(&self) -> Option<String> {
        self.resolve_node()?.text
    }

    fn normalized(&self, len: i32) -> (i32, i32) {
        let mut start = self.start.get().clamp(0, len);
        let mut end = self.end.get().clamp(0, len);
        if start > end {
            std::mem::swap(&mut start, &mut end);
        }
        (start, end)
    }

    fn set_range(&self, start: i32, end: i32) {
        self.start.set(start);
        self.end.set(end);
    }

    fn other_endpoints(
        other: &windows::core::Ref<'_, ITextRangeProvider>,
    ) -> Option<(String, i32, i32)> {
        // Probe-based readout (works for foreign providers too):
        // clone the range, walk each endpoint to the document
        // edge counting character steps. O(n) per call — compare
        // operations are client-paced, not per-frame.
        let interface = other.ok().ok()?;
        let (enclosing, probe, text_len) = unsafe {
            let enclosing: IRawElementProviderSimple = interface.GetEnclosingElement().ok()?;
            let probe = interface.Clone().ok()?;
            let text_len = interface.GetText(i32::MAX).ok()?.len() as i32;
            (enclosing, probe, text_len)
        };
        let id_value = unsafe {
            enclosing
                .GetPropertyValue(UIA_AutomationIdPropertyId)
                .ok()?
        };
        let automation_id = variant_bstr_string(&id_value)?;
        let mut start_steps = 0i32;
        loop {
            let moved = unsafe {
                probe
                    .MoveEndpointByUnit(TextPatternRangeEndpoint_Start, TextUnit_Character, -1)
                    .ok()?
            };
            if moved == 0 {
                break;
            }
            start_steps += moved;
            if start_steps > text_len {
                break;
            }
        }
        let mut end_steps = 0i32;
        loop {
            let moved = unsafe {
                probe
                    .MoveEndpointByUnit(TextPatternRangeEndpoint_End, TextUnit_Character, 1)
                    .ok()?
            };
            if moved == 0 {
                break;
            }
            end_steps += moved;
            if end_steps > text_len {
                break;
            }
        }
        Some((automation_id, start_steps, text_len - end_steps))
    }
}

#[allow(non_snake_case)]
impl ITextRangeProvider_Impl for UiaTextRangeProvider_Impl {
    fn Clone(&self) -> windows::core::Result<ITextRangeProvider> {
        Ok(UiaTextRangeProvider {
            window: self.window.clone(),
            snapshot: self.snapshot.clone(),
            automation_id: self.automation_id.clone(),
            start: std::cell::Cell::new(self.start.get()),
            end: std::cell::Cell::new(self.end.get()),
        }
        .into())
    }

    fn Compare(
        &self,
        range: windows::core::Ref<'_, ITextRangeProvider>,
    ) -> windows::core::Result<windows::core::BOOL> {
        let Some((other_id, other_start, other_end)) =
            UiaTextRangeProvider::other_endpoints(&range)
        else {
            return Err(uia_error(E_INVALIDARG));
        };
        Ok((other_id == self.automation_id
            && other_start == self.start.get()
            && other_end == self.end.get())
        .into())
    }

    fn CompareEndpoints(
        &self,
        endpoint: TextPatternRangeEndpoint,
        targetrange: windows::core::Ref<'_, ITextRangeProvider>,
        targetendpoint: TextPatternRangeEndpoint,
    ) -> windows::core::Result<i32> {
        let Some((other_id, other_start, other_end)) =
            UiaTextRangeProvider::other_endpoints(&targetrange)
        else {
            return Err(uia_error(E_INVALIDARG));
        };
        if other_id != self.automation_id {
            return Err(uia_error(E_INVALIDARG));
        }
        let mine = if endpoint == TextPatternRangeEndpoint_Start {
            self.start.get()
        } else {
            self.end.get()
        };
        let theirs = if targetendpoint == TextPatternRangeEndpoint_Start {
            other_start
        } else {
            other_end
        };
        Ok(mine.cmp(&theirs) as i32)
    }

    fn ExpandToEnclosingUnit(&self, unit: TextUnit) -> windows::core::Result<()> {
        let Some(text) = self.text() else {
            return Err(UiaProvider::unavailable());
        };
        let boundaries = unit_boundaries(unit, &text);
        let len = utf16_len(&text);
        let (start, end) = self.normalized(len);
        let new_start = boundaries
            .iter()
            .rev()
            .find(|&&boundary| boundary <= start)
            .copied()
            .unwrap_or(0);
        let new_end = boundaries
            .iter()
            .find(|&&boundary| boundary >= end)
            .copied()
            .unwrap_or(len);
        self.set_range(new_start, new_end);
        Ok(())
    }

    fn FindAttribute(
        &self,
        _attributeid: UIA_TEXTATTRIBUTE_ID,
        _val: &windows::Win32::System::Variant::VARIANT,
        _backward: windows::core::BOOL,
    ) -> windows::core::Result<ITextRangeProvider> {
        // Text attributes are not modelled in the snapshot.
        Err(uia_error(E_INVALIDARG))
    }

    fn FindText(
        &self,
        text: &BSTR,
        backward: windows::core::BOOL,
        ignorecase: windows::core::BOOL,
    ) -> windows::core::Result<ITextRangeProvider> {
        let Some(document) = self.text() else {
            return Err(UiaProvider::unavailable());
        };
        let needle = text.to_string();
        if needle.is_empty() {
            return Err(uia_error(E_INVALIDARG));
        }
        let document_chars: Vec<char> = document.chars().collect();
        let needle_chars: Vec<char> = needle.chars().collect();
        let matches_at = |start: usize| -> bool {
            if start + needle_chars.len() > document_chars.len() {
                return false;
            }
            document_chars[start..start + needle_chars.len()]
                .iter()
                .zip(&needle_chars)
                .all(|(a, b)| {
                    if ignorecase.as_bool() {
                        a.to_lowercase().eq(b.to_lowercase())
                    } else {
                        a == b
                    }
                })
        };
        let len = utf16_len(&document);
        let (range_start, _range_end) = self.normalized(len);
        let char_start = utf8_offset_at_utf16(&document, range_start);
        let char_index_of = |byte: usize| document[..byte].chars().count();
        let found_char = if backward.as_bool() {
            let from = char_index_of(char_start).saturating_sub(needle_chars.len());
            (0..=from).rev().find(|&index| matches_at(index))
        } else {
            (char_index_of(char_start)..document_chars.len()).find(|&index| matches_at(index))
        };
        let Some(found_char) = found_char else {
            return Err(uia_error(E_INVALIDARG));
        };
        let byte_at = |char_index: usize| -> usize {
            document
                .char_indices()
                .nth(char_index)
                .map_or(document.len(), |(index, _)| index)
        };
        let start_byte = byte_at(found_char);
        let end_byte = byte_at(found_char + needle_chars.len());
        Ok(UiaTextRangeProvider {
            window: self.window.clone(),
            snapshot: self.snapshot.clone(),
            automation_id: self.automation_id.clone(),
            start: std::cell::Cell::new(utf16_offset_at_utf8(&document, start_byte)),
            end: std::cell::Cell::new(utf16_offset_at_utf8(&document, end_byte)),
        }
        .into())
    }

    fn GetAttributeValue(
        &self,
        _attributeid: UIA_TEXTATTRIBUTE_ID,
    ) -> windows::core::Result<windows::Win32::System::Variant::VARIANT> {
        Err(uia_error(E_INVALIDARG))
    }

    fn GetBoundingRectangles(
        &self,
    ) -> windows::core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        let Some(node) = self.resolve_node() else {
            return Err(UiaProvider::unavailable());
        };
        // Node-level geometry (snapshot carries no per-line rects).
        let provider = UiaProvider {
            window: self.window.clone(),
            snapshot: self.snapshot.clone(),
            index: 0,
        };
        let _ = provider;
        let (origin_x, origin_y, scale) = {
            let scale = self.window.state.scale_factor.get();
            let mut point = windows::Win32::Foundation::POINT { x: 0, y: 0 };
            unsafe {
                let _ = ClientToScreen(self.window.platform_window_handle, &mut point);
            }
            (f64::from(point.x), f64::from(point.y), scale)
        };
        let bounds = node.bounds;
        let values = [
            origin_x + f64::from(f32::from(bounds.origin.x)) * f64::from(scale),
            origin_y + f64::from(f32::from(bounds.origin.y)) * f64::from(scale),
            f64::from(f32::from(bounds.size.width)) * f64::from(scale),
            f64::from(f32::from(bounds.size.height)) * f64::from(scale),
        ];
        use windows::Win32::System::Ole::{
            SafeArrayAccessData, SafeArrayCreateVector, SafeArrayUnaccessData,
        };
        use windows::Win32::System::Variant::VT_R8;
        unsafe {
            let array = SafeArrayCreateVector(VT_R8, 0, 4);
            if array.is_null() {
                return Err(uia_error(E_INVALIDARG));
            }
            let mut data: *mut core::ffi::c_void = std::ptr::null_mut();
            if SafeArrayAccessData(array, &mut data).is_ok() && !data.is_null() {
                let out = data as *mut f64;
                for (index, value) in values.iter().enumerate() {
                    *out.add(index) = *value;
                }
                let _ = SafeArrayUnaccessData(array);
            }
            Ok(array)
        }
    }

    fn GetEnclosingElement(&self) -> windows::core::Result<IRawElementProviderSimple> {
        let current = self.window.state.uia_snapshot.borrow().clone();
        let Some(index) = current
            .iter()
            .position(|node| node.automation_id == self.automation_id)
        else {
            return Err(UiaProvider::unavailable());
        };
        Ok(UiaProvider {
            window: self.window.clone(),
            snapshot: current,
            index,
        }
        .into())
    }

    fn GetText(&self, maxlength: i32) -> windows::core::Result<BSTR> {
        let Some(text) = self.text() else {
            return Err(UiaProvider::unavailable());
        };
        let len = utf16_len(&text);
        let (start, end) = self.normalized(len);
        let start_byte = utf8_offset_at_utf16(&text, start);
        let mut end_byte = utf8_offset_at_utf16(&text, end);
        if maxlength > 0 {
            let max_end = utf8_offset_at_utf16(&text, start + maxlength);
            end_byte = end_byte.min(max_end);
        }
        Ok(BSTR::from(text[start_byte..end_byte].to_string().as_str()))
    }

    fn Move(&self, unit: TextUnit, count: i32) -> windows::core::Result<i32> {
        let Some(text) = self.text() else {
            return Err(UiaProvider::unavailable());
        };
        let boundaries = unit_boundaries(unit, &text);
        let len = utf16_len(&text);
        let (start, end) = self.normalized(len);
        let (new_start, moved) = step_boundaries(&boundaries, start, count);
        let shift = new_start - start;
        let mut new_end = end + shift;
        let mut adjusted_start = new_start;
        if new_end > len {
            let overflow = new_end - len;
            new_end = len;
            adjusted_start -= overflow;
        }
        self.set_range(adjusted_start, new_end);
        Ok(moved)
    }

    fn MoveEndpointByUnit(
        &self,
        endpoint: TextPatternRangeEndpoint,
        unit: TextUnit,
        count: i32,
    ) -> windows::core::Result<i32> {
        let Some(text) = self.text() else {
            return Err(UiaProvider::unavailable());
        };
        let boundaries = unit_boundaries(unit, &text);
        let len = utf16_len(&text);
        let (start, end) = self.normalized(len);
        if endpoint == TextPatternRangeEndpoint_Start {
            let (new_start, moved) = step_boundaries(&boundaries, start, count);
            let new_end = end.max(new_start);
            self.set_range(new_start, new_end);
            Ok(moved)
        } else {
            let (new_end, moved) = step_boundaries(&boundaries, end, count);
            let new_start = start.min(new_end);
            self.set_range(new_start, new_end);
            Ok(moved)
        }
    }

    fn MoveEndpointByRange(
        &self,
        endpoint: TextPatternRangeEndpoint,
        targetrange: windows::core::Ref<'_, ITextRangeProvider>,
        targetendpoint: TextPatternRangeEndpoint,
    ) -> windows::core::Result<()> {
        let Some((other_id, other_start, other_end)) =
            UiaTextRangeProvider::other_endpoints(&targetrange)
        else {
            return Err(uia_error(E_INVALIDARG));
        };
        if other_id != self.automation_id {
            return Err(uia_error(E_INVALIDARG));
        }
        let target_pos = if targetendpoint == TextPatternRangeEndpoint_Start {
            other_start
        } else {
            other_end
        };
        let (start, end) = (self.start.get(), self.end.get());
        if endpoint == TextPatternRangeEndpoint_Start {
            self.set_range(target_pos, end.max(target_pos));
        } else {
            self.set_range(start.min(target_pos), target_pos);
        }
        Ok(())
    }

    fn Select(&self) -> windows::core::Result<()> {
        let node = self.resolve_node().ok_or_else(UiaProvider::unavailable)?;
        let text = node.text.clone().unwrap_or_default();
        let len = utf16_len(&text);
        let (start, end) = self.normalized(len);
        dispatch_for(
            &self.window,
            &self.automation_id,
            SemanticActionKind::SetTextSelection,
            Some(f64::from(utf8_offset_at_utf16(&text, start) as i32)),
            Some(f64::from(utf8_offset_at_utf16(&text, end) as i32)),
            None,
        )
    }

    fn AddToSelection(&self) -> windows::core::Result<()> {
        // Single-selection text model: adding selects this range.
        self.Select()
    }

    fn RemoveFromSelection(&self) -> windows::core::Result<()> {
        Err(uia_error(E_INVALIDARG))
    }

    fn ScrollIntoView(&self, _aligntotop: windows::core::BOOL) -> windows::core::Result<()> {
        let Some(node) = self.resolve_node() else {
            return Err(UiaProvider::unavailable());
        };
        match node.scroll_container {
            Some(container_index) => {
                let current = self.window.state.uia_snapshot.borrow().clone();
                let Some(container) = current.get(container_index) else {
                    return Err(UiaProvider::unavailable());
                };
                dispatch_for(
                    &self.window,
                    &container.automation_id.clone(),
                    SemanticActionKind::ScrollIntoView,
                    None,
                    None,
                    Some(self.automation_id.clone()),
                )
            }
            None => Ok(()),
        }
    }

    fn GetChildren(&self) -> windows::core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        Ok(unsafe { unknown_safearray(&[]) })
    }
}

#[allow(non_snake_case)]
impl IScrollProvider_Impl for UiaProvider_Impl {
    fn Scroll(
        &self,
        horizontalamount: ScrollAmount,
        verticalamount: ScrollAmount,
    ) -> windows::core::Result<()> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        let Some(scroll) = node.scroll else {
            return Err(uia_error(E_INVALIDARG));
        };
        let adjust = |amount: ScrollAmount, current: f64, viewport: f64, content: f64| {
            let span = (content - viewport).max(0.0);
            let delta = if amount == ScrollAmount_NoAmount {
                0.0
            } else if amount == ScrollAmount_SmallDecrement {
                -span * 0.05
            } else if amount == ScrollAmount_SmallIncrement {
                span * 0.05
            } else if amount == ScrollAmount_LargeDecrement {
                -span * 0.5
            } else {
                span * 0.5
            };
            scroll_percent(current + delta, viewport, content)
        };
        let h = if horizontalamount == ScrollAmount_NoAmount {
            None
        } else {
            Some(adjust(
                horizontalamount,
                scroll.offset_x,
                scroll.viewport_width,
                scroll.content_width,
            ))
        };
        let v = if verticalamount == ScrollAmount_NoAmount {
            None
        } else {
            Some(adjust(
                verticalamount,
                scroll.offset_y,
                scroll.viewport_height,
                scroll.content_height,
            ))
        };
        self.dispatch_semantic(SemanticActionKind::ScrollTo, h, v, None)
    }

    fn SetScrollPercent(
        &self,
        horizontalpercent: f64,
        verticalpercent: f64,
    ) -> windows::core::Result<()> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        if node.scroll.is_none() {
            return Err(uia_error(E_INVALIDARG));
        }
        self.dispatch_semantic(
            SemanticActionKind::ScrollTo,
            (horizontalpercent >= 0.0).then_some(horizontalpercent),
            (verticalpercent >= 0.0).then_some(verticalpercent),
            None,
        )
    }

    fn HorizontalScrollPercent(&self) -> windows::core::Result<f64> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        match node.scroll {
            Some(scroll) => Ok(scroll_percent(
                scroll.offset_x,
                scroll.viewport_width,
                scroll.content_width,
            )),
            None => Err(uia_error(E_INVALIDARG)),
        }
    }

    fn VerticalScrollPercent(&self) -> windows::core::Result<f64> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        match node.scroll {
            Some(scroll) => Ok(scroll_percent(
                scroll.offset_y,
                scroll.viewport_height,
                scroll.content_height,
            )),
            None => Err(uia_error(E_INVALIDARG)),
        }
    }

    fn HorizontalViewSize(&self) -> windows::core::Result<f64> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        match node.scroll {
            Some(scroll) => Ok(view_size_percent(
                scroll.viewport_width,
                scroll.content_width,
            )),
            None => Err(uia_error(E_INVALIDARG)),
        }
    }

    fn VerticalViewSize(&self) -> windows::core::Result<f64> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        match node.scroll {
            Some(scroll) => Ok(view_size_percent(
                scroll.viewport_height,
                scroll.content_height,
            )),
            None => Err(uia_error(E_INVALIDARG)),
        }
    }

    fn HorizontallyScrollable(&self) -> windows::core::Result<windows::core::BOOL> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        match node.scroll {
            Some(scroll) => Ok((scroll.content_width > scroll.viewport_width).into()),
            None => Err(uia_error(E_INVALIDARG)),
        }
    }

    fn VerticallyScrollable(&self) -> windows::core::Result<windows::core::BOOL> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        match node.scroll {
            Some(scroll) => Ok((scroll.content_height > scroll.viewport_height).into()),
            None => Err(uia_error(E_INVALIDARG)),
        }
    }
}

#[allow(non_snake_case)]
impl IScrollItemProvider_Impl for UiaProvider_Impl {
    fn ScrollIntoView(&self) -> windows::core::Result<()> {
        let (index, snapshot) = self.resolve().ok_or_else(UiaProvider::unavailable)?;
        let node = snapshot[index].clone();
        let Some(container_index) = node.scroll_container else {
            return Ok(());
        };
        let Some(container) = snapshot.get(container_index) else {
            return Err(UiaProvider::unavailable());
        };
        let container_id = container.automation_id.clone();
        let item_id = node.automation_id.clone();
        dispatch_for(
            &self.window,
            &container_id,
            SemanticActionKind::ScrollIntoView,
            None,
            None,
            Some(item_id),
        )
    }
}

#[allow(non_snake_case)]
impl ISelectionProvider_Impl for UiaProvider_Impl {
    fn GetSelection(&self) -> windows::core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        let (index, snapshot) = self.resolve().ok_or_else(UiaProvider::unavailable)?;
        let selected: Vec<windows::core::IUnknown> = snapshot
            .iter()
            .enumerate()
            .filter(|(_, child)| child.parent == Some(index) && child.is_selected == Some(true))
            .map(|(child_index, _)| {
                let provider: IRawElementProviderSimple = UiaProvider {
                    window: self.window.clone(),
                    snapshot: snapshot.clone(),
                    index: child_index,
                }
                .into();
                provider.into()
            })
            .collect();
        Ok(unsafe { unknown_safearray(&selected) })
    }

    fn CanSelectMultiple(&self) -> windows::core::Result<windows::core::BOOL> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        Ok(node.can_select_multiple.into())
    }

    fn IsSelectionRequired(&self) -> windows::core::Result<windows::core::BOOL> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        Ok(node.is_selection_required.into())
    }
}

#[allow(non_snake_case)]
impl IGridProvider_Impl for UiaProvider_Impl {
    fn GetItem(&self, row: i32, column: i32) -> windows::core::Result<IRawElementProviderSimple> {
        let (index, snapshot) = self.resolve().ok_or_else(UiaProvider::unavailable)?;
        // PlainUI patch: descendant search (cells sit under row
        // intermediaries, not directly under the grid). Header
        // cells (row = -1) are excluded from row indexing; UIA
        // rows are 0-based and body cells map 1:1.
        let found = UiaProvider::grid_descendant_indices(&snapshot, index)
            .into_iter()
            .find(|&child_index| {
                snapshot[child_index].grid.is_some_and(|grid| {
                    grid.row >= 0
                        && grid.column >= 0
                        && row >= grid.row
                        && row < grid.row.saturating_add(grid.row_span.max(1))
                        && column >= grid.column
                        && column < grid.column.saturating_add(grid.column_span.max(1))
                })
            });
        match found {
            Some(child_index) => Ok(UiaProvider {
                window: self.window.clone(),
                snapshot,
                index: child_index,
            }
            .into()),
            None => Err(uia_error(E_INVALIDARG)),
        }
    }

    fn RowCount(&self) -> windows::core::Result<i32> {
        let (index, snapshot) = self.resolve().ok_or_else(UiaProvider::unavailable)?;
        // PlainUI patch: max row extent over descendant items;
        // header items (row < 0) excluded (see GetItem note).
        Ok(UiaProvider::grid_descendant_indices(&snapshot, index)
            .into_iter()
            .filter_map(|child_index| snapshot[child_index].grid)
            .filter(|grid| grid.row >= 0)
            .map(|grid| grid.row.saturating_add(grid.row_span.max(1)))
            .max()
            .unwrap_or(0))
    }

    fn ColumnCount(&self) -> windows::core::Result<i32> {
        let (index, snapshot) = self.resolve().ok_or_else(UiaProvider::unavailable)?;
        // PlainUI patch: max column extent over descendant
        // items; header items still contribute their columns.
        Ok(UiaProvider::grid_descendant_indices(&snapshot, index)
            .into_iter()
            .filter_map(|child_index| snapshot[child_index].grid)
            .filter(|grid| grid.column >= 0)
            .map(|grid| grid.column.saturating_add(grid.column_span.max(1)))
            .max()
            .unwrap_or(0))
    }
}

#[allow(non_snake_case)]
impl IGridItemProvider_Impl for UiaProvider_Impl {
    // PlainUI patch: header items (row < 0 or column < 0 in the
    // source metadata) report E_INVALIDARG and are not offered
    // the GridItem pattern (see GetPatternProvider); spans are
    // clamped to the UIA minimum of 1.
    fn Row(&self) -> windows::core::Result<i32> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        node.grid
            .map(|grid| grid.row)
            .filter(|row| *row >= 0)
            .ok_or_else(|| uia_error(E_INVALIDARG))
    }

    fn Column(&self) -> windows::core::Result<i32> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        node.grid
            .map(|grid| grid.column)
            .filter(|column| *column >= 0)
            .ok_or_else(|| uia_error(E_INVALIDARG))
    }

    fn RowSpan(&self) -> windows::core::Result<i32> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        node.grid
            .map(|grid| grid.row_span.max(1))
            .ok_or_else(|| uia_error(E_INVALIDARG))
    }

    fn ColumnSpan(&self) -> windows::core::Result<i32> {
        let node = self.current_node().ok_or_else(UiaProvider::unavailable)?;
        node.grid
            .map(|grid| grid.column_span.max(1))
            .ok_or_else(|| uia_error(E_INVALIDARG))
    }

    fn ContainingGrid(&self) -> windows::core::Result<IRawElementProviderSimple> {
        let (index, snapshot) = self.resolve().ok_or_else(UiaProvider::unavailable)?;
        // PlainUI patch: the containing grid is the nearest
        // Grid-control-type ancestor (cells sit under row
        // intermediaries, so the direct parent is usually a
        // row, not the grid). Legacy fallback: direct parent
        // for containers not typed as Grid on the first pass;
        // the window root (0) when there is no parent.
        let containing = UiaProvider::nearest_grid_container(&snapshot, index)
            .unwrap_or_else(|| snapshot[index].parent.unwrap_or(0));
        Ok(UiaProvider {
            window: self.window.clone(),
            snapshot,
            index: containing,
        }
        .into())
    }
}

/// Raise UIA events for the diff between two snapshots (called by
/// the platform setter before storing). Bounded: at most 256
/// events per publish; no events on the first (empty-old) publish.
pub(crate) fn raise_snapshot_diff(
    window: &Rc<WindowsWindowInner>,
    old: &Arc<Vec<UiaSnapshotNode>>,
    new: &Arc<Vec<UiaSnapshotNode>>,
) {
    use windows::Win32::System::Variant::VARIANT;
    let mut budget: i32 = 256;
    let spend = |budget: &mut i32| -> bool {
        if *budget <= 0 {
            return false;
        }
        *budget -= 1;
        true
    };
    let provider_in = |snapshot: &Arc<Vec<UiaSnapshotNode>>, index: usize| {
        let simple: IRawElementProviderSimple = UiaProvider {
            window: window.clone(),
            snapshot: snapshot.clone(),
            index,
        }
        .into();
        simple
    };
    let runtime_ids = |automation_id: &str| -> [i32; 2] {
        [
            fnv1a(automation_id),
            fnv1a(&format!("{automation_id}::plainui-window")),
        ]
    };
    let old_by_id: std::collections::HashMap<&str, &UiaSnapshotNode> = old
        .iter()
        .map(|node| (node.automation_id.as_str(), node))
        .collect();
    for (new_index, node) in new.iter().enumerate() {
        if budget <= 0 {
            break;
        }
        let provider = provider_in(new, new_index);
        let Some(old_node) = old_by_id.get(node.automation_id.as_str()) else {
            // Structure added.
            if let Some(parent) = node.parent {
                if spend(&mut budget) {
                    let mut ids = runtime_ids(&node.automation_id);
                    let _ = unsafe {
                        UiaRaiseStructureChangedEvent(
                            &provider_in(new, parent),
                            StructureChangeType_ChildAdded,
                            ids.as_mut_ptr(),
                            2,
                        )
                    };
                }
            }
            continue;
        };
        macro_rules! property_changed {
            ($id:expr, $old:expr, $new:expr) => {
                if spend(&mut budget) {
                    let _ = unsafe {
                        UiaRaiseAutomationPropertyChangedEvent(&provider, $id, &$old, &$new)
                    };
                }
            };
        }
        if !old_node.has_keyboard_focus && node.has_keyboard_focus && spend(&mut budget) {
            let _ =
                unsafe { UiaRaiseAutomationEvent(&provider, UIA_AutomationFocusChangedEventId) };
        }
        if old_node.name != node.name {
            let old_value: VARIANT = BSTR::from(old_node.name.as_str()).into();
            let new_value: VARIANT = BSTR::from(node.name.as_str()).into();
            property_changed!(UIA_NamePropertyId, old_value, new_value);
        }
        if old_node.value_text != node.value_text {
            let old_value: VARIANT = old_node
                .value_text
                .as_ref()
                .map_or_else(VARIANT::default, |t| BSTR::from(t.as_str()).into());
            let new_value: VARIANT = node
                .value_text
                .as_ref()
                .map_or_else(VARIANT::default, |t| BSTR::from(t.as_str()).into());
            property_changed!(UIA_ValueValuePropertyId, old_value, new_value);
        }
        if old_node.toggle_state != node.toggle_state {
            if let (Some(old_state), Some(new_state)) = (old_node.toggle_state, node.toggle_state) {
                let old_value: VARIANT = old_state.into();
                let new_value: VARIANT = new_state.into();
                property_changed!(UIA_ToggleToggleStatePropertyId, old_value, new_value);
            }
        }
        if old_node.is_selected != node.is_selected {
            if let (Some(old_sel), Some(new_sel)) = (old_node.is_selected, node.is_selected) {
                let old_value: VARIANT = old_sel.into();
                let new_value: VARIANT = new_sel.into();
                property_changed!(UIA_SelectionItemIsSelectedPropertyId, old_value, new_value);
                if spend(&mut budget) {
                    let event = if new_sel {
                        UIA_SelectionItem_ElementAddedToSelectionEventId
                    } else if old_sel {
                        UIA_SelectionItem_ElementRemovedFromSelectionEventId
                    } else {
                        UIA_SelectionItem_ElementSelectedEventId
                    };
                    let _ = unsafe { UiaRaiseAutomationEvent(&provider, event) };
                }
            }
        }
        if old_node.has_expand_collapse && old_node.is_expanded != node.is_expanded {
            let old_value: VARIANT = (if old_node.is_expanded { 1 } else { 0 }).into();
            let new_value: VARIANT = (if node.is_expanded { 1 } else { 0 }).into();
            property_changed!(
                UIA_ExpandCollapseExpandCollapseStatePropertyId,
                old_value,
                new_value
            );
        }
        if old_node.is_enabled != node.is_enabled {
            let old_value: VARIANT = old_node.is_enabled.into();
            let new_value: VARIANT = node.is_enabled.into();
            property_changed!(UIA_IsEnabledPropertyId, old_value, new_value);
        }
        let old_now = old_node.range_value.map(|(_, _, now, _)| now);
        let new_now = node.range_value.map(|(_, _, now, _)| now);
        if old_now != new_now {
            if let (Some(old_value_f), Some(new_value_f)) = (old_now, new_now) {
                let old_value: VARIANT = old_value_f.into();
                let new_value: VARIANT = new_value_f.into();
                property_changed!(UIA_RangeValueValuePropertyId, old_value, new_value);
            }
        }
        if old_node.text != node.text && spend(&mut budget) {
            let _ = unsafe { UiaRaiseAutomationEvent(&provider, UIA_Text_TextChangedEventId) };
        }
        if old_node.text_selection_utf16 != node.text_selection_utf16 && spend(&mut budget) {
            let _ =
                unsafe { UiaRaiseAutomationEvent(&provider, UIA_Text_TextSelectionChangedEventId) };
        }
    }
    // Removals: structure-changed on the (old) parent.
    for node in old.iter() {
        if budget <= 0 {
            break;
        }
        if new
            .iter()
            .any(|candidate| candidate.automation_id == node.automation_id)
        {
            continue;
        }
        if let Some(parent) = node.parent {
            if spend(&mut budget) {
                let mut ids = runtime_ids(&node.automation_id);
                let _ = unsafe {
                    UiaRaiseStructureChangedEvent(
                        &provider_in(old, parent),
                        StructureChangeType_ChildRemoved,
                        ids.as_mut_ptr(),
                        2,
                    )
                };
            }
        }
    }
    let _ = window;
}
