//! transition (split from `mod.rs`; see the parent module docs).

use std::time::Duration;

use super::easing::*;

/// Animatable style properties.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Property {
    /// Background colour.
    Background,
    /// Foreground colour.
    Foreground,
    /// Border colour.
    BorderColor,
    /// Opacity.
    Opacity,
    /// Scale (capability-gated, see module docs).
    Scale,
    /// Translate X (logical px).
    TranslateX,
    /// Translate Y (logical px).
    TranslateY,
    /// Rotation (degrees, capability-gated).
    Rotate,
    /// Border radius.
    BorderRadius,
    /// Border width.
    BorderWidth,
    /// Padding.
    Padding,
    /// Margin.
    Margin,
    /// Gap.
    Gap,
    /// Width.
    Width,
    /// Height.
    Height,
    /// Font size.
    FontSize,
    /// Shadow.
    Shadow,
}

impl Property {
    /// Parse a TOML/config property name.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Property> {
        Some(
            match name.trim().to_lowercase().replace('-', "_").as_str() {
                "background" | "bg" => Property::Background,
                "foreground" | "text_color" => Property::Foreground,
                "border_color" => Property::BorderColor,
                "opacity" => Property::Opacity,
                "scale" => Property::Scale,
                "translate_x" => Property::TranslateX,
                "translate_y" => Property::TranslateY,
                "rotate" => Property::Rotate,
                "border_radius" | "radius" => Property::BorderRadius,
                "border_width" => Property::BorderWidth,
                "padding" => Property::Padding,
                "margin" => Property::Margin,
                "gap" => Property::Gap,
                "width" => Property::Width,
                "height" => Property::Height,
                "font_size" => Property::FontSize,
                "shadow" => Property::Shadow,
                _ => return None,
            },
        )
    }
}

/// Per-property timing override inside a [`Transition`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PropertyTransition {
    /// Property this override applies to.
    pub property: Property,
    /// Duration override (ms).
    pub duration_ms: Option<u64>,
    /// Delay override (ms).
    pub delay_ms: Option<u64>,
    /// Easing override.
    pub easing: Option<Easing>,
}

impl PropertyTransition {
    /// New override for `property`.
    #[must_use]
    pub const fn new(property: Property) -> PropertyTransition {
        PropertyTransition {
            property,
            duration_ms: None,
            delay_ms: None,
            easing: None,
        }
    }

    /// Duration for this property (ms).
    #[must_use]
    pub const fn duration(mut self, ms: u64) -> PropertyTransition {
        self.duration_ms = Some(ms);
        self
    }

    /// Delay for this property (ms).
    #[must_use]
    pub const fn delay(mut self, ms: u64) -> PropertyTransition {
        self.delay_ms = Some(ms);
        self
    }

    /// Easing for this property.
    #[must_use]
    pub const fn easing(mut self, easing: Easing) -> PropertyTransition {
        self.easing = Some(easing);
        self
    }
}

/// A reusable transition definition (const-friendly).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transition {
    /// Base duration (ms).
    pub duration_ms: u64,
    /// Base delay (ms).
    pub delay_ms: u64,
    /// Base easing.
    pub easing: Easing,
    /// Optional spring physics (wins over duration/easing when set).
    pub spring: Option<SpringConfig>,
    /// Property filter (`None` = all animatable properties).
    pub properties: Option<&'static [Property]>,
    /// Per-property overrides (max 4, see builder).
    pub overrides: [Option<PropertyTransition>; 4],
}

impl Default for Transition {
    fn default() -> Self {
        Self::new()
    }
}

impl Transition {
    /// Empty transition (200ms ease-out defaults are *not* implied;
    /// duration starts at 200ms to match `MotionConfig` default).
    #[must_use]
    pub const fn new() -> Transition {
        Transition {
            duration_ms: 200,
            delay_ms: 0,
            easing: Easing::EaseOut,
            spring: None,
            properties: None,
            overrides: [None, None, None, None],
        }
    }

    /// Duration in milliseconds.
    #[must_use]
    pub const fn duration(mut self, ms: u64) -> Transition {
        self.duration_ms = ms;
        self
    }

    /// Delay in milliseconds.
    #[must_use]
    pub const fn delay(mut self, ms: u64) -> Transition {
        self.delay_ms = ms;
        self
    }

    /// Easing curve.
    #[must_use]
    pub const fn easing(mut self, easing: Easing) -> Transition {
        self.easing = easing;
        self
    }

    /// Ease-out shorthand.
    #[must_use]
    pub const fn ease_out(self) -> Transition {
        self.easing(Easing::EaseOut)
    }

    /// Ease-in-out shorthand.
    #[must_use]
    pub const fn ease_in_out(self) -> Transition {
        self.easing(Easing::EaseInOut)
    }

    /// Spring physics instead of duration/easing.
    #[must_use]
    pub const fn spring(mut self, spring: SpringConfig) -> Transition {
        self.spring = Some(spring);
        self
    }

    /// Restrict animation to these properties.
    #[must_use]
    pub const fn properties(mut self, properties: &'static [Property]) -> Transition {
        self.properties = Some(properties);
        self
    }

    /// Add a per-property override (max 4; extras are ignored —
    /// use the base timing for the rest).
    #[must_use]
    pub const fn property(mut self, entry: PropertyTransition) -> Transition {
        let mut i = 0;
        while i < 4 {
            if self.overrides[i].is_none() {
                self.overrides[i] = Some(entry);
                break;
            }
            i += 1;
        }
        self
    }

    /// Whether `property` is animated by this transition.
    #[must_use]
    pub fn allows(self, property: Property) -> bool {
        match self.properties {
            Some(list) => list.contains(&property),
            None => true,
        }
    }

    /// Resolved (duration, delay, easing) for a property.
    #[must_use]
    pub fn timing_for(self, property: Property) -> (Duration, Duration, Easing) {
        let mut duration = self.duration_ms;
        let mut delay = self.delay_ms;
        let mut easing = self.easing;
        for entry in self.overrides.iter().flatten() {
            if entry.property == property {
                if let Some(d) = entry.duration_ms {
                    duration = d;
                }
                if let Some(d) = entry.delay_ms {
                    delay = d;
                }
                if let Some(e) = entry.easing {
                    easing = e;
                }
            }
        }
        (
            Duration::from_millis(duration),
            Duration::from_millis(delay),
            easing,
        )
    }
}

/// Physical spring parameters (mass/stiffness/damping). Analytic
/// solution per damping regime — no easing-curve fakery.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpringConfig {
    /// Mass (kg-equivalent, > 0).
    pub mass: f32,
    /// Stiffness (N/m-equivalent, > 0).
    pub stiffness: f32,
    /// Damping coefficient (>= 0).
    pub damping: f32,
    /// Rest displacement threshold (position space).
    pub rest_displacement: f32,
    /// Rest speed threshold (position/second).
    pub rest_speed: f32,
}

impl Default for SpringConfig {
    fn default() -> Self {
        Self::new()
    }
}

impl SpringConfig {
    /// Custom spring.
    #[must_use]
    pub const fn new() -> SpringConfig {
        SpringConfig::SMOOTH
    }

    /// Gentle preset.
    pub const GENTLE: SpringConfig = SpringConfig {
        mass: 1.0,
        stiffness: 120.0,
        damping: 14.0,
        rest_displacement: 0.001,
        rest_speed: 0.001,
    };
    /// Smooth preset.
    pub const SMOOTH: SpringConfig = SpringConfig {
        mass: 1.0,
        stiffness: 180.0,
        damping: 20.0,
        rest_displacement: 0.001,
        rest_speed: 0.001,
    };
    /// Responsive preset.
    pub const RESPONSIVE: SpringConfig = SpringConfig {
        mass: 1.0,
        stiffness: 300.0,
        damping: 26.0,
        rest_displacement: 0.001,
        rest_speed: 0.001,
    };
    /// Bouncy preset (underdamped, overshoots).
    pub const BOUNCY: SpringConfig = SpringConfig {
        mass: 1.0,
        stiffness: 300.0,
        damping: 12.0,
        rest_displacement: 0.001,
        rest_speed: 0.001,
    };
    /// Stiff preset.
    pub const STIFF: SpringConfig = SpringConfig {
        mass: 1.0,
        stiffness: 500.0,
        damping: 32.0,
        rest_displacement: 0.001,
        rest_speed: 0.001,
    };
    /// Slow preset.
    pub const SLOW: SpringConfig = SpringConfig {
        mass: 1.2,
        stiffness: 90.0,
        damping: 16.0,
        rest_displacement: 0.001,
        rest_speed: 0.001,
    };

    /// Mass.
    #[must_use]
    pub const fn mass(mut self, value: f32) -> SpringConfig {
        self.mass = value;
        self
    }

    /// Stiffness.
    #[must_use]
    pub const fn stiffness(mut self, value: f32) -> SpringConfig {
        self.stiffness = value;
        self
    }

    /// Damping.
    #[must_use]
    pub const fn damping(mut self, value: f32) -> SpringConfig {
        self.damping = value;
        self
    }

    /// Rest displacement threshold.
    #[must_use]
    pub const fn rest_displacement(mut self, value: f32) -> SpringConfig {
        self.rest_displacement = value;
        self
    }

    /// Rest speed threshold.
    #[must_use]
    pub const fn rest_speed(mut self, value: f32) -> SpringConfig {
        self.rest_speed = value;
        self
    }

    /// Evaluate the analytic spring at elapsed `t` seconds.
    /// Returns `(position, velocity)` for a unit step from `from`
    /// (position) with `velocity` towards `to`.
    #[must_use]
    pub fn eval(self, from: f32, velocity: f32, to: f32, t: f32) -> (f32, f32) {
        let mass = sanitize(self.mass).max(0.0001);
        let stiffness = sanitize(self.stiffness).max(0.0001);
        let damping = sanitize(self.damping).max(0.0);
        let t = sanitize(t).max(0.0);
        let y0 = from - to;
        let w0 = (stiffness / mass).sqrt();
        let zeta = damping / (2.0 * (stiffness * mass).sqrt());
        let (y, dy) = if (zeta - 1.0).abs() < 1e-6 {
            // Critically damped.
            let decay = (-w0 * t).exp();
            let y = (y0 + (velocity + w0 * y0) * t) * decay;
            let dy = (velocity * decay) - w0 * (y0 + (velocity + w0 * y0) * t) * decay;
            (y, dy)
        } else if zeta < 1.0 {
            let wd = w0 * (1.0 - zeta * zeta).sqrt();
            let decay = (-zeta * w0 * t).exp();
            let amp_a = y0;
            let amp_b = (velocity + zeta * w0 * y0) / wd;
            let y = decay * (amp_a * (wd * t).cos() + amp_b * (wd * t).sin());
            let dy = decay
                * ((amp_b * wd - zeta * w0 * amp_a) * (wd * t).cos()
                    - (amp_a * wd + zeta * w0 * amp_b) * (wd * t).sin());
            (y, dy)
        } else {
            let sq = (zeta * zeta - 1.0).sqrt();
            let r1 = -w0 * (zeta + sq);
            let r2 = -w0 * (zeta - sq);
            let coef_r1 = (velocity - r2 * y0) / (r1 - r2);
            let coef_r2 = y0 - coef_r1;
            let y = coef_r1 * (r1 * t).exp() + coef_r2 * (r2 * t).exp();
            let dy = coef_r1 * r1 * (r1 * t).exp() + coef_r2 * r2 * (r2 * t).exp();
            (y, dy)
        };
        (sanitize(to + y), sanitize(dy))
    }

    /// Whether a spring segment is at rest (within thresholds).
    #[must_use]
    pub fn is_at_rest(self, position: f32, velocity: f32, target: f32) -> bool {
        (position - target).abs() <= self.rest_displacement.max(0.0)
            && velocity.abs() <= self.rest_speed.max(0.0)
    }
}
