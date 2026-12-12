//! tests (split from `text_input.rs`; see the parent module docs).

#[cfg(test)]
#[allow(clippy::expect_used, clippy::float_cmp, clippy::module_inception)] // test-module convention
mod tests {
    use super::super::paint::TextPaintElement;
    use super::super::*;
    use gpui::prelude::Styled as _;
    use gpui::{
        AppContext, Bounds, Context, Entity, IntoElement, ParentElement, Render, TestAppContext,
        Window, div, point, px, size,
    };

    struct Root {
        pub(super) input: Entity<TextInputState>,
    }

    impl Render for Root {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div().size_full().p(px(8.0)).child(self.input.clone())
        }
    }

    fn focus_input(input: &Entity<TextInputState>, cx: &mut gpui::VisualTestContext) {
        cx.update(|window, cx| {
            input.update(cx, |state, cx| {
                state.focus_handle.focus(window, cx);
            });
        });
    }

    #[gpui::test]
    fn typing_backspace_and_undo(cx: &mut TestAppContext) {
        let (root, cx) = cx.add_window_view(|_window, cx| Root {
            input: cx.new(TextInputState::new),
        });
        let input = root.update(cx, |root, _cx| root.input.clone());
        focus_input(&input, cx);
        cx.simulate_keystrokes("hello");
        input.update(cx, |state, _cx| {
            assert_eq!(state.value(), "hello");
        });
        cx.dispatch_action(Backspace);
        input.update(cx, |state, _cx| {
            assert_eq!(state.value(), "hell");
        });
        cx.dispatch_action(Undo);
        input.update(cx, |state, _cx| {
            assert_eq!(state.value(), "hello");
        });
        cx.dispatch_action(Redo);
        input.update(cx, |state, _cx| {
            assert_eq!(state.value(), "hell");
        });
    }

    #[gpui::test]
    fn select_all_and_word_navigation(cx: &mut TestAppContext) {
        let (root, cx) = cx.add_window_view(|_window, cx| Root {
            input: cx.new(|cx| TextInputState::new(cx).initial_value("foo bar baz")),
        });
        let input = root.update(cx, |root, _cx| root.input.clone());
        focus_input(&input, cx);
        cx.dispatch_action(SelectAll);
        input.update(cx, |state, _cx| {
            assert_eq!(state.selected_text(), "foo bar baz");
        });
        cx.dispatch_action(End);
        cx.dispatch_action(WordLeft);
        input.update(cx, |state, _cx| {
            assert_eq!(state.selection_range(), 8..8);
        });
        cx.dispatch_action(SelectWordLeft);
        input.update(cx, |state, _cx| {
            // Editor convention: word-select extends to the previous
            // word start, including the separating space ("bar ").
            assert_eq!(state.selected_text(), "bar ");
        });
    }

    #[gpui::test]
    fn empty_input_paints_caret_and_blinks(cx: &mut TestAppContext) {
        use gpui::Element as _;
        let (root, cx) = cx.add_window_view(|_window, cx| Root {
            input: cx.new(|cx| TextInputState::new(cx).placeholder("Name")),
        });
        let input = root.update(cx, |root, _cx| root.input.clone());
        focus_input(&input, cx);
        cx.run_until_parked();

        // Regression: an empty input must still produce a caret quad
        // (before the fix, the placeholder excluded it entirely).
        let has_caret = cx.update(|window, cx| {
            let mut element = TextPaintElement {
                input: input.clone(),
            };
            let paint_state = element.prepaint(
                None,
                None,
                Bounds::new(point(px(0.0), px(0.0)), size(px(300.0), px(28.0))),
                &mut (),
                window,
                cx,
            );
            paint_state.cursor_quad.is_some()
        });
        assert!(has_caret, "empty focused input must paint a caret");

        // Blink: the focus reset happens before the task spawns, so
        // the first tick (~530ms) toggles the caret off, the next on.
        let visible_now = input.update(cx, |state, _cx| state.blink_visible);
        assert!(visible_now);
        cx.background_executor
            .advance_clock(std::time::Duration::from_millis(600));
        cx.run_until_parked();
        let visible_after = input.update(cx, |state, _cx| state.blink_visible);
        assert!(!visible_after, "caret should blink off after ~0.6s");
        cx.background_executor
            .advance_clock(std::time::Duration::from_millis(600));
        cx.run_until_parked();
        let visible_again = input.update(cx, |state, _cx| state.blink_visible);
        assert!(visible_again, "caret should blink back on");

        // Clearing all text (Ctrl+A + Backspace path via actions) keeps
        // the caret alive on the now-empty input.
        cx.dispatch_action(SelectAll);
        cx.dispatch_action(Backspace);
        let has_caret_after_clear = cx.update(|window, cx| {
            let mut element = TextPaintElement {
                input: input.clone(),
            };
            let paint_state = element.prepaint(
                None,
                None,
                Bounds::new(point(px(0.0), px(0.0)), size(px(300.0), px(28.0))),
                &mut (),
                window,
                cx,
            );
            paint_state.cursor_quad.is_some()
        });
        assert!(
            has_caret_after_clear,
            "caret must remain after deleting all text"
        );
    }

    #[gpui::test]
    fn textarea_scrolls_to_caret_at_end(cx: &mut TestAppContext) {
        let many_lines = (0..20)
            .map(|i| format!("line {i}"))
            .collect::<Vec<_>>()
            .join("\n");
        let (root, cx) = cx.add_window_view(|_window, cx| Root {
            input: cx.new(|cx| TextInputState::multiline(cx, 3).initial_value(many_lines.clone())),
        });
        let input = root.update(cx, |root, _cx| root.input.clone());
        // First frames establish the wrapped line list + content height.
        cx.refresh().expect("first frame");
        cx.run_until_parked();
        cx.refresh().expect("second frame");
        focus_input(&input, cx);
        cx.dispatch_action(End);
        cx.run_until_parked();
        cx.refresh().expect("frame after End");
        cx.run_until_parked();
        cx.refresh().expect("settling frame");
        let offset_y = input.update(cx, |state, _cx| state.scroll_handle.offset().y);
        assert!(
            offset_y < px(0.0),
            "textarea should scroll so the caret line at the end is visible, offset={offset_y:?}"
        );
    }

    #[gpui::test]
    fn readonly_blocks_editing(cx: &mut TestAppContext) {
        let (root, cx) = cx.add_window_view(|_window, cx| Root {
            input: cx.new(|cx| {
                TextInputState::new(cx)
                    .initial_value("fixed")
                    .readonly(true)
            }),
        });
        let input = root.update(cx, |root, _cx| root.input.clone());
        focus_input(&input, cx);
        cx.simulate_keystrokes("x");
        cx.dispatch_action(Backspace);
        input.update(cx, |state, _cx| {
            assert_eq!(state.value(), "fixed");
        });
    }
}
