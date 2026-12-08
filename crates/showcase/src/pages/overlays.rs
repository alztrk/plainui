//! Showcase overlays pages (grouped by category; see `pages/mod.rs`).

use super::helpers::{note, row, snippet};
use crate::app::Showcase;
use plainui::gpui::{Context, Div, ParentElement, Styled, div, prelude::*, px};
use plainui::prelude::*;
use plainui::semantic::SemanticColor;
use plainui::styling::TokenStyleExt;
use plainui::theme::Theme;
use plainui::tokens::{LineHeight, Radius, TextSize, Weight};

const POPOVER_CFG: PopoverConfig = PopoverConfig::new()
    .placement(OverlayPlacement::BottomStart)
    .gap_px(8.0);

const INVERT_SHADER: &str = r#"
float4 custom_fragment(float4 position : SV_Position, float2 src : TEXCOORD0, uint quad_id : TEXCOORD1) : SV_Target {
    CustomQuad q = custom_quads[quad_id];
    float2 uv = src / global_viewport_size;
    float4 base = t_sprite.Sample(s_sprite, uv);
    float amt = q.uniforms[0].x;
    float3 rgb = lerp(base.rgb, 1.0 - base.rgb, amt);
    return float4(rgb * base.a, base.a);
}
"#;

/// Reusable static tooltip configuration, shared by several triggers
/// below. Runtime state stays per-trigger; this is pure data.
const SAVE_TOOLTIP: TooltipConfig = TooltipConfig::new("Save changes");

const BOTTOM_END_TOOLTIP: TooltipConfig =
    TooltipConfig::new("Preferred: bottom-end").placement(OverlayPlacement::BottomEnd);

const FIXED_RIGHT_TOOLTIP: TooltipConfig =
    TooltipConfig::new("Fixed right — never flips").fixed(OverlayPlacement::Right);

const CUSTOM_TOOLTIP: TooltipConfig = TooltipConfig::new("Custom: right-start, 16px gap")
    .custom(OverlayPlacement::RightStart)
    .gap(16.0)
    .offset(6.0, -4.0);

const DELAYED_TOOLTIP: TooltipConfig =
    TooltipConfig::new("Shows after 600ms; hides 300ms after leaving")
        .hover_delay(600)
        .hide_delay(300);

fn demo_label(theme: &Theme, text: &str) -> Div {
    div()
        .typography_token(
            &theme.tokens,
            TextSize::Base,
            Weight::Normal,
            LineHeight::Normal,
        )
        .text_theme(theme, SemanticColor::Foreground)
        .child(text.to_string())
}

impl Showcase {
    pub(crate) fn accessibility_page(&mut self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let window_id = cx.active_window().map(|handle| handle.window_id());
        let tree_rows: Vec<String> = window_id
            .map(|id| {
                accessibility_tree(id)
                    .iter()
                    .take(24)
                    .map(|node| {
                        let name = node.info.name.as_ref().map_or("", |name| &**name);
                        format!(
                            "{} — {}{}  (bounds {:.0},{:.0} {:.0}x{:.0})",
                            node.info.role.name(),
                            name,
                            if node.info.disabled {
                                " [disabled]"
                            } else {
                                ""
                            },
                            f32::from(node.bounds.origin.x),
                            f32::from(node.bounds.origin.y),
                            f32::from(node.bounds.size.width),
                            f32::from(node.bounds.size.height),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        let hc = system_high_contrast();
        let fg = theme.colors.get(SemanticColor::Foreground);
        let bg = theme.colors.get(SemanticColor::Background);
        let ratio = contrast_ratio(fg, bg);
        let effective_motion = MotionPreference::System.effective();

        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.section(
                "Live accessibility tree (inspector)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(2.0))
                    .child(snippet(
                        theme,
                        "let nodes = accessibility_tree(window_id);\n// role + name + state + transformed bounds, from the real registry",
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(theme.tokens.spacing(1.0))
                            .children(
                                tree_rows
                                    .into_iter()
                                    .map(|row| demo_label(theme, &row))
                                    .collect::<Vec<_>>(),
                            ),
                    )
                    .child(note(
                        theme,
                        "Read from the Accessibility Engine registry after the previous frame (components register during paint; this page's own registrations appear next frame). On Windows the live tree is bridged to UI Automation (AccessibilityPlatform::current()): fragment navigation plus Invoke/Toggle/SelectionItem/ExpandCollapse/Value/RangeValue patterns dispatched as synthetic clicks at element centres — try it with a screen reader or the UIA inspector. No UIA events are raised; macOS/Linux remain MetadataOnly, honestly reported.",
                    )),
            ))
            .child(self.section(
                "Accessible names & states",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(theme.tokens.spacing(4.0))
                            .child(
                                IconButton::new("a11y-search", Icon::Search.size(16.0))
                                    .accessible_label("Search")
                                    .tooltip("Search"),
                            )
                            .child(demo_label(theme, "IconButton name comes from .accessible_label(..), not the tooltip.")),
                    )
                    .child(
                        Checkbox::new("a11y-agree", false)
                            .label("I agree to the terms")
                            .accessibility(
                                AccessibilityConfig::new()
                                    .required(true)
                                    .invalid(true)
                                    .error_description("You must agree before continuing"),
                            ),
                    )
                    .child(note(
                        theme,
                        "AccessibilityConfig merges role/name/description/required/invalid/read-only/expanded/selected/checked into the component's info; tooltips never substitute for accessible names.",
                    )),
            ))
            .child(self.section(
                "Focus-visible (keyboard modality)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(theme.tokens.spacing(4.0))
                            .child(
                                Button::new("Tab to me")
                                    .focus_visible(|style| style.border_width(2.0)),
                            )
                            .child(demo_label(theme, "Tab here with the keyboard: the thick ring appears only for keyboard focus.")),
                    )
                    .child(note(
                        theme,
                        "Focus-visible combines GPUI input-modality tracking (vendored patch) with per-component styles via .focus_visible(..). Pointer focus does not paint the indicator.",
                    )),
            ))
            .child(self.section(
                "System preferences & contrast",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(2.0))
                    .child(demo_label(
                        theme,
                        &format!("system_high_contrast() = {hc:?} (Windows SPI_GETHIGHCONTRAST; None elsewhere)"),
                    ))
                    .child(demo_label(
                        theme,
                        &format!(
                            "Foreground/Background contrast = {ratio:.2} (AA normal needs 4.5: {})",
                            if meets_contrast(fg, bg, ContrastLevel::AaNormal) { "pass" } else { "fail" }
                        ),
                    ))
                    .child(demo_label(
                        theme,
                        &format!("MotionPreference::System.effective() = {effective_motion:?}"),
                    ))
                    .child(note(
                        theme,
                        "Windows reduced-motion is queried natively (SPI_GETCLIENTAREAANIMATION); PLAINUI_REDUCED_MOTION overrides everywhere. Contrast helpers measure WCAG ratios — no theme is claimed accessible by default.",
                    )),
            ))
            .child(self.section(
                "Spatial keyboard navigation",
                div().flex().flex_col().gap(theme.tokens.spacing(2.0)).child(note(
                    theme,
                    "Opt-in arrow-key spatial navigation: plainui::focus::{spatial_focus, spatial_next, handle_directional_key, Direction, NavigationConfig}. The app supplies measured (handle, bounds, enabled) candidates; scoring is directional with perpendicular weighting, wrap is configurable ([focus] directional_navigation / wrap_navigation in TOML), and an active focus scope filters candidates. Text-editing components keep their own arrow behaviour.",
                )),
            ))
            .child(self.section(
                "Semantic actions (programmatic dispatch)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(note(
                        theme,
                        "Mouse, keyboard, UIA patterns and code all activate components through the same Semantic Action Engine (no synthetic coordinates). The button below dispatches Invoke to the target button by its automation id.",
                    ))
                    .child(
                        Button::new("Programmatic invoke target")
                            .accessible_label("Programmatic invoke target")
                            .on_click({
                                let weak_target = Self::weak(cx);
                                move |_event, _window, app| {
                                    let _ = weak_target.update(app, |this, cx| {
                                        this.last_event =
                                            "Semantic Invoke received by target button".to_string();
                                        cx.notify();
                                    });
                                }
                            }),
                    )
                    .child(
                        Button::new("Dispatch Invoke programmatically").on_click({
                            let weak_dispatch = Self::weak(cx);
                            move |_event, window, app| {
                                let window_id = window.window_handle().window_id();
                                let tree = accessibility_tree(window_id);
                                let found = tree.iter().find(|node| {
                                    node.info
                                        .name
                                        .as_ref()
                                        .is_some_and(|name| {
                                            name.to_string() == "Programmatic invoke target"
                                        })
                                });
                                match found {
                                    Some(node) => {
                                        let automation_id = path_automation_id(&node.path);
                                        match dispatch_semantic_action(
                                            window,
                                            app,
                                            &automation_id,
                                            SemanticAction::Invoke,
                                        ) {
                                            Ok(()) => {}
                                            Err(error) => {
                                                let _ = weak_dispatch.update(app, |this, cx| {
                                                    this.last_event =
                                                        format!("Semantic dispatch failed: {error:?}");
                                                    cx.notify();
                                                });
                                            }
                                        }
                                    }
                                    None => {
                                        let _ = weak_dispatch.update(app, |this, cx| {
                                            this.last_event =
                                                "Target button not in tree yet (try again)".to_string();
                                            cx.notify();
                                        });
                                    }
                                }
                            }
                        }),
                    )
                    .child(demo_label(theme, &format!("Last event: {}", self.last_event))),
            ))
            .child(self.section(
                "Transformed input (scale + rotate)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        div()
                            .p(theme.tokens.spacing(6.0))
                            .child(
                                div()
                                    .child(self.name_input.clone())
                                    .transform(
                                        "a11y-input-xform",
                                        TransformConfig::new().scale(1.12).rotate(2.0),
                                    ),
                            ),
                    )
                    .child(note(
                        theme,
                        "Type, click, and drag-select in the scaled/rotated input: pointer coordinates are localized through the captured paint transform (caret, word selection, and drag all follow the visual text), and the IME composition/candidate window anchors at the transformed caret.",
                    )),
            ))
    }

    pub(crate) fn overlays_page(&mut self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let weak_dialog = Self::weak(cx);
        let weak_alert = Self::weak(cx);
        let weak_drawer = Self::weak(cx);
        let weak_event = Self::weak(cx);

        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.section(
                "Popover",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(snippet(
                        theme,
                        "Popover::new().config(POPOVER_CFG)\n    .trigger(Button::new(\"Open popover\"))\n    .content(Label::new(\"Any component works here\"))",
                    ))
                    .child(
                        Popover::new()
                            .config(POPOVER_CFG)
                            .trigger(Button::new("Open popover"))
                            .header(Label::new("Popover header"))
                            .content(Label::new("Rich content with header/footer slots. Escape or outside-click closes."))
                            .footer(Label::new("Footer slot")),
                    ),
            ))
            .child(self.section(
                "Dropdown menu (+ submenu)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        DropdownMenu::new()
                            .trigger(Button::new("Open menu"))
                            .item(MenuItem::header("View"))
                            .item(MenuItem::new("zoom-in", "Zoom in").shortcut("Ctrl++"))
                            .item(MenuItem::new("grid", "Grid").checkbox(true))
                            .item(MenuItem::separator())
                            .item(
                                MenuItem::new("sort", "Sort by name")
                                    .radio(true)
                                    .submenu(
                                        DropdownMenu::new()
                                            .item(MenuItem::new("sort-asc", "Ascending"))
                                            .item(MenuItem::new("sort-desc", "Descending")),
                                    ),
                            )
                            .item(MenuItem::new("delete", "Delete").destructive(true))
                            .on_select({
                                let weak = weak_event.clone();
                                move |value, _window, app| {
                                    let _ = weak.update(app, |this, cx| {
                                        this.last_event = format!("menu selected: {value}");
                                        cx.notify();
                                    });
                                }
                            }),
                    )
                    .child(demo_label(theme, &format!("Last event: {}", self.last_event)))
                    .child(note(
                        theme,
                        "Arrow keys + typeahead navigate; Enter/Space select; submenus open after a short hover dwell and survive the pointer crossing to them (safe triangle + close grace), nesting in the overlay stack (Escape closes the topmost only).",
                    )),
            ))
            .child(self.section(
                "Context menu",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        ContextMenu::new()
                            .trigger(
                                div()
                                    .w(px(360.0))
                                    .h(px(96.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_token(&theme.tokens, Radius::Lg)
                                    .border_1()
                                    .border_color(theme.colors.get(SemanticColor::Border))
                                    .bg(theme.colors.get(SemanticColor::Muted))
                                    .child("Right-click here (or Shift+F10 when focused)"),
                            )
                            .item(MenuItem::new("copy", "Copy"))
                            .item(MenuItem::new("paste", "Paste"))
                            .item(MenuItem::separator())
                            .item(MenuItem::new("select-all", "Select all"))
                            .on_select({
                                let weak = weak_event.clone();
                                move |value, _window, app| {
                                    let _ = weak.update(app, |this, cx| {
                                        this.last_event = format!("context menu: {value}");
                                        cx.notify();
                                    });
                                }
                            }),
                    ),
            ))
            .child(self.section(
                "Dialog (modal, focus trap) + nested popover",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        Button::new("Open dialog").on_click({
                            let weak = weak_dialog.clone();
                            move |_event, _window, app| {
                                let _ = weak.update(app, |this, cx| {
                                    this.dialog_open = true;
                                    cx.notify();
                                });
                            }
                        }),
                    )
                    .child(
                        Dialog::new()
                            .open(self.dialog_open)
                            .on_open_change({
                                let weak = weak_dialog.clone();
                                move |open, _reason, _window, app| {
                                    let _ = weak.update(app, |this, cx| {
                                        this.dialog_open = open;
                                        cx.notify();
                                    });
                                }
                            })
                            .title("Settings")
                            .description("Configure your application")
                            .content(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(theme.tokens.spacing(3.0))
                                    .child(Label::new("Body content lives in the content slot."))
                                    .child(
                                        Popover::new()
                                            .trigger(Button::new("Nested popover"))
                                            .content(Label::new("Nested inside the dialog — closes independently.")),
                                    ),
                            )
                            .actions(
                                Button::new("Done").variant(ButtonVariant::Solid).on_click({
                                    let weak = weak_dialog.clone();
                                    move |_event, _window, app| {
                                        let _ = weak.update(app, |this, cx| {
                                            this.dialog_open = false;
                                            cx.notify();
                                        });
                                    }
                                }),
                            ),
                    )
                    .child(note(
                        theme,
                        "Modal dialogs block background interaction, trap Tab inside, close on Escape/outside click (configurable), and restore focus on close. Nested overlays stack above their owner dialog.",
                    )),
            ))
            .child(self.section(
                "Alert dialog (destructive)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        Button::new("Delete project").variant(ButtonVariant::Destructive).on_click({
                            let weak = weak_alert.clone();
                            move |_event, _window, app| {
                                let _ = weak.update(app, |this, cx| {
                                    this.alert_open = true;
                                    cx.notify();
                                });
                            }
                        }),
                    )
                    .child(
                        AlertDialog::new()
                            .open(self.alert_open)
                            .on_open_change({
                                let weak = weak_alert.clone();
                                move |open, _reason, _window, app| {
                                    let _ = weak.update(app, |this, cx| {
                                        this.alert_open = open;
                                        cx.notify();
                                    });
                                }
                            })
                            .title("Delete project?")
                            .description("This cannot be undone.")
                            .destructive(true)
                            .cancel("Cancel", {
                                let weak = weak_alert.clone();
                                move |_window, app| {
                                    let _ = weak.update(app, |this, cx| {
                                        this.alert_open = false;
                                        this.last_event = "alert cancelled".to_string();
                                        cx.notify();
                                    });
                                }
                            })
                            .confirm("Delete", {
                                let weak = weak_alert.clone();
                                move |_window, app| {
                                    let _ = weak.update(app, |this, cx| {
                                        this.alert_open = false;
                                        this.last_event = "project deleted (demo)".to_string();
                                        cx.notify();
                                    });
                                }
                            }),
                    ),
            ))
            .child(self.section(
                "Drawer (right, backdrop blur)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        Button::new("Open drawer").on_click({
                            let weak = weak_drawer.clone();
                            move |_event, _window, app| {
                                let _ = weak.update(app, |this, cx| {
                                    this.drawer_open = true;
                                    cx.notify();
                                });
                            }
                        }),
                    )
                    .child(
                        Drawer::new()
                            .config(
                                DrawerConfig::new()
                                    .backdrop_blur(6.0)
                                    .drag_dismiss(true)
                                    .resizable(true),
                            )
                            .open(self.drawer_open)
                            .on_open_change({
                                let weak = weak_drawer.clone();
                                move |open, _reason, _window, app| {
                                    let _ = weak.update(app, |this, cx| {
                                        this.drawer_open = open;
                                        cx.notify();
                                    });
                                }
                            })
                            .header(Label::new("Drawer"))
                            .content(Label::new("Edge-docked panel with modal backdrop blur. Drag it right to dismiss, drag its inner (left) edge to resize; Escape/outside also closes.")),
                    ),
            ))
            .child(self.section(
                "Toast notifications",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(theme.tokens.spacing(3.0))
                            .child(
                                Button::new("Notify success").on_click(
                                    |_event, _window, cx| {
                                        let _ = notify_toast(
                                            cx,
                                            ToastData::success("Settings saved")
                                                .description("Your changes are live."),
                                        );
                                    },
                                ),
                            )
                            .child(
                                Button::new("Notify persistent").on_click(
                                    |_event, _window, cx| {
                                        let _ = notify_toast(
                                            cx,
                                            ToastData::info("Update available")
                                                .persistent()
                                                .action("Install", |_window, _cx| {}),
                                        );
                                    },
                                ),
                            )
                            .child(
                                Button::new("Notify loading").on_click(
                                    |_event, _window, cx| {
                                        let _ = notify_toast(
                                            cx,
                                            ToastData::loading("Uploading..."),
                                        );
                                    },
                                ),
                            ),
                    )
                    .child(Toast::success("Inline toast example (auto-dismisses)"))
                    .child(ToastHost::new())
                    .child(note(
                        theme,
                        "Programmatic toasts queue in the window manager (max visible, dedup keys, update-in-place via ToastHandle), pause on hover, and never steal focus. Inline Toast elements render standalone.",
                    )),
            ))
            .child(self.section(
                "Hover card",
                div().flex().flex_col().gap(theme.tokens.spacing(3.0)).child(
                    HoverCard::new()
                        .trigger(Button::new("Hover me").variant(ButtonVariant::Secondary))
                        .content(
                            div()
                                .flex()
                                .flex_col()
                                .gap(theme.tokens.spacing(2.0))
                                .child(Label::new("Rich hover content"))
                                .child(Label::new("Interactive elements inside stay clickable; moving onto the card keeps it open.")),
                        ),
                ),
            ))
            .child(self.section(
                "Custom shader (DirectX)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(220.0))
                            .h(px(72.0))
                            .rounded_token(&theme.tokens, Radius::Lg)
                            .bg(theme.colors.get(SemanticColor::Primary))
                            .text_color(theme.colors.get(SemanticColor::PrimaryForeground))
                            .child("Shader-inverted")
                            .effect(
                                "showcase-custom-shader",
                                EffectConfig::new().custom_shader(
                                    ShaderConfig::new(INVERT_SHADER).uniform(0, [0.85, 0.0, 0.0, 0.0]),
                                ),
                            ),
                    )
                    .child(note(
                        theme,
                        "User HLSL fragment shader compiled at runtime on DirectX (pipeline cache by source hash). On Blade/Metal the custom shader is skipped and the plain surface renders — capability-gated, never faked. See SHADERS.md for the binding contract.",
                    )),
            ))
            .child(self.section(
                "Nested overlays & intersections",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(demo_label(
                        theme,
                        "Try: Dialog → nested Popover (above) · Menu → Submenu · Drawer + Tooltip on its close button · Popover anchored to a transformed button (Effects page). Escape closes only the topmost overlay; outside clicks inside a child overlay never dismiss its parent.",
                    )),
            ))
    }

    pub(crate) fn tooltip_page(&self) -> Div {
        let theme = &self.theme;
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(
                self.section(
                    "Adaptive Auto placement (default)",
                    self.preview(
                        row(theme)
                            .child(
                                Button::new("Save changes")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip("Save changes"),
                            )
                            .child(
                                Button::new("Hover me — scroll me to the top edge")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip("Auto flips/shifts to stay in the viewport"),
                            )
                            .child(
                                Badge::new("Badge")
                                    .tooltip("Any component can carry a tooltip"),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Preferred placement (may flip/shift)",
                    self.preview(
                        row(theme)
                            .child(
                                Button::new("Bottom-end")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip(BOTTOM_END_TOOLTIP),
                            )
                            .child(
                                Button::new("Left")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip(
                                        TooltipConfig::new("Preferred left")
                                            .placement(OverlayPlacement::Left),
                                    ),
                            )
                            .child(
                                Button::new("Top-start")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip(
                                        TooltipConfig::new("Preferred top-start")
                                            .placement(OverlayPlacement::TopStart),
                                    ),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Fixed placement (never changes side)",
                    self.preview(
                        row(theme)
                            .child(
                                Button::new("Fixed right")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip(FIXED_RIGHT_TOOLTIP),
                            )
                            .child(
                                Button::new("Fixed top")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip(
                                        TooltipConfig::new("Fixed top")
                                            .fixed(OverlayPlacement::Top),
                                    ),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Custom placement, gap and offsets",
                    self.preview(
                        row(theme)
                            .child(
                                Button::new("Custom")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip(CUSTOM_TOOLTIP),
                            )
                            .child(
                                Button::new("Wide gap")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip(
                                        TooltipConfig::new("Gap: 24px")
                                            .placement(OverlayPlacement::Bottom)
                                            .gap(24.0),
                                    ),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Hover & hide delays",
                    self.preview(
                        row(theme)
                            .child(
                                Button::new("Delayed tooltip")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip(DELAYED_TOOLTIP),
                            )
                            .child(
                                Button::new("Instant")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip("No delay (default)"),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Keyboard focus trigger",
                    self.preview(
                        row(theme).child(
                            Button::new("Tab to me")
                                .variant(ButtonVariant::Secondary)
                                .focus_handle(self.tooltip_focus.clone())
                                .tooltip("Shown on hover or keyboard focus"),
                        ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Reusable const config on many triggers",
                    self.preview(
                        row(theme)
                            .child(
                                Button::new("First")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip(SAVE_TOOLTIP),
                            )
                            .child(
                                Button::new("Second")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip(SAVE_TOOLTIP),
                            )
                            .child(
                                Button::new("Third")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip(SAVE_TOOLTIP),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Custom content and raw GPUI elements",
                    self.preview(
                        row(theme)
                            .child(
                                Button::new("Rich tooltip")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip(
                                        Tooltip::text("Exported")
                                            .content(
                                                div().flex().flex_col().child("Exported report")
                                                    .child("12 MB · just now"),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .p(theme.tokens.spacing(2.0))
                                    .rounded_token(&theme.tokens, Radius::Sm)
                                    .bg(theme.colors.get(SemanticColor::Muted))
                                    .child("Raw GPUI div")
                                    .tooltip("Raw GPUI elements work too"),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Window-edge triggers",
                    self.preview(
                        div()
                            .flex()
                            .flex_row()
                            .justify_between()
                            .w_full()
                            .child(
                                Button::new("Top-left corner")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip(
                                        TooltipConfig::new("Auto near the left edge")
                                            .placement(OverlayPlacement::TopStart),
                                    ),
                            )
                            .child(
                                Button::new("Top-right corner")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip(
                                        TooltipConfig::new("Auto near the right edge")
                                            .placement(OverlayPlacement::TopEnd),
                                    ),
                            ),
                    ),
                ),
            )
            .child(self.section("Notes", self.preview(div().typography_token(&theme.tokens, TextSize::Sm, Weight::Normal, LineHeight::Normal).text_theme(theme, SemanticColor::MutedForeground).child("Default is Adaptive Auto: the side is chosen from real trigger bounds, bubble size, and viewport space, with an 8px gap. Fixed placements never change side; when no side has usable room the bubble shrinks or hides — it never covers its trigger. Tooltips appear on hover or keyboard focus; show/hide delays are configurable (default immediate) and pending timers cancel when the pointer leaves or focus moves away. GPUI 0.2.2 has no focus-visible distinction, so focus shows the tooltip just like hover."))))
    }
}
