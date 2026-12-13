//! Showcase motion pages (grouped by category; see `pages/mod.rs`).

use super::helpers::{ENTER_FRAMES, STAGGER, caption, demo_box, note, snippet};
use crate::app::Showcase;
use plainui::components::GlassSurface;
use plainui::gpui::{Context, Div, IntoElement, ParentElement, Styled, div, px};
use plainui::prelude::*;
use plainui::semantic::SemanticColor;
use plainui::styling::TokenStyleExt;
use plainui::tokens::{LineHeight, Radius, ShadowLevel, TextSize, Weight};

impl Showcase {
    #[allow(clippy::too_many_lines)] // declarative page composition
    pub(crate) fn motion_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let weak_toggle = Self::weak(cx);

        let enter_config = AnimationConfig::new()
            .duration(600)
            .keyframes(ENTER_FRAMES)
            .fill_forwards();
        let hover_config = AnimationConfig::new()
            .duration(180)
            .translate_y(-2.0)
            .opacity(0.92);
        let programmatic = AnimationConfig::new()
            .duration(900)
            .translate_x(56.0)
            .opacity(0.45)
            .fill_forwards();

        let mut stagger_chips = Vec::new();
        for index in 0..6usize {
            let label = format!("Item {}", index + 1);
            stagger_chips.push(Badge::new(label).enter_animation(
                ("motion-stagger", index),
                staggered_animation(STAGGER, index, 6),
            ));
        }

        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(self.section_framed(
                "Enter animation (mount)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(snippet(
                        theme,
                        "element.enter_animation(\"card-in\", AnimationConfig::new()\n    .duration(600)\n    .keyframes(&[\n        Keyframe::new(0.0).opacity(0.0).translate_y(12.0),\n        Keyframe::new(1.0).opacity(1.0).translate_y(0.0),\n    ])\n    .fill_forwards())",
                    ))
                    .child(demo_box(theme, "Fades / slides in").enter_animation(
                        "motion-enter-box",
                        enter_config,
                    ))
                    .child(
                        Button::new("Config enter")
                            .config(ButtonConfig::new().enter_animation(enter_config)),
                    )
                    .child(note(
                        theme,
                        "Replays when the page is re-mounted. Opacity applies at layout (previous frame's sample), translation paints in the exact frame — see MOTION.md.",
                    )),
            ))
            .child(self.section_framed(
                "Hover & focus triggers",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(snippet(
                        theme,
                        "button.hover_animation(\"save-hover\", cfg)      // scrubs 0→1, reverses on leave\nButtonConfig::new().hover_animation(cfg)     // same, via config\nButtonConfig::new().motion(cfg, AnimationTrigger::Focus)",
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(theme.tokens.spacing(3.0))
                            .child(
                                Button::new("Hover scrub (trait)")
                                    .hover_animation("motion-hover-btn", hover_config),
                            )
                            .child(
                                Button::new("Hover scrub (config)")
                                    .config(ButtonConfig::new().hover_animation(hover_config)),
                            )
                            .child(
                                Button::new("Focus me, then Tab around")
                                    .focus_handle(self.motion_focus.clone())
                                    .config(ButtonConfig::new().motion(
                                        AnimationConfig::new().duration(200).translate_y(-3.0),
                                        AnimationTrigger::Focus,
                                    )),
                            ),
                    )
                    .child(note(
                        theme,
                        "Hover/focus/active animations scrub progress while the state holds and reverse from the current value on leave — no jump. Focus needs a real FocusHandle (Button::focus_handle).",
                    )),
            ))
            .child(self.section_framed(
                "Springs & easings",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(snippet(
                        theme,
                        "AnimationConfig::new().spring(SpringConfig::BOUNCY)\n    .translate_y(-14.0).fill_forwards()\nEasing::BackOut / Easing::ElasticOut / Easing::CubicBezier(..)",
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(theme.tokens.spacing(3.0))
                            .child(demo_box(theme, "Spring (bouncy)").animation(
                                "motion-spring-box",
                                AnimationConfig::new()
                                    .spring(SpringConfig::BOUNCY)
                                    .translate_y(-12.0)
                                    .fill_forwards(),
                            ))
                            .child(demo_box(theme, "ease-out").animation(
                                "motion-ease-out",
                                AnimationConfig::new()
                                    .duration(700)
                                    .easing(Easing::EaseOut)
                                    .translate_y(10.0)
                                    .fill_forwards(),
                            ))
                            .child(demo_box(theme, "back-out").animation(
                                "motion-back-out",
                                AnimationConfig::new()
                                    .duration(700)
                                    .easing(Easing::BackOut)
                                    .translate_y(10.0)
                                    .fill_forwards(),
                            ))
                            .child(demo_box(theme, "elastic-out").animation(
                                "motion-elastic-out",
                                AnimationConfig::new()
                                    .duration(900)
                                    .easing(Easing::ElasticOut)
                                    .translate_y(10.0)
                                    .fill_forwards(),
                            )),
                    )
                    .child(note(
                        theme,
                        "Springs are analytic (mass/stiffness/damping solved per regime, velocity-aware trajectories) — PlainUI computes them itself. Scale/rotation render through the fx capture composite on supported windows (see “Scale & rotation” below).",
                    )),
            ))
            .child(self.section_framed(
                "Programmatic control",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(snippet(
                        theme,
                        "let handle = AnimationHandle::new();\nbox.animate(\"prog\", cfg, AnimationTrigger::Programmatic)\n    .handle(handle.clone());\nhandle.play(); handle.pause(); handle.resume();\nhandle.reverse(); handle.seek(Duration::from_millis(200));\nhandle.set_speed(2.0); handle.stop();\nhandle.progress(); handle.state(); handle.is_finished();",
                    ))
                    .child(demo_box(theme, "Programmatic").animate(
                        "motion-programmatic",
                        programmatic,
                        AnimationTrigger::Programmatic,
                    ).handle(self.motion_handle.clone()))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(theme.tokens.spacing(2.0))
                            .child(Button::new("Play").variant(ButtonVariant::Secondary).on_click({
                                let handle = self.motion_handle.clone();
                                move |_event, _window, _cx| handle.play()
                            }))
                            .child(Button::new("Pause").variant(ButtonVariant::Secondary).on_click({
                                let handle = self.motion_handle.clone();
                                move |_event, _window, _cx| handle.pause()
                            }))
                            .child(Button::new("Resume").variant(ButtonVariant::Secondary).on_click({
                                let handle = self.motion_handle.clone();
                                move |_event, _window, _cx| handle.resume()
                            }))
                            .child(Button::new("Reverse").variant(ButtonVariant::Secondary).on_click({
                                let handle = self.motion_handle.clone();
                                move |_event, _window, _cx| handle.reverse()
                            }))
                            .child(Button::new("Restart").variant(ButtonVariant::Secondary).on_click({
                                let handle = self.motion_handle.clone();
                                move |_event, _window, _cx| handle.restart()
                            }))
                            .child(Button::new("Stop").variant(ButtonVariant::Secondary).on_click({
                                let handle = self.motion_handle.clone();
                                move |_event, _window, _cx| handle.stop()
                            })),
                    )
                    .child(note(
                        theme,
                        "The same AnimationConfig on another element gets its own handle/state — configs are data, playback state is per element. Press Play, then Pause/Reverse mid-flight.",
                    )),
            ))
            .child(self.section_framed(
                "Stagger",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(snippet(
                        theme,
                        "StaggerConfig::new().delay(90).order(StaggerOrder::Forward)\n    .animation(enter_cfg)\nchild.enter_animation(id, staggered_animation(stagger, index, count))",
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(theme.tokens.spacing(2.0))
                            .children(stagger_chips),
                    ),
            ))
            .child(self.section_framed(
                "Presence (enter / exit)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(theme.tokens.spacing(3.0))
                            .child(Button::new("Toggle presence").variant(ButtonVariant::Secondary).on_click({
                                let weak = weak_toggle.clone();
                                move |_event, _window, app| {
                                    let _ = weak.update(app, |this, cx| {
                                        this.motion_visible = !this.motion_visible;
                                        this.last_event = format!(
                                            "Presence: {}",
                                            if this.motion_visible { "shown" } else { "exiting…" }
                                        );
                                        cx.notify();
                                    });
                                }
                            }))
                            .child(caption(
                                theme,
                                if self.motion_visible {
                                    "visible: true"
                                } else {
                                    "visible: false (exit playing / hidden)"
                                },
                            )),
                    )
                    .child(PresenceView::new(
                        "motion-presence-box",
                        self.motion_visible,
                        demo_box(theme, "I enter and exit").into_any_element(),
                    ))
                    .child(note(
                        theme,
                        "GPUI rebuilds the tree every frame, so PresenceView keeps the child mounted while the exit runs and removes it from layout the frame after the exit finishes.",
                    )),
            ))
            .child(self.section_framed(
                "Reduced motion",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(snippet(
                        theme,
                        "element.hover_animation(id, cfg).preference(MotionPreference::Reduced)\n// or globally: [motion] preference = \"reduced\" in plainui.toml",
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(theme.tokens.spacing(3.0))
                            .child(demo_box(theme, "Full hover").hover_animation(
                                "motion-reduced-full",
                                AnimationConfig::new()
                                    .duration(400)
                                    .translate_y(-8.0)
                                    .opacity(0.85),
                            ))
                            .child(
                                demo_box(theme, "Reduced hover")
                                    .hover_animation(
                                        "motion-reduced-box",
                                        AnimationConfig::new()
                                            .duration(400)
                                            .translate_y(-8.0)
                                            .opacity(0.85),
                                    )
                                    .preference(MotionPreference::Reduced),
                            ),
                    )
                    .child(note(
                        theme,
                        "With Reduced, hover state changes are instant (no scrub). Disabled removes animation entirely. System follows GPUI's App::reduce_motion, OS settings, and the PLAINUI_REDUCED_MOTION override.",
                    )),
            ))
            .child(self.section_framed(
                "Scale & rotation (GPU capture composite)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(snippet(
                        theme,
                        "element.hover_animation(\"zoom\", AnimationConfig::new()\n    .duration(220).ease_out()\n    .scale(1.08).rotate(3.0).opacity(0.95))",
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(theme.tokens.spacing(4.0))
                            .p(theme.tokens.spacing(4.0))
                            .child(demo_box(theme, "Hover: scale+rotate").hover_animation(
                                "motion-scale-box",
                                AnimationConfig::new()
                                    .duration(220)
                                    .ease_out()
                                    .scale(1.08)
                                    .rotate(3.0)
                                    .opacity(0.95),
                            ))
                            .child(demo_box(theme, "Enter: bounce in").animation(
                                "motion-scale-enter",
                                AnimationConfig::new()
                                    .duration(700)
                                    .spring(SpringConfig::BOUNCY)
                                    .scale(1.25)
                                    .fill_forwards(),
                            )),
                    )
                    .child(note(
                        theme,
                        "Scale/rotation now render for real via the vendored GPUI fx capture composite (Windows DirectX — the only vendored fx renderer in this tree); on unsupported renderers (Blade, Metal) the values compute but do not paint. Text and children transform together; hit areas stay at layout bounds.",
                    )),
            ))
            .child(self.section_framed(
                "TOML presets (live)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(snippet(
                        theme,
                        "[animations.demo-enter]\nduration = 500\ntranslate_y = -8\nfill = \"forwards\"\n\n[components.button]\nmotion = \"demo-enter\"",
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(theme.tokens.spacing(3.0))
                            .child(
                                Button::new("animation_preset")
                                    .config(ButtonConfig::new().animation_preset("demo-enter")),
                            )
                            .child(
                                Button::new("effect_preset")
                                    .variant(ButtonVariant::Secondary)
                                    .config(ButtonConfig::new().effect_preset("demo-glow")),
                            ),
                    )
                    .child(note(
                        theme,
                        "The showcase registers demo-enter/demo-glow in code (merged over plainui.toml discovery) so these buttons work anywhere; in your app the same names come from [animations.*]/[effects.*] or PlainUIConfig presets.",
                    )),
            ))
    }

    #[allow(clippy::too_many_lines)] // declarative page composition
    pub(crate) fn effects_page(&self) -> Div {
        let theme = &self.theme;
        let caps = EffectCapabilities::current();

        let sunset = GradientConfig::new(
            StyleColor::Palette(Color::EMBER_500.family, Color::EMBER_500.shade),
            StyleColor::Palette(Color::PLUM_500.family, Color::PLUM_500.shade),
        )
        .direction(GradientDirection::ToBottomRight);
        let azure_violet = GradientConfig::new(
            StyleColor::Palette(Color::AZURE_500.family, Color::AZURE_500.shade),
            StyleColor::Palette(Color::VIOLET_500.family, Color::VIOLET_500.shade),
        )
        .direction(GradientDirection::ToRight);
        let vertical = GradientConfig::new(
            StyleColor::Semantic(SemanticColor::Primary),
            StyleColor::Semantic(SemanticColor::Background),
        )
        .direction(GradientDirection::ToBottom);

        let glow_color = StyleColor::Semantic(SemanticColor::Primary);

        let layered = EffectConfig::new()
            .radius(10.0)
            .shadow(ShadowConfig::new().offset(0.0, 2.0).blur(6.0))
            .shadow(ShadowConfig::new().offset(0.0, 8.0).blur(20.0))
            .shadow(ShadowConfig::elevation(ShadowLevel::Lg));

        let capability_row = |label: &str, supported: bool| {
            div()
                .flex()
                .flex_row()
                .gap(theme.tokens.spacing(3.0))
                .child(
                    div()
                        .w(px(220.0))
                        .typography_token(
                            &theme.tokens,
                            TextSize::Sm,
                            Weight::Medium,
                            LineHeight::Normal,
                        )
                        .text_theme(theme, SemanticColor::Foreground)
                        .child(label.to_string()),
                )
                .child(caption(
                    theme,
                    if supported {
                        "supported — rendered"
                    } else {
                        "unavailable on this renderer — skipped, never faked"
                    },
                ))
        };

        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(self.section_framed(
                "Linear gradients (real)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(snippet(
                        theme,
                        "EffectConfig::new().gradient(GradientConfig::new(from, to)\n    .direction(GradientDirection::ToBottomRight))\n// raw divs: plainui::effects::apply_effect(div(), &effect, &theme)",
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(theme.tokens.spacing(3.0))
                            .child(apply_effect(
                                div()
                                    .w(px(180.0))
                                    .min_h(px(64.0))
                                    .rounded_token(&theme.tokens, Radius::Md)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_theme(theme, SemanticColor::PrimaryForeground)
                                    .child("ember → plum"),
                                &EffectConfig::new().gradient(sunset),
                                theme,
                            ))
                            .child(apply_effect(
                                div()
                                    .w(px(180.0))
                                    .min_h(px(64.0))
                                    .rounded_token(&theme.tokens, Radius::Md)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_theme(theme, SemanticColor::PrimaryForeground)
                                    .child("azure → violet"),
                                &EffectConfig::new().gradient(azure_violet),
                                theme,
                            ))
                            .child(apply_effect(
                                div()
                                    .w(px(180.0))
                                    .min_h(px(64.0))
                                    .rounded_token(&theme.tokens, Radius::Md)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_theme(theme, SemanticColor::PrimaryForeground)
                                    .child("primary → background"),
                                &EffectConfig::new().gradient(vertical),
                                theme,
                            )),
                    ),
            ))
            .child(self.section_framed(
                "Layered shadows & elevation",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(snippet(
                        theme,
                        "EffectConfig::elevation(ShadowLevel::Lg)\nEffectConfig::new().shadow(s1).shadow(s2).shadow(s3)  // up to 4 layers",
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(theme.tokens.spacing(4.0))
                            .p(theme.tokens.spacing(2.0))
                            .child(
                                div()
                                    .w(px(160.0))
                                    .h(px(64.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .bg(theme.colors.get(SemanticColor::SurfaceElevated))
                                    .child("elevation Lg")
                                    .effect(
                                        "fx-elevation-card",
                                        EffectConfig::elevation(ShadowLevel::Lg),
                                    ),
                            )
                            .child(
                                div()
                                    .w(px(160.0))
                                    .h(px(64.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .bg(theme.colors.get(SemanticColor::SurfaceElevated))
                                    .child("three layers")
                                    .effect("fx-layered-card", layered),
                            ),
                    ),
            ))
            .child(self.section_framed(
                "Glass (legacy composition, no backdrop blur)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(snippet(
                        theme,
                        "EffectConfig::glass()\n// translucent surface + border + soft shadow.\n// This legacy composition does NOT blur the backdrop —\n// real backdrop blur lives on the GPU page (fx glass).",
                    ))
                    .child(apply_effect(
                        div()
                            .w(px(360.0))
                            .p(theme.tokens.spacing(4.0))
                            .rounded_token(&theme.tokens, Radius::Lg)
                            .child(apply_effect(
                                div()
                                    .p(theme.tokens.spacing(4.0))
                                    .child("Glass panel over a gradient. Translucent, bordered, softly shadowed — but the gradient behind stays sharp: this legacy composition has no backdrop blur (real fx backdrop blur is on the GPU page)."),
                                &EffectConfig::glass(),
                                theme,
                            )),
                        &EffectConfig::new().gradient(azure_violet),
                        theme,
                    )),
            ))
            .child(self.section_framed(
                "Glow (layered shadows)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(snippet(
                        theme,
                        "EffectConfig::glow(StyleColor::Semantic(SemanticColor::Primary))",
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(theme.tokens.spacing(4.0))
                            .p(theme.tokens.spacing(3.0))
                            .child(
                                Button::new("Glowing button")
                                    .effect("fx-glow-button", EffectConfig::glow(glow_color)),
                            )
                            .child(
                                demo_box(theme, "Glow preset")
                                    .effect("fx-glow-box", EffectConfig::glow(glow_color)),
                            ),
                    ),
            ))
            .child(self.section_framed(
                "Transform (translate real; scale/rotate via fx)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(snippet(
                        theme,
                        "element.transform(\"shifted\", TransformConfig::new()\n    .translate(10.0, 0.0)   // rendered (paint offset)\n    .scale(1.25)            // rendered on fx-supported windows (DirectX)\n    .rotate(12.0))          // rendered on fx-supported windows (DirectX)",
                    ))
                    .child(
                        Button::new("Shifted +10px")
                            .variant(ButtonVariant::Secondary)
                            .transform(
                                "fx-transform-button",
                                TransformConfig::new()
                                    .translate(10.0, 0.0)
                                    .scale(1.25)
                                    .rotate(12.0),
                            ),
                    )
                    .child(note(
                        theme,
                        "The +10px translation always renders; scale/rotation render through the fx capture composite on supported windows (DirectX) and are capability-gated elsewhere — see the capability table below.",
                    )),
            ))
            .child(self.section(
                "Capabilities (window-less baseline; fx parts need a supported window)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(2.0))
                    .child(capability_row("linear gradients", caps.linear_gradient))
                    .child(capability_row("multiple box shadows", caps.multiple_shadows))
                    .child(capability_row("opacity", caps.opacity))
                    .child(capability_row("paint translation", caps.translate))
                    .child(capability_row("scale transform", caps.scale))
                    .child(capability_row("rotation transform", caps.rotate))
                    .child(capability_row("blur", caps.blur))
                    .child(capability_row("backdrop blur", caps.backdrop_blur))
                    .child(capability_row("radial gradients", caps.radial_gradient))
                    .child(capability_row("colour filters", caps.color_filter))
                    .child(note(
                        theme,
                        "EffectCapabilities::current() is the machine-readable form of this table. Configs may carry gated values (forward-compatible); rendering skips them instead of faking them.",
                    )),
            ))
            .child(self.section_framed(
                "TOML presets (live)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(snippet(
                        theme,
                        "[gradients.brand]\nfrom = \"#2563EB\"\nto = \"#7C3AED\"\ndirection = \"to-right\"\n\n[effects.lifted]\ngradient = \"brand\"\nradius = 10\n\n[[effects.lifted.shadows]]\nlevel = \"lg\"",
                    ))
                    .child(
                        Button::new("effect_preset demo")
                            .variant(ButtonVariant::Secondary)
                            .effect_preset("fx-toml-button", "demo-glow"),
                    )
                    .child(note(
                        theme,
                        "demo-glow is registered by the showcase in code; in your app it comes from [effects.demo-glow] or PlainUIConfig::effect_preset(...). Unknown preset names resolve to the empty effect (documented fallback).",
                    )),
            ))
    }

    #[allow(clippy::too_many_lines)] // declarative page composition
    pub(crate) fn glass_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let weak_elevation = Self::weak(cx);
        let level_tile = |level: Elevation| {
            GlassSurface::new(("glass-elevation", level as usize))
                .theme(theme.clone())
                .elevation(level)
                .child(
                    div()
                        .w(px(84.0))
                        .px(theme.tokens.spacing(3.0))
                        .py(theme.tokens.spacing(2.5))
                        .text_theme(theme, SemanticColor::Foreground)
                        .child(level.name()),
                )
                .into_any_element()
        };
        let elevation_target = self.glass_elevation.target();
        let renderer_caps = RendererCapabilities::current();
        let caps = plainui::glass::GlassCapabilities {
            custom_optics: renderer_caps.custom_shader,
            backdrop_blur: renderer_caps.backdrop_sampling,
            tint_only: !renderer_caps.backdrop_sampling,
        };
        let chip = |id: &'static str, label: &'static str, material: GlassMaterial| {
            div()
                .px(theme.tokens.spacing(3.5))
                .py(theme.tokens.spacing(2.5))
                .text_theme(theme, SemanticColor::Foreground)
                .child(label.to_string())
                .glass(id, material, theme)
                .into_any_element()
        };
        let grade = AdvancedGradientConfig::linear(
            35.0,
            StyleColor::Semantic(SemanticColor::Primary),
            StyleColor::Semantic(SemanticColor::Accent),
        );
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(self.section(
                "Capability truth (this window)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(2.0))
                    .child(note(theme, &format!("full glass optics (custom shader): {} | backdrop blur composition: {} | tint-only composition: {}", caps.custom_optics, caps.backdrop_blur, caps.tint_only)))
                    .child(note(theme, "On DirectX the built-in glass fragment refracts/blurs the live backdrop per pixel. On Blade and Metal fx reports unavailable: only the translucent tint composition renders. Nothing is faked.")),
            ))
            .child(self.section(
                "Materials over a live gradient backdrop",
                div()
                    .relative()
                    .w(px(520.0))
                    .h(px(190.0))
                    .child(
                        PlainBox::new()
                            .style(Style::new().w(520.0).h(190.0).rounded(10.0))
                            .effect("glass-backdrop", EffectConfig::new().advanced_gradient(grade)),
                    )
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(theme.tokens.spacing(3.0))
                            .items_center()
                            .p(px(16.0))
                            .children([
                                chip("glass-liquid", "Liquid", GlassMaterial::liquid()),
                                chip("glass-frosted", "Frosted", GlassMaterial::frosted()),
                                chip("glass-clear", "Clear", GlassMaterial::clear()),
                                chip("glass-acrylic", "Acrylic", GlassMaterial::acrylic()),
                                chip("glass-smoked", "Smoked", GlassMaterial::smoked()),
                                chip("glass-prismatic", "Prismatic", GlassMaterial::prismatic()),
                            ]),
                    ),
            ))
            .child(self.section(
                "Surface elevation (token-driven levels)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(note(theme, "GlassSurface::elevation(level) takes the shadow token, base preset, blur/edge-light/tint scales and layer from Tokens::elevations. The animated surface lerps GlassMaterial between levels over DurationToken::Normal; with reduced motion the change is instant."))
                    .child(
                        div()
                            .relative()
                            .w(px(600.0))
                            .h(px(240.0))
                            .child(
                                PlainBox::new()
                                    .style(Style::new().w(600.0).h(240.0).rounded(10.0))
                                    .effect("glass-elevation-backdrop", EffectConfig::new().advanced_gradient(grade)),
                            )
                            .child(
                                div()
                                    .absolute()
                                    .inset_0()
                                    .flex()
                                    .flex_col()
                                    .justify_between()
                                    .p(px(20.0))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .gap(theme.tokens.spacing(4.0))
                                            .children(Elevation::ALL.map(level_tile)),
                                    )
                                    .child(
                                        GlassSurface::new("glass-elevation-animated")
                                            .theme(theme.clone())
                                            .transition(&self.glass_elevation)
                                            .child(
                                                div()
                                                    .px(theme.tokens.spacing(4.0))
                                                    .py(theme.tokens.spacing(3.0))
                                                    .text_theme(theme, SemanticColor::Foreground)
                                                    .child(format!("Animated surface: {}", elevation_target.name())),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        Button::new(format!("Raise to {}", elevation_target.next().name()))
                            .variant(ButtonVariant::Secondary)
                            .on_click(move |_event, _window, app| {
                                let _ = weak_elevation.update(app, |this, cx| {
                                    let next = this.glass_elevation.target().next();
                                    let theme = this.theme.clone();
                                    this.glass_elevation.animate_to(next, &theme, cx);
                                    cx.notify();
                                });
                            }),
                    )
                    .child(snippet(theme, "GlassSurface::new(\"flyout\").elevation(Elevation::Flyout).child(menu);\n\n// Animated: keep an ElevationTransition in your view state.\nself.elevation.animate_to(Elevation::Modal, &theme, cx);\nGlassSurface::new(\"panel\").transition(&self.elevation).child(content);")),
            ))
            .child(self.section_framed(
                "Reduced transparency (opaque surface, no backdrop sampling)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(note(theme, "resolve(theme, true) / GlassMaterial::reduced_transparency(true): opaque tint + border + radius + shadow only."))
                    .child(
                        div()
                            .px(theme.tokens.spacing(3.5))
                            .py(theme.tokens.spacing(2.5))
                            .child("Frosted, reduced".to_string())
                            .glass_resolved(
                                "glass-reduced",
                                GlassMaterial::frosted(),
                                theme,
                                true,
                            )
                            .into_any_element(),
                    ),
            ))
            .child(self.section(
                "Custom material + named TOML preset",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(snippet(theme, "let panel = GlassMaterial::liquid()\n    .tint(StyleColor::Semantic(SemanticColor::Surface))\n    .thickness(22.0)\n    .quality(GlassQuality::High);\nchip.glass(\"panel\", panel, &theme);\n\n// [glass.brand] in plainui.toml, then:\nchip.glass_preset(\"brand-chip\", \"brand\", &theme); // unknown names fall back to frosted"))
                    .child(note(theme, "Animated materials: GlassMaterial::lerp / Interpolate drives fields through the Motion engine; the compiled pipeline never changes. Nested glass composites in paint order (each layer samples the already-painted backdrop).")),
            ))
    }
}
