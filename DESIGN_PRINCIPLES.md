# PlainUI Design Principles

These principles are the review checklist for every future API in this
repository. When a shortcut conflicts with a principle, the principle wins
and the shortcut is redesigned — or the conflict is recorded here and in
`ARCHITECTURE.md` as an explicit, dated exception.

## 1. Native first, GPUI native all the way down

PlainUI renders through GPUI's GPU renderer, layout (Taffy), text system,
windowing, and event loop. No HTML, CSS, JavaScript, WebView, browser
engine, or runtime CSS parser — ever. If a capability needs pixels, GPUI
paints them; if it needs layout, Taffy solves it; if it needs shaped text,
GPUI's text system does it.

Corollary: **reuse before rebuilding.** GPUI already provides cursor kinds,
clipboard, IME protocol, actions/keymaps, capture/bubble propagation,
focus/tab-stops, shadows, gradients, and a Tailwind-flavoured fluent style
API. PlainUI maps and composes these; it does not reimplement them.
Reimplementation requires evidence that GPUI's mechanism cannot express
the need (see `GPUI_CAPABILITIES.md` for the current evidence base).

## 2. Original design, honest inspiration

Tailwind CSS (utility/responsive thinking), shadcn/ui (customisable,
own-your-components philosophy), and modern animation libraries are
inspiration, not sources to copy. PlainUI's colour palette is authored
from perceptual criteria in a perceptually-uniform colour space; its
class/utility vocabulary, component APIs, and defaults are designed for
Rust and GPUI, not transliterated from CSS. No third-party palette, theme,
or component code is vendored.

## 3. Style and behaviour are separable

Every component is built from a **headless primitive** (state, focus,
events, keyboard behaviour, semantics) plus a **visual layer** (theme,
tokens, styling) that can be replaced wholesale. Users must be able to:

- restyle any visual property of any component,
- choose structural/dimensional/behavioural variants independently,
- build their own components on the primitives,
- define their own themes, variants, effects, and utilities,

without forking PlainUI. If customising something requires editing
library internals, the abstraction boundary is in the wrong place.

## 4. Static, type-safe, zero-magic

Lean on Rust's type system: utilities and state modifiers are typed values
and combinators, not strings parsed at runtime. Invalid combinations
should fail to compile where the type system can express that. No hidden
globals, no stringly-typed style keys, no reflection. Compile-time
structure also serves performance: what the compiler can see, the runtime
does not have to rediscover.

## 5. Composability over monoliths

Small pieces combine predictably: utilities compose into styles, styles
into components, primitives into composite components (button groups,
split buttons, toggle buttons), effects onto any element. Conditional
styles are functions of explicit state, so the same building blocks serve
every widget. A feature that only works inside one specific component is
suspect — find the primitive it belongs to.

Composition-first (permanent product rule, `COMPOSITION.md`): the
library's centre of gravity is general-purpose primitives and engines
(layout, styling, state, events, semantic actions, accessibility,
motion, effects, GPU rendering, canvas, text, data, platform). Specialized
designs — editors, pickers, docks, players, dashboards — are Recipes
built from public API, never core components with private shortcuts.
If a specialized design needs a missing general capability, the
capability belongs in core; the design itself does not.

## 6. Performance is a feature

GPUI rebuilds the element tree every frame and renders on the GPU;
PlainUI sits in that hot path. Therefore:

- No needless allocation, cloning, or string formatting while rendering.
- Cache shaped/layout-adjacent results when GPUI exposes them; recompute
  only on real input change (size, theme, text, state).
- Idle means idle: no timers, polls, or animation frames when nothing is
  changing (caret blink and running animations are the honourable,
  user-visible exceptions — and they stop when unfocused/finished).
- Frame scheduling from inside draw uses `request_animation_frame`:
  GPUI 0.2.2's `Window::refresh()` is a deliberate no-op while
  drawing (invalidator gate, `window.rs`), so in-prepaint follow-up
  frames must use the animation-frame path — relying on `refresh()`
  there silently freezes state flips on idle windows.
- Effects must justify their paint cost; a beautiful effect that forces
  full-surface repaints needs a measurable reason to exist.
- Measure before optimising, and keep the simple design until a profile
  says otherwise.

## 7. No unnecessary `unsafe`, no unnecessary dependencies

Workspace policy: `unsafe_code = "deny"`. Any exception is narrow,
locally justified in a comment, and covered by tests. Dependencies: GPUI
is the foundation; anything else must prove GPUI cannot provide it and
that its maintenance cost is worth paying. Every dependency is a
long-term support obligation for a library. The full ordering
(stdlib → GPUI → PlainUI engines → existing deps → small local
implementation → justified new dependency) and the per-addition
report (purpose, license, alternatives, direct + transitive cost,
feature-gating) live in `DEPENDENCY_POLICY.md`; every cache must be
bounded (entries and/or bytes) with a stated eviction rule.

## 8. Accessibility and reduced motion are inputs, not patches

Keyboard operability, visible focus (including `:focus-visible`-style
keyboard-only indication, via vendored input-modality tracking),
sensible tab order, semantic roles/names/states with a live
accessibility tree, and reduced-motion respect (Windows native query +
env/config fallback) are designed into primitives from the start.
Where the pinned GPUI cannot yet deliver (native screen-reader
bridging — GPUI-`main`-only AccessKit today, verified in
`GPUI_CAPABILITIES.md`), PlainUI designs the API so support becomes
additive instead of a breaking retrofit, and documents the gap
honestly rather than claiming support that does not exist (see
`ACCESSIBILITY.md`, `PLATFORM_SUPPORT.md`).

## 9. Ergonomics: one crate, one fluent language

Users add one dependency (`plainui`) and write GPUI-fluent Rust. Names
follow GPUI conventions (`div`, `px`, `Hsla`, `StyleRefinement`…), state
names follow the established vocabulary (hover, active, focus,
focus-visible, selected, checked, disabled, loading), and builders chain
the way GPUI builders chain. Consistency beats cleverness: the tenth
component should be predictable from the first nine. Simple cases stay
simple: `plainui::prelude::*` imports the builders in one line,
`Button::new("Save")` needs no id ceremony, `color_role(..)` replaces a
pair of overrides, and checkbox/switch/toggle offer uncontrolled
handles for local state — escape hatches (explicit ids, controlled
values, `.theme(..)`, raw GPUI) remain available when a case stops
being simple. Cross-cutting behaviour attaches the same way: an
extension trait (e.g. `TooltipExt::tooltip(..)`) gives every suitable
component — and raw GPUI elements — one consistent, chainable entry
point, and static aspects are plain `Copy` data usable in `const`
(`TooltipConfig`), strictly separated from per-instance runtime
state. This pattern (extension trait + const config + per-instance
state keyed by element id) is the permanent shape for future styling,
animation, effects, responsive, layout, and event systems. The
Motion and Effects engines landed in exactly this shape
(`MotionExt`/`EffectExt` + const configs + element-state runtime),
including the honest-capability rule: GPUI-0.2.2-missing primitives
(scale/rotate transforms, blur, filters, procedural gradients,
custom shaders) render for real via the vendored patch where the
renderer supports them and are otherwise modelled, computed, and
reported — never fake-rendered (see `RENDERING_CAPABILITIES.md`).

## 10. Evolve in verified phases; never ship placeholders

Work lands as working, tested vertical slices (see `ROADMAP.md`). No
dummy APIs, dead placeholder modules, or silently-unimplemented behaviour
presented as if functional. Research claims cite source; unverified
platform behaviour is labelled unverified. GPUI is pre-1.0 — the response
is exact pinning, a committed lockfile, and a recorded upgrade gate, not
floating on `*` and hoping.

## 11. Design for the long term

Public APIs are commitments. Prefer designs that survive GPUI upgrades
(headless primitives, GPUI-event reuse, an internal style/state model
mapping onto `StyleRefinement`) over designs that hard-code one GPUI
version's quirks. Windows is the development-and-verification priority,
but no decision may foreclose macOS/Linux: OS specifics stay isolated,
and “verified” is only ever claimed for platforms actually built and
tested.
