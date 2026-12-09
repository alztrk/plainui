# Motion Engine

PlainUI's shared motion system lives in `crates/plainui/src/motion/` (split into preference/easing/transition/animation/playback/driver/animated_view/presence modules)
(public module `plainui::motion`, re-exported through the prelude).
It is *one* engine for every component and raw GPUI element — not a
per-component animation implementation. Definitions are immutable
data (`Copy`, const-constructible); runtime state (elapsed time,
playback, per-instance progress) lives in GPUI element state keyed
by the animated element's id, so the same config on two components
never shares playback state.

Capability truth first: several things people expect from a motion
system are **not renderable** through GPUI 0.2.2's public API.
PlainUI computes them (and reports them through handles) but does
not fake-render them. The full matrix is in
`.dev/docs/research/RENDERING_CAPABILITIES.md`.

| Property | Rendered? | Mechanism |
| --- | --- | --- |
| Opacity | Yes | layout style `opacity` (previous frame's sample — see Timing) |
| Translation (X/Y) | Yes | paint-time element offset (`Window::with_element_offset`) |
| Colour / length / radius / etc. | Yes, via styles | `TransitionDriver` + `interpolate_style` below |
| Scale | Yes (fx capture, Windows/Linux) | subtree captured offscreen, composited with the scale matrix; computed-only fallback elsewhere |
| Rotation | Yes (fx capture, Windows/Linux) | same capture composite; centre-origin by default |
| Layout size/position (FLIP) | **Partial** | GPUI 0.2.2 has no FLIP/layout-animation API; PlainUI measures before/after bounds (`flip_layout()`) and animates paint transform, size changes apply next frame | `layout_animation` = paint translation; FLIP via `AnimatedView` layout-flip fields |

## Timing model

- Time source: `std::time::Instant` (monotonic). Progress is computed
  from **elapsed wall time accumulated per frame**, never frame
  counts — a 60 Hz and a 144 Hz display produce identical durations,
  and a slow frame does not stretch the animation.
- Per-frame delta is clamped to 250 ms so a hidden/backgrounded
  window does not teleport animations on return.
- Frames are requested (`Window::request_animation_frame`) **only
  while an animation is actually running** (or during its delay).
  Idle components cost nothing: no timers, no idle frames. (GPUI
  0.2.2's `Window::refresh()` is a no-op *while drawing* — in-draw
  scheduling must use `request_animation_frame`, the mechanism
  GPUI's own `AnimationElement` uses; relying on `refresh()` from
  prepaint silently freezes state flips on idle windows.)
- Opacity is applied at layout time, which runs before the current
  frame's sample exists, so it uses the **previous frame's** sample
  (converges next frame). Translation is applied at paint/prepaint
  with the **current** sample, so motion is exact-frame while a
  fast fade may lag one frame behind the slide. This is a GPUI
  pipeline property, documented rather than hidden.
- Hover/focus/active ("scrub") triggers move progress 0→1 while the
  state holds and reverse from the current value on leave (the
  `reverse()` handle toggle composes by inverting the direction).
  No jumps on state change.
- Springs are **analytic**: `SpringConfig::eval` solves the damped
  harmonic oscillator per damping regime (under/critical/over) for
  (position, velocity). `AnimatedView` springs follow the analytic
  trajectory from rest by elapsed time (pause/resume/reverse stay on
  the same trajectory). Presets: `GENTLE`, `SMOOTH`, `RESPONSIVE`,
  `BOUNCY`, `STIFF`, `SLOW`, plus fully custom mass/stiffness/damping.

## Quick API

```rust
use plainui::prelude::*;

// Enter animation on mount (keyframes: fade + slide up)
const ENTER: &[Keyframe] = &[
    Keyframe::new(0.0).opacity(0.0).translate_y(12.0),
    Keyframe::new(1.0).opacity(1.0).translate_y(0.0),
];
card.enter_animation("card-in", AnimationConfig::new()
    .duration(450).keyframes(ENTER).fill_forwards());

// Hover scrub on any element/component (id = element-state identity)
button.hover_animation("save-hover", AnimationConfig::new()
    .duration(180).translate_y(-2.0).opacity(0.92));

// Focus scrub (needs the component's real focus handle)
button.focus_animation("save-focus", cfg, focus_handle);

// Target-mode animation (from identity to the targets)
element.animation("pop-in", AnimationConfig::new()
    .duration(300).easing(Easing::BackOut).opacity(0.6).fill_forwards());

// Repeat / direction / fill / speed are config data:
AnimationConfig::new()
    .duration(1200).repeat_forever().alternate()   // ping-pong loop
    .fill(AnimationFillMode::Both).speed(1.5);
```

`MotionExt` is blanket-implemented for every `IntoElement` (all
PlainUI components and raw GPUI elements). The `id` argument follows
GPUI's own `with_animation` rule: unique among siblings.

### Triggers

| Trigger | Behaviour |
| --- | --- |
| `Mount` | plays once when the element first appears |
| `Hover` | scrubs 0→1 while hovered (bounds + wrapper `on_hover`) |
| `Focus` | scrubs while the given `FocusHandle` is focused |
| `Active` | scrubs while pressed (wrapper mouse down/up/out) |
| `Always` | starts immediately; repeats per config |
| `Programmatic` | only via `AnimationHandle` (below) |

### Programmatic control

```rust
let handle = AnimationHandle::new();
element.animate("prog", cfg, AnimationTrigger::Programmatic)
    .handle(handle.clone());

handle.play();        // (re)start from 0
handle.pause();       // freeze at current progress
handle.resume();      // continue (does not restart)
handle.reverse();     // toggle direction from current progress
handle.seek(Duration::from_millis(200));
handle.restart();
handle.set_speed(2.0);
handle.stop();        // == cancel(): un-animated state
handle.progress();    // last eased progress reported by the element
handle.state();       // Idle / Playing / Paused / Finished / Cancelled
handle.is_finished();
```

Handles are cheap shared control channels; the *config* stays
immutable data. `progress()` also reflects computed-but-not-rendered
properties (scale/rotation) — that is the honest reporting channel
for capability-gated targets.

### Stagger

```rust
const STAGGER: StaggerConfig = StaggerConfig::new()
    .delay(90).order(StaggerOrder::Forward).animation(enter_cfg);

child.enter_animation(id, staggered_animation(STAGGER, index, count));
```

Orders: `Forward`, `Reverse`, `CenterOut` (centre first, then
outward; equidistant pairs start together).

### Presence (enter/exit)

GPUI rebuilds the element tree every frame, so an exiting element
only stays alive if something keeps it mounted. `PresenceView` is
that host:

```rust
PresenceView::new("panel", visible, panel)
    .enter(enter_cfg)
    .exit(AnimationConfig::new().duration(150).opacity(0.0).fill_forwards())
```

While `visible` is false the child stays mounted for the exit
animation and leaves layout the frame after it finishes. With
motion disabled/reduced the flip is instant.

## Style-property transitions

`Transition` + `interpolate_style` + `TransitionDriver` cover the
property-level system (background/foreground/border colour, border
width/radius, padding, margin, gap, width/height, opacity, font
size, shadow):

```rust
let mut driver = TransitionDriver::new(
    Style::new().bg_semantic(SemanticColor::Surface),
    Style::new().bg_semantic(SemanticColor::Primary),
    Transition::new().duration(200).easing(Easing::EaseOut),
);

// in render (entity-backed component state):
let style = driver.value_at(Instant::now());
driver.retarget(new_target_style); // mid-flight: no jump
```

Rules (deterministic): properties named in `Transition::properties`
animate (with optional per-property `PropertyTransition` timing
overrides); unlisted properties jump to the target instantly — the
CSS rule. Colours interpolate in OKLCH (shortest-path hue, powerless
-alpha handling) when both endpoints are concrete/palette colours;
different semantic roles switch at the midpoint. Lengths interpolate
only within the same unit kind (px↔px, %↔%). Shadow level switches
at the midpoint. Non-animatable fields (font family/weight, cursor,
…) take the target immediately. If the transition carries a
`SpringConfig`, all properties follow the spring progress and
duration/easing overrides are ignored.

Honest boundary: GPUI's built-in hover/active/focus style
refinements still switch discretely inside an element (that is
GPUI's pipeline). `TransitionDriver` is for components/owners that
compute a style per frame from their own state; `MotionExt` hover
scrubbing is the built-in animated state transition for
opacity/translation. Neither pretends the other exists.

For *effects*, `TransitionView`/`interpolate_effect`
(`EFFECTS.md`) is the integrated path: gradient (incl. advanced
shape/stop interpolation), shadow geometry, opacity, radius,
border, and translation animate as real renders, with mid-flight
retargeting and the same reduced-motion rules (callers gate
`active` by preference; the view itself is preference-agnostic
data). Blur/backdrop-blur/filter values interpolate as data and
stay capability-gated at render.

## Reduced motion & disabled

Effective preference resolution:
per-view `.preference(..)` override → `[motion]` config → system.

- `Full`: animations run as configured.
- `Reduced`: hover/focus/active state changes are **instant** (no
  scrub); mount/programmatic animations jump to their end state.
  Functional meaning is preserved (state still changes).
- `Disabled` (or `[motion] enabled = false`): identity sample
  always — instant state changes, no frames requested.
- `System`: GPUI 0.2.2 exposes **no** OS reduced-motion query
  (`App::reduce_motion` is main-only). On Windows PlainUI queries
  the native setting directly (`SPI_GETCLIENTAREAANIMATION` —
  animations disabled there means reduced motion); the
  `PLAINUI_REDUCED_MOTION` environment variable overrides on
  every platform, and non-Windows targets without the env var
  resolve to `Full`. Config (`[motion] preference`) still wins
  over both when explicitly set. This is documented behaviour,
  not a silent gap. Keyboard-vs-pointer modality for
  focus-visible indicators is tracked separately (see `FOCUS.md`).

Disabled/loading components: where a component applies motion
itself (Button, see Integration), motion is suppressed while
disabled, and loading indicators keep their own functional
animation regardless of decorative-motion settings (a spinner that
stops spinning stops meaning "loading").

## Component integration & precedence

- `MotionExt` works on **every** component and raw element:
  `.animate(id, cfg, trigger)`, `.enter_animation(id, cfg)`,
  `.hover_animation(id, cfg)`, `.active_animation(id, cfg)`,
  `.focus_animation(id, cfg, handle)`, `.animation(id, cfg)`
  (mount), `.layout_animation(id, cfg)` (paint translation only —
  see the capability table).
- Every component also integrates through its reusable config:
  `ButtonConfig::motion(cfg, trigger)` / `.enter_animation(cfg)` /
  `.hover_animation(cfg)` / `.animation_preset(name)` and the same
  builders on the other fourteen component configs
  (`BadgeConfig` … `TextInputConfig`), applied around the whole
  component through the shared wrap helper (Button suppresses
  while disabled and uses its own focus handle for the focus
  trigger). `[components.<name>] motion = "<preset>"` in TOML sets
  the same default at construction for every component; id-less
  components derive wrapper identity from label/text/initials or
  an explicit `.id(..)`.
- Precedence (lowest → highest): built-in defaults → TOML
  (`[motion]`, `[animations.*]`, …) → programmatic
  `PlainUIConfig` presets (merged over discovery) → per-component
  config (`ButtonConfig`) → explicit builders
  (`MotionExt`, `.preference(..)`).

## TOML schema (summary)

Full reference: [`CONFIGURATION.md`](../app-platform/CONFIGURATION.md#motion--effects-schema).
Defaults are never required — every key is optional.

```toml
[motion]
enabled = true
preference = "system"        # system | full | reduced | disabled
default_duration = 200       # ms
default_easing = "ease-out"

[easings.standard]
cubic_bezier = [0.2, 0.0, 0.0, 1.0]
# or: steps = 4
# or: curve = "ease-out"

[springs.bouncy]
mass = 1.0
stiffness = 300
damping = 12

[transitions.press]
duration = 120
easing = "standard"
properties = "background, opacity"

[animations.fade-up]
duration = 450
easing = "ease-out"
fill = "forwards"

[[animations.fade-up.keyframes]]
offset = 0.0
opacity = 0.0
translate_y = 12

[[animations.fade-up.keyframes]]
offset = 1.0
opacity = 1.0
translate_y = 0

[animations.pulse]
duration = 1200
repeat = "forever"
direction = "alternate"
opacity = 0.6

[stagger.cards]
delay = 90
order = "forward"
animation = "fade-up"
```

Unknown fields, dangling name references, out-of-range values, and
mutually exclusive keys (`repeat` + `repeat_count`, multiple easing
forms) are validation errors at load — a found-but-invalid file
never falls through silently, and reloads swap atomically.

## Known limitations (owner-verification notes)

- Scale/rotation render via the vendored GPUI fx capture
  composite on Windows/Linux (DirectX/Blade); on Metal they
  compute but do not paint (`AnimationHandle::progress()` still
  reports them). Transformed elements capture at window
  resolution — very large scales may soften slightly.
- `layout_animation` is paint-translate only; full FLIP (measure
  before/after, invert, play) is available via
  `AnimatedView::flip_layout()`/`layout_flip`, but element sizes
  themselves still change instantly next frame (GPUI has no
  layout tween to inherit). Hit-testing follows paint transforms;
  text caret/selection coordinates under transforms are only
  partially covered (owner-verification notes in
  `.dev/docs/research/RENDERING_CAPABILITIES.md`).
- Opacity-at-layout is one frame behind paint translation (above).
- Id-less direct `AnimatedView` use (stateless fallback) renders
  trigger state but cannot persist elapsed time — always prefer a
  stable id through `MotionExt`/`AnimatedView::new`.
- Runtime behaviour (hover scrub feel, spring settle, presence
  exit timing) is **owner-verified** in the showcase; compilation
  is not runtime verification.
