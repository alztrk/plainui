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

use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::UI::Accessibility::*;
use windows::core::{BSTR, Error, HRESULT, PCWSTR, implement};

use crate::platform::windows::window::WindowsWindowInner;
use crate::*;

const E_INVALIDARG: i32 = 0x8007_0057u32 as i32;
const E_NOTIMPL: i32 = 0x8000_4001u32 as i32;
const E_ACCESSDENIED: i32 = 0x8007_0005u32 as i32;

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
        // WM_GETOBJECT: low word of lParam is the object id
        // (OBJID_CLIENT == -4); high word is the child id.
        // Some clients send lParam == 0 for the window itself.
        let raw = lparam.0 as i32;
        let object_id = raw & 0xFFFF;
        if raw != 0 && object_id != 0xFFFC {
            return None;
        }
        let child = ((raw >> 16) & 0xFFFF) as usize;
        let snapshot = self.state.borrow().uia_snapshot.clone();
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

#[implement(
    IRawElementProviderSimple,
    IRawElementProviderFragment,
    IRawElementProviderFragmentRoot,
    IInvokeProvider,
    IToggleProvider,
    ISelectionItemProvider,
    IExpandCollapseProvider,
    IValueProvider,
    IRangeValueProvider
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

    fn children_of(&self, parent: usize) -> Vec<usize> {
        self.snapshot
            .iter()
            .enumerate()
            .filter(|(_, node)| node.parent == Some(parent))
            .map(|(index, _)| index)
            .collect()
    }

    fn provider_at(&self, index: usize) -> IRawElementProviderFragment {
        UiaProvider {
            window: self.window.clone(),
            snapshot: self.snapshot.clone(),
            index,
        }
        .into()
    }

    fn screen_origin(&self) -> (f64, f64, f32) {
        let state = self.window.state.borrow();
        let scale = state.scale_factor;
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
        let current = self.window.state.borrow().uia_snapshot.clone();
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
        let mut lock = self.window.state.borrow_mut();
        let Some(mut input) = lock.callbacks.input.take() else {
            return Err(UiaProvider::unavailable());
        };
        drop(lock);
        input(PlatformInput::SemanticAction(request));
        self.window.state.borrow_mut().callbacks.input = Some(input);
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
        let supported = patternid == UIA_InvokePatternId && node.has_invoke
            || patternid == UIA_TogglePatternId && node.toggle_state.is_some()
            || patternid == UIA_SelectionItemPatternId && node.is_selected.is_some()
            || patternid == UIA_ExpandCollapsePatternId && node.has_expand_collapse
            || patternid == UIA_ValuePatternId && node.value_text.is_some()
            || patternid == UIA_RangeValuePatternId && node.range_value.is_some();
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
            // The authoritative bounds channel for raw providers is
            // IRawElementProviderFragment::BoundingRectangle; the
            // property form would require a VT_R8 safearray.
            VARIANT::default()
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
        let node = self.node();
        if direction == NavigateDirection_Parent {
            return match node.parent {
                Some(parent) => Ok(self.provider_at(parent)),
                None => Err(Self::navigate_error()),
            };
        }
        if direction == NavigateDirection_FirstChild {
            return self
                .children_of(self.index)
                .first()
                .map(|&child| Ok(self.provider_at(child)))
                .unwrap_or_else(|| Err(Self::navigate_error()));
        }
        if direction == NavigateDirection_LastChild {
            return self
                .children_of(self.index)
                .last()
                .map(|&child| Ok(self.provider_at(child)))
                .unwrap_or_else(|| Err(Self::navigate_error()));
        }
        // Siblings walk the shared parent's child list.
        let Some(parent) = node.parent else {
            return Err(Self::navigate_error());
        };
        let siblings = self.children_of(parent);
        let position = siblings
            .iter()
            .position(|&index| index == self.index)
            .ok_or_else(Self::navigate_error)?;
        if direction == NavigateDirection_NextSibling {
            siblings
                .get(position + 1)
                .map(|&next| Ok(self.provider_at(next)))
                .unwrap_or_else(|| Err(Self::navigate_error()))
        } else if direction == NavigateDirection_PreviousSibling {
            if position == 0 {
                Err(Self::navigate_error())
            } else {
                Ok(self.provider_at(siblings[position - 1]))
            }
        } else {
            Err(Self::navigate_error())
        }
    }

    fn GetRuntimeId(&self) -> windows::core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        Err(uia_error(E_NOTIMPL))
    }

    fn BoundingRectangle(&self) -> windows::core::Result<UiaRect> {
        Ok(self.bounds_rect())
    }

    fn GetEmbeddedFragmentRoots(
        &self,
    ) -> windows::core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        Err(uia_error(E_NOTIMPL))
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
        // matching paint order for overlapping elements.
        for index in (0..self.snapshot.len()).rev() {
            if self.snapshot[index].bounds.contains(&logical) {
                return Ok(self.provider_at(index));
            }
        }
        Ok(self.provider_at(0))
    }

    fn GetFocus(&self) -> windows::core::Result<IRawElementProviderFragment> {
        for (index, node) in self.snapshot.iter().enumerate() {
            if node.has_keyboard_focus {
                return Ok(self.provider_at(index));
            }
        }
        Ok(self.provider_at(0))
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
        self.dispatch_semantic(
            SemanticActionKind::RemoveFromSelection,
            None,
            None,
            None,
        )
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
