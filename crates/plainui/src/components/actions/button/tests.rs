//! tests (split from `button.rs`; see the parent module docs).

use crate::components::spinner::Spinner;
use crate::components::tooltip::{IntoTooltipSpec, TooltipSpec};
use crate::connected::{ConnectedGeometry, GroupOrientation, GroupPosition};
use crate::effects::{EffectConfig, EffectView};
use crate::motion::{AnimatedView, AnimationConfig, AnimationTrigger};
use crate::style::{Style, StyleColor, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{ControlSize, IconSize, Radius, TextSize};
use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, Div, ElementId, FocusHandle, Hsla,
    InteractiveElement, IntoElement, MouseButton, MouseDownEvent, MouseUpEvent, ParentElement,
    Rgba, Stateful, StatefulInteractiveElement, Styled, Window, div, px,
};
use std::rc::Rc;

use super::button::*;
use super::button_config::*;
use super::core_render::*;
use super::core_types::*;
use super::group::*;
use super::icon_button::*;
use super::interaction_config::*;
use super::split_button::*;
use super::toggle::*;
use super::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokens::Tokens;
    use gpui::{TestAppContext, div, prelude::*, px};

    #[test]
    fn toggle_handle_shares_uncontrolled_state() {
        let handle = ToggleHandle::new(false);
        let clone = handle.clone();
        assert!(!clone.get());
        handle.set(true);
        assert!(clone.get());
        let _ = Button::new("Save");
        let _ = Button::new("Save").color_role(crate::semantic::SemanticColor::Primary);
    }

    #[test]
    fn variant_resolution_uses_theme_roles() {
        let theme = Theme::dark();
        let solid = resolve(&theme, ButtonVariant::Solid);
        assert_eq!(solid.background, theme.colors.primary);
        let soft = resolve(&theme, ButtonVariant::Soft);
        assert_eq!(soft.foreground, theme.colors.primary);
        assert!(soft.background.a < 1.0);
        let destructive = resolve(&theme, ButtonVariant::Destructive);
        assert_eq!(destructive.background, theme.colors.destructive);
        let gradient = resolve(&theme, ButtonVariant::Gradient);
        assert_eq!(gradient.gradient_from, Some(theme.colors.accent));
    }

    #[test]
    fn size_spec_is_monotonic() {
        let tokens = Tokens::default();
        let mut previous = px(0.0);
        for size in ButtonSize::ALL {
            let height = tokens.control_height(size.control_size());
            assert!(height > previous, "{size:?}");
            previous = height;
        }
    }

    struct ClickRoot {
        pub(super) clicks: std::rc::Rc<std::cell::Cell<u32>>,
        pub(super) disabled: bool,
    }

    impl Render for ClickRoot {
        fn render(
            &mut self,
            _window: &mut Window,
            _cx: &mut Context<Self>,
        ) -> impl gpui::IntoElement {
            let counter = self.clicks.clone();
            let id = if self.disabled {
                "save-disabled"
            } else {
                "save"
            };
            div().size_full().child(
                Button::with_id(id, "Save")
                    .disabled(self.disabled)
                    .on_click(move |_event, _window, _cx| {
                        counter.set(counter.get() + 1);
                    }),
            )
        }
    }

    #[gpui::test]
    fn button_click_fires_handler_and_disabled_does_not(cx: &mut TestAppContext) {
        use std::cell::Cell;
        use std::rc::Rc as StdRc;
        let clicks = StdRc::new(Cell::new(0_u32));
        let counter = clicks.clone();
        let (_view, cx) = cx.add_window_view(|_window, _cx| ClickRoot {
            clicks: clicks.clone(),
            disabled: false,
        });
        let _ = &counter;
        cx.simulate_click(gpui::point(px(20.0), px(18.0)), gpui::Modifiers::default());
        assert_eq!(clicks.get(), 1);

        let disabled_clicks = StdRc::new(Cell::new(0_u32));
        let disabled_counter = disabled_clicks.clone();
        let (_view2, cx2) = cx.add_window_view(|_window, _cx| ClickRoot {
            clicks: disabled_clicks.clone(),
            disabled: true,
        });
        let _ = &disabled_counter;
        cx2.simulate_click(gpui::point(px(20.0), px(18.0)), gpui::Modifiers::default());
        assert_eq!(disabled_clicks.get(), 0);
    }
}
