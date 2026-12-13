//! Showcase overlays pages (grouped by category; see `pages/mod.rs`).

use super::helpers::{note, row, snippet};
use crate::app::Showcase;
use plainui::gpui::{
    Context, Div, InteractiveElement, IntoElement, ParentElement, Styled, div, px,
};
use plainui::prelude::*;
use plainui::semantic::SemanticColor;
use plainui::styling::TokenStyleExt;
use plainui::theme::Theme;
use plainui::tokens::{LineHeight, Radius, TextSize, Weight};

const POPOVER_CFG: PopoverConfig = PopoverConfig::new()
    .placement(OverlayPlacement::BottomStart)
    .gap_px(8.0);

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
    #[allow(clippy::too_many_lines)] // declarative page composition
    pub(crate) fn accessibility_page(&mut self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let window_id = cx.active_window().map(|handle| handle.window_id());
        let tree_rows: Vec<String> = window_id.map_or_default(|id| {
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
        });
        let hc = system_high_contrast();
        let cfg = plainui::config::current();
        let hc_pref = cfg.accessibility.high_contrast;
        let hc_policy = cfg.effective_high_contrast_policy();
        let hc_effective = effective_high_contrast();
        let hc_polarity =
            system_high_contrast_palette().map_or(theme.mode, |palette| palette.theme_mode());
        let glass_effect = GlassMaterial::frosted().resolve(theme, false);
        let glass_alpha = glass_effect
            .background
            .map_or(0.0, |color| color.resolve(theme).a);
        let glass_blur = glass_effect.backdrop_blur.is_some();
        let fg = theme.colors.get(SemanticColor::Foreground);
        let bg = theme.colors.get(SemanticColor::Background);
        let ratio = contrast_ratio(fg, bg);
        let effective_motion = MotionPreference::System.effective();

        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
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
                "System preferences & high-contrast theme",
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
                            "Preference = {hc_pref:?} · Policy = {} · Effective HC = {hc_effective} · Polarity = {hc_polarity:?}",
                            hc_policy.name()
                        ),
                    ))
                    .child(demo_label(
                        theme,
                        &format!(
                            "Foreground/Background contrast = {ratio:.2}:1 (AA ≥ 4.5: {} · AAA ≥ 7.0: {})",
                            if meets_contrast(fg, bg, ContrastLevel::AaNormal) { "pass" } else { "fail" },
                            if meets_contrast(fg, bg, ContrastLevel::AaaNormal) { "pass" } else { "fail" }
                        ),
                    ))
                    .child(demo_label(
                        theme,
                        &format!(
                            "GlassMaterial::frosted().resolve() → alpha = {glass_alpha:.2}, backdrop_blur = {glass_blur} (forces opaque 1.0 with zero blur when HC is active)",
                        ),
                    ))
                    .child(demo_label(
                        theme,
                        &format!("MotionPreference::System.effective() = {effective_motion:?}"),
                    ))
                    .child(note(
                        theme,
                        "Use the Appearance popover (top-right) to test HC: System / On / Off and HighContrastThemePolicy (Adapt All vs System Only). Active high-contrast maps OS SystemColor tokens (or built-in WCAG AAA ≥ 7.0:1 palettes) while forcing opaque alpha = 1.0 glass fallbacks with zero backdrop capture.",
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
                                            name == "Programmatic invoke target"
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

    #[allow(clippy::too_many_lines)] // declarative page composition
    pub(crate) fn overlays_page(&mut self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let weak_dialog = Self::weak(cx);
        let weak_alert = Self::weak(cx);
        let weak_drawer = Self::weak(cx);
        let weak_event = Self::weak(cx);
        let weak_flyout = Self::weak(cx);
        let flyout_status = self.glass_flyout_handle.surface_status(cx);
        let flyout_phase = self.glass_flyout_handle.phase();
        let flyout_placement = self.glass_flyout_placement;
        let flyout_collision = self.glass_flyout_collision;
        let flyout_enabled = self.glass_flyout_enabled;
        let flyout_reduced = self.glass_flyout_reduced;
        let flyout_handle = self.glass_flyout_handle.clone();
        let flyout_volume = self.glass_flyout_volume.clone();
        let flyout_mute = self.glass_flyout_mute.clone();
        let flyout_cfg = GlassFlyoutConfig::new()
            .placement(flyout_placement)
            .collision(flyout_collision)
            .elevation(Elevation::Flyout)
            .glass_enabled(flyout_enabled)
            .reduced_transparency(flyout_reduced);

        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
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
                            .content(Label::new("Header, content, and footer slots."))
                            .footer(Label::new("Footer slot")),
                    ),
            ))
            .child(self.section(
                "Glass Flyout",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(snippet(
                        theme,
                        "let flyout = GlassFlyout::new(\"tray-audio\")\n    .handle(&self.glass_flyout_handle)\n    .config(GlassFlyoutConfig::new().placement(OverlayPlacement::Top).collision(FlyoutCollision::Flip))\n    .trigger_focus(self.glass_flyout_focus.clone())\n    .trigger(Button::new(\"Quick audio\").focus_handle(self.glass_flyout_focus.clone()))\n    .content(controls);",
                    ))
                    .child(
                        row(theme)
                            .child(
                                Button::new(format!("Placement: {flyout_placement:?}"))
                                    .variant(ButtonVariant::Secondary)
                                    .on_click({
                                        let weak = weak_flyout.clone();
                                        move |_event, _window, app| {
                                            let _ = weak.update(app, |this, cx| {
                                                this.glass_flyout_placement = match this.glass_flyout_placement {
                                                    OverlayPlacement::Top => OverlayPlacement::Bottom,
                                                    OverlayPlacement::Bottom => OverlayPlacement::Left,
                                                    OverlayPlacement::Left => OverlayPlacement::Right,
                                                    _ => OverlayPlacement::Top,
                                                };
                                                cx.notify();
                                            });
                                        }
                                    }),
                            )
                            .child(
                                Button::new(format!("Collision: {flyout_collision:?}"))
                                    .variant(ButtonVariant::Secondary)
                                    .on_click({
                                        let weak = weak_flyout.clone();
                                        move |_event, _window, app| {
                                            let _ = weak.update(app, |this, cx| {
                                                this.glass_flyout_collision = match this.glass_flyout_collision {
                                                    FlyoutCollision::Flip => FlyoutCollision::Clamp,
                                                    FlyoutCollision::Clamp => FlyoutCollision::None,
                                                    FlyoutCollision::None => FlyoutCollision::Flip,
                                                };
                                                cx.notify();
                                            });
                                        }
                                    }),
                            )
                            .child(
                                Switch::new("showcase-flyout-glass", flyout_enabled)
                                    .label("Glass enabled")
                                    .on_change({
                                        let weak = weak_flyout.clone();
                                        move |enabled, _window, app| {
                                            let _ = weak.update(app, |this, cx| {
                                                this.glass_flyout_enabled = enabled;
                                                cx.notify();
                                            });
                                        }
                                    }),
                            )
                            .child(
                                Switch::new("showcase-flyout-reduced", flyout_reduced)
                                    .label("Reduced transparency")
                                    .on_change({
                                        let weak = weak_flyout.clone();
                                        move |reduced, _window, app| {
                                            let _ = weak.update(app, |this, cx| {
                                                this.glass_flyout_reduced = reduced;
                                                cx.notify();
                                            });
                                        }
                                    }),
                            ),
                    )
                    .child(
                        row(theme)
                            .child(
                                GlassFlyout::new("showcase-glass-flyout")
                                    .handle(&flyout_handle)
                                    .config(flyout_cfg)
                                    .accessible_label("Quick Audio Controls")
                                    .trigger_focus(self.glass_flyout_focus.clone())
                                    .trigger(
                                        Button::new("Quick audio (click or Enter/Space)")
                                            .focus_handle(self.glass_flyout_focus.clone()),
                                    )
                                    .header(Label::new("Quick Audio"))
                                    .content_builder({
                                        let volume = flyout_volume.clone();
                                        let mute = flyout_mute.clone();
                                        let handle = flyout_handle.clone();
                                        let weak = weak_flyout.clone();
                                        move |ctx| {
                                            let vol = volume.get();
                                            let muted = mute.get();
                                            let handle_close = handle.clone();
                                            let weak_vol = weak.clone();
                                            let weak_mute = weak.clone();
                                            div()
                                                .w(px(240.0))
                                                .flex()
                                                .flex_col()
                                                .gap(ctx.theme.tokens.spacing(2.5))
                                                .child(Label::new(if muted {
                                                    "Output: Muted".to_string()
                                                } else {
                                                    format!("Volume: {vol:.0}%")
                                                }))
                                                .child(
                                                    Slider::uncontrolled(
                                                        "showcase-flyout-volume",
                                                        0.0,
                                                        100.0,
                                                        volume.clone(),
                                                    )
                                                    .on_change(move |_v, _window, app| {
                                                        let _ = weak_vol.update(app, |_, cx| {
                                                            cx.notify();
                                                        });
                                                    }),
                                                )
                                                .child(
                                                    Switch::uncontrolled(
                                                        "showcase-flyout-mute",
                                                        mute.clone(),
                                                    )
                                                    .label("Mute output")
                                                    .on_change(move |_v, _window, app| {
                                                        let _ = weak_mute.update(app, |_, cx| {
                                                            cx.notify();
                                                        });
                                                    }),
                                                )
                                                .child(
                                                    Button::new("Dismiss (Esc / outside click)")
                                                        .variant(ButtonVariant::Secondary)
                                                        .size(ButtonSize::Sm)
                                                        .on_click(move |_event, window, app| {
                                                            handle_close.dismiss(window, app);
                                                        }),
                                                )
                                                .into_any_element()
                                        }
                                    })
                                    .on_open_change({
                                        let weak = weak_flyout.clone();
                                        move |open, reason, _window, app| {
                                            let _ = weak.update(app, |this, cx| {
                                                this.last_event = format!(
                                                    "GlassFlyout: {} ({reason:?})",
                                                    if open { "open" } else { "closed" }
                                                );
                                                cx.notify();
                                            });
                                        }
                                    }),
                            )
                            .child(demo_label(
                                theme,
                                &format!(
                                    "phase: {flyout_phase:?} | surface: {:?} ({})",
                                    flyout_status.state, flyout_status.reason
                                ),
                            )),
                    )
                    .child(note(
                        theme,
                        "Anchored glass flyout using Elevation::Flyout and PresenceView. Focus the trigger and press Enter/Space to open; press Escape or click outside to dismiss and return focus to the trigger. Switching Glass enabled off or enabling Reduced transparency reports Off status while keeping all dismissal paths working.",
                    )),
            ))
            .child(self.section(
                "Dropdown menu",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        DropdownMenu::new()
                            .id("preview-dropdown")
                            .trigger(div().w(px(224.0)).flex().flex_col().child(Button::new("Open menu")))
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
            ))
            .child(self.section(
                "Context menu",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        ContextMenu::new()
                            .id("preview-context")
                            .trigger_focus(self.context_focus.clone())
                            .trigger(
                                div()
                                    .id("context-target")
                                    .track_focus(&self.context_focus)
                                    .tab_stop(true)
                                    .focus({let ring = theme.colors.focus_ring; move |style| style.border_color(ring)})
                                    .w(px(360.0))
                                    .h(px(96.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_token(&theme.tokens, Radius::Lg)
                                    .border_1()
                                    .border_color(theme.colors.get(SemanticColor::Border))
                                    .bg(theme.colors.get(SemanticColor::Muted))
                                    .child("Right-click or press Shift+F10"),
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
                "Dialog",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        row(theme).child(Button::new("Open dialog").on_click({
                            let weak = weak_dialog.clone();
                            move |_event, _window, app| {
                                let _ = weak.update(app, |this, cx| {
                                    this.dialog_open = true;
                                    cx.notify();
                                });
                            }
                        })),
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
                            .content(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(theme.tokens.spacing(3.0))
                                    .child(Label::new("Dialog body."))
                                    .child(
                                        Popover::new()
                                            .trigger(Button::new("Nested popover"))
                                            .content(Label::new("Nested content")),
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
            ))
            .child(self.section(
                "Alert dialog",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        row(theme).child(Button::new("Delete item").variant(ButtonVariant::Destructive).on_click({
                            let weak = weak_alert.clone();
                            move |_event, _window, app| {
                                let _ = weak.update(app, |this, cx| {
                                    this.alert_open = true;
                                    cx.notify();
                                });
                            }
                        })),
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
                            .title("Delete item?")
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
                                        this.last_event = "Item deleted".to_string();
                                        cx.notify();
                                    });
                                }
                            }),
                    ),
            ))
            .child(self.section(
                "Drawer",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        row(theme).child(Button::new("Open drawer").on_click({
                            let weak = weak_drawer.clone();
                            move |_event, _window, app| {
                                let _ = weak.update(app, |this, cx| {
                                    this.drawer_open = true;
                                    cx.notify();
                                });
                            }
                        })),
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
                            .content(Label::new("Drawer content")),
                    ),
            ))
            .child(self.section(
                "Toast",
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
                                Button::new("Notify success").on_click({
                                    let weak = weak_event.clone();
                                    move |_event, _window, app| {
                                        let _ = weak.update(app, |this, cx| {
                                            this.last_event = "Toast: Success".to_string();
                                            let _ = notify_toast(
                                                cx,
                                                ToastData::success("Success"),
                                            );
                                            cx.notify();
                                        });
                                    }
                                }),
                            )
                            .child(
                                Button::new("Notify persistent").on_click({
                                    let weak = weak_event.clone();
                                    move |_event, _window, app| {
                                        let _ = weak.update(app, |this, cx| {
                                            this.last_event = "Toast: Information".to_string();
                                            let _ = notify_toast(
                                                cx,
                                                ToastData::info("Information")
                                                    .persistent()
                                                    .action("Action", |_window, _cx| {}),
                                            );
                                            cx.notify();
                                        });
                                    }
                                }),
                            )
                            .child(
                                Button::new("Notify loading").on_click({
                                    let weak = weak_event.clone();
                                    move |_event, _window, app| {
                                        let _ = weak.update(app, |this, cx| {
                                            this.last_event = "Toast: Loading…".to_string();
                                            let _ = notify_toast(
                                                cx,
                                                ToastData::loading("Loading…"),
                                            );
                                            cx.notify();
                                        });
                                    }
                                }),
                            ),
                    )
            ))
            .child(self.section(
                "Hover card",
                div().flex().flex_col().gap(theme.tokens.spacing(3.0)).child(
                    HoverCard::new().id("preview-hover")
                        .trigger(Button::new("Hover me").variant(ButtonVariant::Secondary))
                        .content(
                            div()
                                .flex()
                                .flex_col()
                                .gap(theme.tokens.spacing(2.0))
                                .child(Label::new("Hover card content"))
                                .child(Label::new("Stays open while hovered.")),
                        ),
                ),
            ))
            .child(
                self.section(
                    "Command palette",
                    div().flex().flex_col().gap(theme.tokens.spacing(3.0))
                        .child(
                            row(theme).child(
                                Button::new("Open palette").on_click({
                                    let weak = weak_event.clone();
                                    move |_event, _window, app| {
                                        let _ = weak.update(app, |this, cx| {
                                            this.palette_open = true;
                                            cx.notify();
                                        });
                                    }
                                }),
                            ),
                        )
                        .child(
                            CommandPalette::new()
                                .open(self.palette_open)
                                .item(CommandPaletteItem::new("open-file", "Open file"))
                                .item(CommandPaletteItem::new("new-file", "New file"))
                                .item(CommandPaletteItem::new("save", "Save"))
                                .on_select({
                                    let weak = weak_event.clone();
                                    move |_id, _window, app| {
                                        let _ = weak.update(app, |this, cx| {
                                            this.palette_open = false;
                                            cx.notify();
                                        });
                                    }
                                }),
                        ),
                ),
            )
    }

    #[allow(clippy::too_many_lines)] // declarative page composition
    pub(crate) fn tooltip_page(&self) -> Div {
        let theme = &self.theme;
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Automatic placement",
                    self.preview(
                        row(theme)
                            .child(
                                Button::new("Save changes")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip("Save changes"),
                            )
                            .child(
                                Button::new("Hover near edge")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip("Stays within the window"),
                            )
                            .child(
                                Badge::new("Badge").tooltip("Any component can carry a tooltip"),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Preferred placement",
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
                    "Fixed placement",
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
                    "Custom placement",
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
                    "Show and hide delays",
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
                    "Shared config",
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
                                        Tooltip::text("Custom content").content(
                                            div()
                                                .flex()
                                                .flex_col()
                                                .child("Content slot")
                                                .child("Secondary line"),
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
                    "Edge placement",
                    self.preview(
                        div()
                            .flex()
                            .flex_row()
                            .justify_between()
                            .w_full()
                            .max_w(px(420.0))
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
    }
}
