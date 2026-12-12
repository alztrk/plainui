//! Showcase gpu pages (grouped by category; see `pages/mod.rs`).

use super::helpers::{ENTER_FRAMES, caption, demo_box, note, plain_box, snippet};
use crate::app::Showcase;
use plainui::gpui::{Context, Div, IntoElement, ParentElement, Styled, div, px};
use plainui::prelude::*;
use plainui::semantic::SemanticColor;
use plainui::styling::TokenStyleExt;
use plainui::tokens::{LineHeight, Radius, ShadowLevel, TextSize, Weight};

impl Showcase {
    #[allow(clippy::too_many_lines)] // declarative page composition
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
            .gap(theme.tokens.spacing(6.0))
            .child(self.section_framed(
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
                        "On fx-supported renderers (Windows DirectX — the only vendored fx renderer in this tree) stops are evaluated procedurally in the fragment shader (OKLCH interpolation, shortest-path hue, no texture upload); elsewhere a bounded LRU rasterizer cache feeds GPUI's sprite atlas. Corner-radius clipping applies either way.",
                    )),
            ))
            .child(self.section_framed(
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
                            .rounded(f32::from(theme.tokens.radius(Radius::TwoXl)))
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
                        "Real in-window backdrop blur (vendored GPUI fx capture): the already-drawn backdrop region is sampled, gaussian-blurred on GPU, tinted, and composited under the sharp child. Watch the panel while the gradient slides behind it. Unsupported renderers (Blade, macOS Metal) fall back to the translucent composition only.",
                    )),
            ))
            .child(self.section_framed(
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
            .child(self.section_framed(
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
                                    .min_h(px(64.0))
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
                                    .min_h(px(64.0))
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
                                    .min_h(px(64.0))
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
            .child(self.section_framed(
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
            .child(self.section_framed(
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
                        "Blur quality is a real algorithm choice: Low = 5-tap cross, Medium = 13-tap gaussian cross, High = separable two-pass gaussian (ping-pong textures; Auto picks by radius). Inner shadow/glow are SDF falloffs composited over the captured content in the fx shader. All render through the same ordered capture/composite path; unsupported renderers (Blade, Metal) skip them honestly.",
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
                                                    .rounded(f32::from(theme.tokens.radius(Radius::Lg)))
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
                                            EffectConfig::new().rounded(f32::from(theme.tokens.radius(Radius::Xl))).inner_shadow(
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
                        "RendererCapabilities::current() is the machine-readable matrix (see RENDERING_CAPABILITIES.md). Subtree transforms, blur, filters and procedural gradients render for real via the vendored fx capture/composite path on Windows DirectX (the only vendored fx renderer in this tree); Blade and Metal report them unavailable and PlainUI skips instead of faking.",
                    )),
            ))
    }

    #[allow(clippy::too_many_lines)] // declarative page composition
    pub(crate) fn gpu_playground_page(&self) -> Div {
        let theme = &self.theme;
        let caps = plainui::rendering::RendererCapabilities::current();
        let swatch = |id: &'static str, color: plainui::gpui::Hsla, mode: BlendMode| {
            EffectView::new(
                id,
                div()
                    .w(px(72.0))
                    .h(px(48.0))
                    .rounded_token(&theme.tokens, Radius::Lg)
                    .bg(color)
                    .into_any_element(),
                EffectConfig::new().blend_mode(mode).isolate(true),
            )
            .into_any_element()
        };
        let grade = AdvancedGradientConfig::linear(
            90.0,
            StyleColor::Semantic(SemanticColor::Primary),
            StyleColor::Semantic(SemanticColor::Accent),
        );
        let mask_from = theme.colors.get(SemanticColor::Foreground);
        let mask_linear = MaskConfig {
            source: MaskSource::Linear {
                angle_deg: 90.0,
                from: StyleColor::Custom(mask_from),
                to: StyleColor::Custom(plainui::gpui::Hsla {
                    a: 0.0,
                    ..mask_from
                }),
            },
            mode: MaskMode::Alpha,
            uv_scale: [1.0, 1.0],
            uv_offset: [0.0, 0.0],
        };
        let mesh = GradientMeshConfig::new(3, 3)
            .point(0, 0, StyleColor::Semantic(SemanticColor::Primary))
            .point(2, 0, StyleColor::Semantic(SemanticColor::Success))
            .point(1, 1, StyleColor::Semantic(SemanticColor::Warning))
            .point(0, 2, StyleColor::Semantic(SemanticColor::Destructive))
            .point(2, 2, StyleColor::Semantic(SemanticColor::Info));
        let material = ShaderMaterial::new(ShaderConfig::new(
            "float4 custom_fragment(float4 position : SV_Position, float2 src : TEXCOORD0, uint quad_id : TEXCOORD1) : SV_Target { CustomQuad q = custom_quads[quad_id]; float2 uv = src / global_viewport_size; float4 col = t_sprite.Sample(s_sprite, uv); float3 tint = q.uniforms[0].rgb; float amt = q.uniforms[1].x; return float4(lerp(col.rgb, tint, amt * col.a), col.a); }",
        ))
        .param("tint", ShaderUniform::Color(theme.colors.get(SemanticColor::Primary)))
        .param("amount", ShaderUniform::Scalar(0.85));
        let material_effect = match ShaderMaterialInstance::new(material).resolve() {
            Ok(config) => config,
            Err(_) => EffectConfig::new(),
        };
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(self.section(
                "GPU overview (platform capabilities)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(2.0))
                    .child(note(theme, &format!("fx capture/composite: {} | backdrop sampling: {} | content blur: {} | backdrop blur: {} | colour filters: {}", caps.backdrop_sampling, caps.backdrop_sampling, caps.content_blur, caps.backdrop_blur, caps.subtree_color_filter)))
                    .child(note(theme, &format!("custom shaders: {} | blend modes: {} | subtree transforms: {} | gradient cache entries: {}", caps.custom_shader, caps.blend_modes, caps.subtree_transform, plainui::rendering::gradient_cache_len())))
                    .child(note(theme, "Per-window adapter/feature-level/device-generation and estimated resource bytes: RendererCapabilities::current_for(window) + resource_diagnostics(window) in code (estimates, not driver measurements).")),
            ))
            .child(self.section(
                "Blend modes + isolation (over a gradient)",
                div()
                    .relative()
                    .w(px(420.0))
                    .h(px(120.0))
                    .child(
                        PlainBox::new()
                            .style(Style::new().w(420.0).h(120.0).rounded(f32::from(theme.tokens.radius(Radius::Lg))))
                            .effect("gpu-blend-bg", EffectConfig::new().advanced_gradient(grade)),
                    )
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .flex()
                            .flex_row()
                            .gap(theme.tokens.spacing(2.0))
                            .items_center()
                            .px(px(12.0))
                            .children([
                                swatch("gpu-blend-multiply", plainui::gpui::Hsla { a: 0.9, ..theme.colors.get(SemanticColor::Destructive) }, BlendMode::Multiply),
                                swatch("gpu-blend-screen", plainui::gpui::Hsla { a: 0.9, ..theme.colors.get(SemanticColor::Success) }, BlendMode::Screen),
                                swatch("gpu-blend-overlay", plainui::gpui::Hsla { a: 0.9, ..theme.colors.get(SemanticColor::Info) }, BlendMode::Overlay),
                                swatch("gpu-blend-difference", plainui::gpui::Hsla { a: 0.9, ..theme.colors.get(SemanticColor::Accent) }, BlendMode::Difference),
                                swatch("gpu-blend-plus", plainui::gpui::Hsla { a: 0.85, ..theme.colors.get(SemanticColor::Warning) }, BlendMode::Plus),
                            ]),
                    ),
            ))
            .child(self.section(
                "Isolation group (group opacity)",
                EffectView::new(
                    "gpu-isolate",
                    div()
                        .flex()
                        .flex_row()
                        .gap(theme.tokens.spacing(2.0))
                        .child(div().w(px(40.0)).h(px(40.0)).rounded_token(&theme.tokens, Radius::Lg).bg(theme.colors.get(SemanticColor::Destructive)))
                        .child(div().w(px(40.0)).h(px(40.0)).rounded_token(&theme.tokens, Radius::Lg).ml(px(-16.0)).bg(theme.colors.get(SemanticColor::Primary)))
                        .into_any_element(),
                    EffectConfig::new().isolate(true).opacity(0.55),
                ),
            ))
            .child(self.section(
                "Gradient mask (alpha fades out)",
                EffectView::new(
                    "gpu-mask",
                    div()
                        .w(px(320.0))
                        .h(px(56.0))
                        .rounded_token(&theme.tokens, Radius::Lg)
                        .bg(theme.colors.get(SemanticColor::Primary))
                        .into_any_element(),
                    EffectConfig::new().mask(mask_linear),
                ),
            ))
            .child(self.section(
                "Gradient mesh foundation (3x3 bilinear)",
                EffectView::new(
                    "gpu-mesh",
                    div().w(px(320.0)).h(px(56.0)).into_any_element(),
                    EffectConfig::new().mesh_gradient(mesh),
                ),
            ))
            .child(self.section(
                "Shader material (typed params, multi-slot uniforms)",
                EffectView::new(
                    "gpu-material",
                    div()
                        .w(px(320.0))
                        .h(px(56.0))
                        .rounded_token(&theme.tokens, Radius::Lg)
                        .bg(theme.colors.get(SemanticColor::Primary))
                        .into_any_element(),
                    material_effect,
                ),
            ))
            .child(self.section(
                "Per-edge borders + interpolation routing",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(note(theme, "border_widths(top, right, bottom, left) overrides the uniform width per edge on both effect paths."))
                    .child(EffectView::new(
                        "gpu-edge-borders",
                        div()
                            .w(px(220.0))
                            .h(px(56.0))
                            .rounded_token(&theme.tokens, Radius::Lg)
                            .bg(theme.colors.get(SemanticColor::Surface))
                            .into_any_element(),
                        EffectConfig::new()
                            .border(StyleColor::Semantic(SemanticColor::Primary), 1.0)
                            .border_widths(1.0, 6.0, 1.0, 6.0),
                    ))
                    .child(note(theme, "Non-default gradient interpolation (here linear RGB) routes to the texture rasterizer that honours the setting; the GPU shader path stays OKLCH (gpu_exact())."))
                    .child(EffectView::new(
                        "gpu-interp-routing",
                        div().w(px(220.0)).h(px(40.0)).rounded_token(&theme.tokens, Radius::Lg).into_any_element(),
                        EffectConfig::new().advanced_gradient(
                            AdvancedGradientConfig::linear(
                                90.0,
                                StyleColor::Semantic(SemanticColor::Primary),
                                StyleColor::Semantic(SemanticColor::Accent),
                            )
                            .interpolation(plainui::effects::GradientInterpolation::LinearRgb),
                        ),
                    )),
            ))
    }
}
