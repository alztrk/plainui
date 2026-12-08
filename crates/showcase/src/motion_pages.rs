//! Motion Engine and Visual Effects Engine gallery pages.
//! Every demo renders real PlainUI components through the public
//! motion/effects APIs; capability notes state GPUI 0.2.2 limits
//! honestly (no scale/rotate rendering, no blur/backdrop blur,
//! no colour filters — see `MOTION.md` / `EFFECTS.md`).

use super::Showcase;
use super::guide_pages::{note, snippet};
use plainui::gpui::{Context, Div, IntoElement, ParentElement, Styled, div, px};
use plainui::prelude::*;
use plainui::semantic::SemanticColor;
use plainui::styling::TokenStyleExt;
use plainui::theme::Theme;
use plainui::tokens::{LineHeight, Radius, ShadowLevel, TextSize, Weight};

const ENTER_FRAMES: &[Keyframe] = &[
    Keyframe::new(0.0).opacity(0.0).translate_y(12.0),
    Keyframe::new(1.0).opacity(1.0).translate_y(0.0),
];

const STAGGER: StaggerConfig = StaggerConfig::new()
    .delay(90)
    .order(StaggerOrder::Forward)
    .animation(
        AnimationConfig::new()
            .duration(450)
            .keyframes(ENTER_FRAMES)
            .fill_forwards(),
    );

fn demo_box(theme: &Theme, label: &str) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .w(px(180.0))
        .h(px(64.0))
        .p(theme.tokens.spacing(3.0))
        .rounded_token(&theme.tokens, Radius::Md)
        .bg(theme.colors.get(SemanticColor::Primary))
        .text_color(theme.colors.get(SemanticColor::PrimaryForeground))
        .child(label.to_string())
}

fn caption(theme: &Theme, text: &str) -> Div {
    div()
        .typography_token(
            &theme.tokens,
            TextSize::Sm,
            Weight::Normal,
            LineHeight::Normal,
        )
        .text_theme(theme, SemanticColor::MutedForeground)
        .child(text.to_string())
}

impl Showcase {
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
            .gap(theme.tokens.spacing(8.0))
            .child(self.section(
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
            .child(self.section(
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
            .child(self.section(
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
                        "Springs are analytic (mass/stiffness/damping solved per regime, velocity-aware trajectories) — GPUI 0.2.2 has no with_spring, so PlainUI computes them. Scale/rotation targets are computed but not rendered (no public transform API).",
                    )),
            ))
            .child(self.section(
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
            .child(self.section(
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
            .child(self.section(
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
            .child(self.section(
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
                        "With Reduced, hover state changes are instant (no scrub). Disabled removes animation entirely. GPUI 0.2.2 exposes no OS reduced-motion query, so System follows PLAINUI_REDUCED_MOTION / config.",
                    )),
            ))
            .child(self.section(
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
                        "Scale/rotation now render for real via the vendored GPUI fx capture composite (Windows/Linux); on unsupported renderers the values compute but do not paint. Text and children transform together; hit areas stay at layout bounds.",
                    )),
            ))
            .child(self.section(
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
                        "not in GPUI 0.2.2 public API — skipped, never faked"
                    },
                ))
        };

        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.section(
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
                                    .h(px(64.0))
                                    .rounded_token(&theme.tokens, Radius::Md)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_color(plainui::gpui::hsla(0.0, 0.0, 1.0, 1.0))
                                    .child("ember → plum"),
                                &EffectConfig::new().gradient(sunset),
                                theme,
                            ))
                            .child(apply_effect(
                                div()
                                    .w(px(180.0))
                                    .h(px(64.0))
                                    .rounded_token(&theme.tokens, Radius::Md)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_color(plainui::gpui::hsla(0.0, 0.0, 1.0, 1.0))
                                    .child("azure → violet"),
                                &EffectConfig::new().gradient(azure_violet),
                                theme,
                            ))
                            .child(apply_effect(
                                div()
                                    .w(px(180.0))
                                    .h(px(64.0))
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
            .child(self.section(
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
            .child(self.section(
                "Glass (composition, no backdrop blur)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(snippet(
                        theme,
                        "EffectConfig::glass()\n// translucent surface + border + soft shadow.\n// GPUI 0.2.2 has no backdrop blur — the gradient behind\n// is NOT blurred (documented in EFFECTS.md).",
                    ))
                    .child(apply_effect(
                        div()
                            .w(px(360.0))
                            .p(theme.tokens.spacing(4.0))
                            .rounded_token(&theme.tokens, Radius::Lg)
                            .child(apply_effect(
                                div()
                                    .p(theme.tokens.spacing(4.0))
                                    .child("Glass panel over a gradient. Translucent, bordered, softly shadowed — but the gradient behind stays sharp: there is no backdrop blur in GPUI 0.2.2."),
                                &EffectConfig::glass(),
                                theme,
                            )),
                        &EffectConfig::new().gradient(azure_violet),
                        theme,
                    )),
            ))
            .child(self.section(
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
            .child(self.section(
                "Transform (translate real; scale/rotate gated)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(snippet(
                        theme,
                        "element.transform(\"shifted\", TransformConfig::new()\n    .translate(10.0, 0.0)   // rendered (paint offset)\n    .scale(1.25)            // computed only — not rendered\n    .rotate(12.0))          // computed only — not rendered",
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
                        "Only the +10px translation renders. Scale/rotation are stored and reported (AnimationHandle progress) but GPUI 0.2.2 exposes no public transform — see the capability table below.",
                    )),
            ))
            .child(self.section(
                "Capabilities (pinned GPUI 0.2.2 public API)",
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
            .child(self.section(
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
}

fn plain_box(theme: &Theme, label: &str) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .w(px(180.0))
        .h(px(64.0))
        .p(theme.tokens.spacing(3.0))
        .text_color(plainui::gpui::hsla(0.0, 0.0, 1.0, 1.0))
        .child(label.to_string())
}

impl Showcase {
    pub(crate) fn connected_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let weak = Self::weak(cx);
        let log_open = |label: &'static str| {
            let weak = weak.clone();
            move |open: bool, _window: &mut plainui::gpui::Window, app: &mut plainui::gpui::App| {
                let _ = weak.update(app, |this, cx| {
                    this.last_event =
                        format!("{label}: menu {}", if open { "opened" } else { "closed" });
                    cx.notify();
                });
            }
        };

        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(self.section(
                "SplitButton: one outer shape, square junction",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(snippet(
                        theme,
                        "// Main segment Join::First + chevron segment Join::Last,
// both from the shared button core (ConnectedGeometry):
// outer corners rounded, junction corners exactly 0,
// borders overlap by exactly 1px (shared border).",
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(theme.tokens.spacing(4.0))
                            .child(
                                SplitButton::new(
                                    Button::with_id("conn-split-sm", "Small")
                                        .size(ButtonSize::Sm)
                                        .variant(ButtonVariant::Secondary),
                                    false,
                                )
                                .on_open_change(log_open("Small split")),
                            )
                            .child(
                                SplitButton::new(
                                    Button::with_id("conn-split-md", "Save as"),
                                    false,
                                )
                                .on_open_change(log_open("Save-as split")),
                            )
                            .child(
                                SplitButton::new(
                                    Button::with_id("conn-split-lg", "Deploy")
                                        .size(ButtonSize::Lg)
                                        .variant(ButtonVariant::Destructive),
                                    false,
                                )
                                .on_open_change(log_open("Deploy split")),
                            )
                            .child(
                                SplitButton::new(
                                    Button::with_id("conn-split-off", "Disabled")
                                        .disabled(true),
                                    false,
                                ),
                            ),
                    )
                    .child(note(
                        theme,
                        "The chevron is a joined button-core segment with an Icon Engine glyph — not a standalone rounded icon button. No notches, no double border at the junction; hover/active stay per-segment.",
                    )),
            ))
            .child(self.section(
                "ButtonGroup: horizontal and vertical",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(theme.tokens.spacing(6.0))
                            .child(ButtonGroup::new(vec![
                                Button::with_id("conn-grp-a", "Left").variant(ButtonVariant::Outline),
                                Button::with_id("conn-grp-b", "Center").variant(ButtonVariant::Outline),
                                Button::with_id("conn-grp-c", "Right").variant(ButtonVariant::Outline),
                            ]))
                            .child(
                                ButtonGroup::new(vec![
                                    Button::with_id("conn-grp-t", "Top").variant(ButtonVariant::Soft),
                                    Button::with_id("conn-grp-m", "Middle").variant(ButtonVariant::Soft),
                                    Button::with_id("conn-grp-b2", "Bottom").variant(ButtonVariant::Soft),
                                ])
                                .vertical(true),
                            ),
                    )
                    .child(note(
                        theme,
                        "Vertical groups square top/bottom junction corners and overlap on the top margin — orientation is part of the geometry, not an afterthought.",
                    )),
            ))
            .child(self.section(
                "Radius tokens flow through the junction",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(theme.tokens.spacing(4.0))
                            .child(ButtonGroup::new(vec![
                                Button::with_id("conn-r-none-a", "None").radius_token(Radius::None),
                                Button::with_id("conn-r-none-b", "radius").radius_token(Radius::None),
                            ]))
                            .child(ButtonGroup::new(vec![
                                Button::with_id("conn-r-xl-a", "2XL").radius_token(Radius::TwoXl),
                                Button::with_id("conn-r-xl-b", "radius").radius_token(Radius::TwoXl),
                            ])),
                    )
                    .child(note(
                        theme,
                        "Outer radius comes from the size/radius token (and plainui.toml [radius] overrides); junction corners stay exactly zero regardless. ConnectedGeometry is public (plainui::connected) for custom grouped controls.",
                    )),
            ))
    }

    pub(crate) fn native_rendering_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let caps = RendererCapabilities::current();
        let weak_toggle = Self::weak(cx);

        let azure = StyleColor::Palette(Color::AZURE_500.family, Color::AZURE_500.shade);
        let violet = StyleColor::Palette(Color::VIOLET_500.family, Color::VIOLET_500.shade);
        let ember = StyleColor::Palette(Color::EMBER_500.family, Color::EMBER_500.shade);
        let meadow = StyleColor::Palette(Color::MEADOW_500.family, Color::MEADOW_500.shade);

        let capability_row = |label: &str, supported: bool| {
            div()
                .flex()
                .flex_row()
                .gap(theme.tokens.spacing(3.0))
                .child(
                    div()
                        .w(px(260.0))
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
                        "rendered (GPUI paint APIs / vendored fx path)"
                    } else {
                        "capability-gated — modelled & reported, not rendered (no fake)"
                    },
                ))
        };

        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.section(
                "Advanced gradients (procedural GPU + texture fallback)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(snippet(
                        theme,
                        ".effect(id, EffectConfig::new().rounded(10.0)
    .advanced_gradient(AdvancedGradientConfig::radial(
        (0.5, 0.5), 0.7, from, to)))",
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(theme.tokens.spacing(3.0))
                            .child(
                                plain_box(theme, "radial")
                                    .effect("fx-grad-radial", EffectConfig::new().rounded(10.0).advanced_gradient(
                                        AdvancedGradientConfig::radial((0.5, 0.5), 0.72, azure, violet),
                                    )),
                            )
                            .child(
                                plain_box(theme, "elliptical")
                                    .effect("fx-grad-elliptical", EffectConfig::new().rounded(10.0).advanced_gradient(
                                        AdvancedGradientConfig::new(GradientShape::Elliptical {
                                            center: (0.5, 0.5),
                                            radius_x: 0.48,
                                            radius_y: 0.3,
                                        })
                                        .stop(ember, 0.0)
                                        .stop(meadow, 1.0),
                                    )),
                            )
                            .child(
                                plain_box(theme, "conic")
                                    .effect("fx-grad-conic", EffectConfig::new().rounded(10.0).advanced_gradient(
                                        AdvancedGradientConfig::conic((0.5, 0.5), 0.0, ember, azure)
                                            .stop(violet, 0.55)
                                            .stop(ember, 1.0),
                                    )),
                            )
                            .child(
                                plain_box(theme, "multi-stop linear")
                                    .effect("fx-grad-multi", EffectConfig::new().rounded(10.0).advanced_gradient(
                                        AdvancedGradientConfig::linear(45.0, ember, violet)
                                            .stop(meadow, 0.5),
                                    )),
                            ),
                    )
                    .child(note(
                        theme,
                        "On fx-supported renderers (Windows DirectX, Blade) stops are evaluated procedurally in the fragment shader (OKLCH interpolation, shortest-path hue, no texture upload); elsewhere a bounded LRU rasterizer cache feeds GPUI's sprite atlas. Corner-radius clipping applies either way.",
                    )),
            ))
            .child(self.section(
                "Animated effect transition (live)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(theme.tokens.spacing(3.0))
                            .child(Button::new("Toggle transition").variant(ButtonVariant::Secondary).on_click({
                                let weak = weak_toggle.clone();
                                move |_event, _window, app| {
                                    let _ = weak.update(app, |this, cx| {
                                        this.transition_active = !this.transition_active;
                                        cx.notify();
                                    });
                                }
                            }))
                            .child(caption(
                                theme,
                                if self.transition_active {
                                    "active: true (watch radius/shadow/gradient morph)"
                                } else {
                                    "active: false"
                                },
                            )),
                    )
                    .child(TransitionView::new(
                        "fx-transition-box",
                        plain_box(theme, "Transition me").into_any_element(),
                        EffectConfig::elevation(ShadowLevel::Sm).radius(8.0),
                        EffectConfig::new()
                            .rounded(16.0)
                            .advanced_gradient(AdvancedGradientConfig::radial(
                                (0.5, 0.5), 0.75, azure, violet,
                            ))
                            .shadow(ShadowConfig::elevation(ShadowLevel::Lg)),
                        Transition::new().duration(550).easing(Easing::EaseInOut),
                    ).active(self.transition_active).theme(theme.clone()))
                    .child(note(
                        theme,
                        "TransitionView interpolates gradient stops, shadow geometry, radius and opacity with retargeting (flip mid-flight: no jump) and schedules frames only while running.",
                    )),
            ))
            .child(self.section(
                "Frosted glass (real backdrop blur)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        div()
                            .relative()
                            .w(px(360.0))
                            .h(px(150.0))
                            .rounded_token(&theme.tokens, Radius::Lg)
                            .overflow_hidden()
                            .child(
                                plain_box(theme, "moving backdrop")
                                    .absolute()
                                    .left(px(16.0))
                                    .top(px(42.0))
                                    .effect("fx-moving-bg", EffectConfig::new().advanced_gradient(
                                        AdvancedGradientConfig::linear(90.0, ember, violet).stop(azure, 0.5),
                                    ))
                                    .animate(
                                        "fx-moving-bg-anim",
                                        AnimationConfig::new()
                                            .duration(3000)
                                            .repeat_forever()
                                            .alternate()
                                            .translate_x(150.0),
                                        AnimationTrigger::Always,
                                    ),
                            )
                            .child(
                                div()
                                    .absolute()
                                    .right(px(16.0))
                                    .top(px(48.0))
                                    .w(px(180.0))
                                    .p(theme.tokens.spacing(3.0))
                                    .child("Frosted glass: the moving gradient behind this panel is blurred by the capture composite; this text stays sharp.")
                                    .effect("fx-glass-panel", GlassConfig::new().backdrop_blur(14.0).to_effect()),
                            ),
                    )
                    .child(note(
                        theme,
                        "Real in-window backdrop blur (vendored GPUI fx capture): the already-drawn backdrop region is sampled, gaussian-blurred on GPU, tinted, and composited under the sharp child. Watch the panel while the gradient slides behind it. Unsupported renderers (macOS Metal) fall back to the translucent composition only.",
                    )),
            ))
            .child(self.section(
                "Custom user shader (DirectX) + texture binding",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        div()
                            .w(px(220.0))
                            .h(px(80.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_token(&theme.tokens, Radius::Md)
                            .bg(theme.colors.get(SemanticColor::Primary))
                            .text_color(theme.colors.get(SemanticColor::PrimaryForeground))
                            .child("Shader panel")
                            .effect(
                                "fx-custom-shader-demo",
                                EffectConfig::new().custom_shader(
                                    ShaderConfig::new(
                                        "float4 custom_fragment(float4 position : SV_Position, float2 src : TEXCOORD0, uint quad_id : TEXCOORD1) : SV_Target { CustomQuad q = custom_quads[quad_id]; float2 uv = src / global_viewport_size; float4 base = t_sprite.Sample(s_sprite, uv); float amt = q.uniforms[0].x; float4 user = t_user.Sample(s_user, uv); return float4(lerp(base.rgb, 1.0 - base.rgb, amt) * base.a + user.rgb * 0.0, base.a); }",
                                    )
                                    .uniform(0, [0.6, 0.0, 0.0, 0.0]),
                                ),
                            ),
                    )
                    .child(note(
                        theme,
                        "Live HLSL fragment shader (premultiplied output; uniforms via q.uniforms[0]). Bind an image at t_user/s_user with EffectConfig::custom_shader_texture(ShaderTextureBinding::with_sampler(image, SamplerConfig::new().wrap())) — validate first with config.validate_shader_resources(window) for compile/budget diagnostics. DirectX only; unsupported platforms skip the effect honestly.",
                    )),
            ))
            .child(self.section(
                "Content blur & colour filters",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(theme.tokens.spacing(4.0))
                            .child(
                                div()
                                    .w(px(180.0))
                                    .h(px(64.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_token(&theme.tokens, Radius::Md)
                                    .bg(theme.colors.get(SemanticColor::Primary))
                                    .text_color(theme.colors.get(SemanticColor::PrimaryForeground))
                                    .child("Blurred content")
                                    .effect("fx-content-blur", EffectConfig::new().blur(2.5)),
                            )
                            .child(
                                div()
                                    .w(px(180.0))
                                    .h(px(64.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_token(&theme.tokens, Radius::Md)
                                    .bg(theme.colors.get(SemanticColor::Primary))
                                    .text_color(theme.colors.get(SemanticColor::PrimaryForeground))
                                    .child("Desaturated")
                                    .effect("fx-filter-gray", EffectConfig::new().color_filter(
                                        ColorFilterConfig::new().saturate(0.05),
                                    )),
                            )
                            .child(
                                div()
                                    .w(px(180.0))
                                    .h(px(64.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_token(&theme.tokens, Radius::Md)
                                    .bg(theme.colors.get(SemanticColor::Primary))
                                    .text_color(theme.colors.get(SemanticColor::PrimaryForeground))
                                    .child("Hue-rotated")
                                    .effect("fx-filter-hue", EffectConfig::new().color_filter(
                                        ColorFilterConfig::new().hue_rotate(130.0),
                                    )),
                            ),
                    )
                    .child(note(
                        theme,
                        "Content blur/filter capture the element subtree offscreen and composite it through the fx shader (colour matrix in straight-alpha space). Order is deterministic: brightness, contrast, saturate, grayscale, sepia, invert, hue-rotate, tint.",
                    )),
            ))
            .child(self.section(
                "Subtree transforms (scale / rotate / skew / nested)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(theme.tokens.spacing(6.0))
                            .p(theme.tokens.spacing(4.0))
                            .child(
                                demo_box(theme, "scale 1.12 + rotate 5°")
                                    .transform("fx-transform-a", TransformConfig::new()
                                        .translate_y(-2.0)
                                        .scale(1.12)
                                        .rotate(5.0)),
                            )
                            .child(
                                demo_box(theme, "nested transforms")
                                    .transform("fx-transform-outer", TransformConfig::new().rotate(-4.0))
                                    .transform("fx-transform-inner", TransformConfig::new().scale(1.08)),
                            )
                            .child(
                                demo_box(theme, "skewX 8°")
                                    .transform("fx-transform-skew", TransformConfig::new().skew(8.0, 0.0)),
                            ),
                    )
                    .child(note(
                        theme,
                        "The whole subtree (background, text, children) is captured and composited through the transform matrix about the element centre. Layout/hit areas remain untransformed (documented v1 limitation); nested captures compose.",
                    )),
            ))
            .child(self.section(
                "Blur quality & inner shadow/glow",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(theme.tokens.spacing(4.0))
                            .child(
                                plain_box(theme, "blur low")
                                    .effect("fx-blur-low", EffectConfig::new().blur(6.0).blur_quality(BlurQuality::Low)),
                            )
                            .child(
                                plain_box(theme, "blur medium")
                                    .effect("fx-blur-medium", EffectConfig::new().blur(6.0).blur_quality(BlurQuality::Medium)),
                            )
                            .child(
                                plain_box(theme, "blur high (separable)")
                                    .effect("fx-blur-high", EffectConfig::new().blur(6.0).blur_quality(BlurQuality::High)),
                            )
                            .child(
                                plain_box(theme, "inner shadow")
                                    .effect("fx-inner-shadow", EffectConfig::new().rounded(10.0).inner_shadow(
                                        InnerShadowConfig::new(violet).blur(10.0).offset(0.0, 4.0).intensity(0.85),
                                    )),
                            )
                            .child(
                                plain_box(theme, "inner glow")
                                    .effect("fx-inner-glow", EffectConfig::new().rounded(10.0).inner_glow(
                                        InnerShadowConfig::new(azure).blur(14.0).intensity(0.9),
                                    )),
                            ),
                    )
                    .child(note(
                        theme,
                        "Blur quality is a real algorithm choice: Low = 5-tap cross, Medium = 13-tap gaussian cross, High = separable two-pass gaussian (ping-pong textures; Auto picks by radius). Inner shadow/glow are SDF falloffs composited over the captured content in the fx shader. All render through the same ordered capture/composite path; unsupported renderers (Metal) skip them honestly.",
                    )),
            ))
            .child(self.section(
                "Component-config motion/effect",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(snippet(
                        theme,
                        "Badge::new(\"Configured\").config(BadgeConfig::new()\n    .enter_animation(fade_slide)\n    .effect(EffectConfig::new().rounded(8.0)...))\n// TOML: [components.badge] motion = \"fade\", effect = \"card\"",
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap(theme.tokens.spacing(4.0))
                            .child(
                                Badge::new("Configured badge")
                                    .id("showcase-config-badge")
                                    .config(
                                        BadgeConfig::new()
                                            .enter_animation(
                                                AnimationConfig::new().duration(600).keyframes(ENTER_FRAMES).fill_forwards(),
                                            )
                                            .effect(
                                                EffectConfig::new()
                                                    .rounded(8.0)
                                                    .shadow(ShadowConfig::elevation(ShadowLevel::Md)),
                                            ),
                                    ),
                            )
                            .child(
                                Card::new()
                                    .id("showcase-config-card")
                                    .title("Configured card")
                                    .child("CardConfig carries the same motion/effect fields; TOML resolves [components.card] motion/effect preset names the same way.")
                                    .config(
                                        CardConfig::new().effect(
                                            EffectConfig::new().rounded(12.0).inner_shadow(
                                                InnerShadowConfig::new(violet).blur(12.0).offset(0.0, 3.0),
                                            ),
                                        ),
                                    ),
                            ),
                    )
                    .child(note(
                        theme,
                        "Every component's reusable config (BadgeConfig, CardConfig, CheckboxConfig, … TextInputConfig) accepts motion (with trigger) and effect stacks, applied around the whole component through the shared wrap helper. Id-less components derive identity from label/text/initials or an explicit .id(..).",
                    )),
            ))
            .child(self.section(
                "Renderer capability matrix",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(2.0))
                    .child(capability_row("linear gradient quads", caps.linear_gradient_quad))
                    .child(capability_row("textured quads (advanced gradients)", caps.textured_quad))
                    .child(capability_row("path fills", caps.path_fill))
                    .child(capability_row("monochrome SVG sprites", caps.svg_monochrome))
                    .child(capability_row("scene readback / backdrop sampling", caps.backdrop_sampling))
                    .child(capability_row("custom shaders", caps.custom_shader))
                    .child(capability_row("subtree scale/rotate/skew", caps.subtree_transform))
                    .child(capability_row("content blur", caps.content_blur))
                    .child(capability_row("backdrop blur", caps.backdrop_blur))
                    .child(capability_row("subtree colour filters", caps.subtree_color_filter))
                    .child(note(
                        theme,
                        "RendererCapabilities::current() is the machine-readable matrix (see .dev/docs/RENDERING_CAPABILITIES.md). Subtree transforms, blur, filters and procedural gradients render for real via the vendored fx capture/composite path on DirectX/Blade; Metal reports them unavailable and PlainUI skips instead of faking.",
                    )),
            ))
    }

    pub(crate) fn scroll_area_page(&self) -> Div {
        let theme = &self.theme;
        let make_tall = || {
            let tall_rows: Vec<Div> = (0..24)
                .map(|i| {
                    div()
                        .typography_token(
                            &theme.tokens,
                            TextSize::Sm,
                            Weight::Normal,
                            LineHeight::Normal,
                        )
                        .text_theme(theme, SemanticColor::Foreground)
                        .child(format!(
                            "Scrollable row {i} — wheel, drag the thumb, or use track clicks."
                        ))
                })
                .collect();
            div()
                .flex()
                .flex_col()
                .gap(theme.tokens.spacing(1.0))
                .p(theme.tokens.spacing(3.0))
                .children(tall_rows)
        };
        let make_wide = || {
            div()
                .w(px(640.0))
                .h(px(120.0))
                .flex()
                .items_center()
                .justify_center()
                .child("Wide content (640px) — horizontal scrolling")
        };

        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.section(
                "Classic + Auto (default)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        ScrollArea::new("showcase-scroll-classic")
                            .max_width(px(360.0))
                            .max_height(px(180.0))
                            .child(make_tall()),
                    )
                    .child(note(
                        theme,
                        "Bar appears only when content overflows the 180px viewport; classic style reserves layout width. With max_height unset the area fills its bounded parent instead of growing to content.",
                    )),
            ))
            .child(self.section(
                "Overlay (no layout space consumed)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        ScrollArea::new("showcase-scroll-overlay")
                            .max_width(px(360.0))
                            .max_height(px(180.0))
                            .scrollbar_style(ScrollbarStyle::Overlay)
                            .child(make_tall()),
                    ),
            ))
            .child(self.section(
                "Always & AutoHide",
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .gap(theme.tokens.spacing(6.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(theme.tokens.spacing(2.0))
                            .child(caption(theme, "Always (short content still shows a full thumb)"))
                            .child(
                                ScrollArea::new("showcase-scroll-always")
                                    .max_width(px(280.0))
                                    .max_height(px(140.0))
                                    .scrollbar_visibility(ScrollbarVisibility::Always)
                                    .child(div().p(theme.tokens.spacing(3.0)).child("Short content")),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(theme.tokens.spacing(2.0))
                            .child(caption(theme, "AutoHide (scroll/hover, fades after ~0.8s idle)"))
                            .child(
                                ScrollArea::new("showcase-scroll-autohide")
                                    .max_width(px(280.0))
                                    .max_height(px(140.0))
                                    .scrollbar_visibility(ScrollbarVisibility::AutoHide)
                                    .child(make_tall()),
                            ),
                    ),
            ))
            .child(self.section(
                "Horizontal & both axes",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(4.0))
                    .child(
                        ScrollArea::new("showcase-scroll-horizontal")
                            .horizontal()
                            .max_width(px(360.0))
                            .max_height(px(140.0))
                            .child(make_wide()),
                    )
                    .child(
                        ScrollArea::new("showcase-scroll-both")
                            .both()
                            .max_width(px(360.0))
                            .max_height(px(160.0))
                            .child(
                                div()
                                    .w(px(640.0))
                                    .h(px(400.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child("Wide + tall content (both axes)"),
                            ),
                    ),
            ))
    }
}
