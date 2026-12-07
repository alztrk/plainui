# Accessibility Engine

PlainUI's semantic layer: typed roles, accessible names/descriptions,
state (required/invalid/read-only/expanded/selected/checked/disabled),
relationships, and a real window-scoped accessibility tree built from
component registrations during paint.

**Honest boundary:** the semantic model and tree are implemented and
live (`AccessibilityPlatform::current() == MetadataOnly`). Native
screen-reader bridges (Windows UI Automation, macOS Accessibility,
Linux AT-SPI) are **not yet implemented** — metadata alone is never
reported as screen-reader support. The next step is a Windows UIA
fragment provider in the vendored GPUI Windows platform fed by this
tree (tracked in ROADMAP Phase 7); until then screen-reader users get
no OS-level announcements from PlainUI. Everything below describes the
implemented metadata/tree behaviour.

## Quick API

```rust
use plainui::prelude::*;

// Reusable static defaults (const-friendly)
const NAME_FIELD: AccessibilityConfig = AccessibilityConfig::new()
    .required(true);

// Runtime builders on every component
let agree = Checkbox::new("agree", false)
    .label("I agree to the terms")
    .accessibility(AccessibilityConfig::new()
        .required(true)
        .invalid(true)
        .error_description("You must agree first"))
    .accessible_label("I agree to the terms of service");

let search = IconButton::new("search", Icon::Search.size(16.0))
    .accessible_label("Search")      // icon-only controls need a name
    .tooltip("Search");              // tooltip never substitutes for the name

let field = TextInputState::new(cx)
    .accessible_label("Email");      // pair with Label::new("Email")
```

## Roles

`SemanticRole` covers window/application/group/button/toggle-button/
checkbox/radio-button/radio-group/switch/text-input/text-area/
static-text/label/image/link/slider/progress-bar/scrollbar/tab/
tab-list/tab-panel/list/list-item/menu/menu-bar/menu-item/
menu-item-checkbox/menu-item-radio/dialog/alert-dialog/alert/
tooltip/combo-box/list-box/option/separator/heading/status/toolbar.
Every component registers with its correct default role (Button→Button,
Checkbox→Checkbox, Switch→Switch, Slider→Slider, Tabs→TabList,
Select→ComboBox, TextInput→TextInput/TextArea, ProgressBar→ProgressBar,
Separator→Separator (decorative by default), Avatar→Image,
Label→Label, Badge→Status, Spinner→Status, Skeleton→decorative,
Dialog→Dialog, AlertDialog→AlertDialog, menus→Menu, toasts→Status).
Overrides via `AccessibilityConfig::role(..)` must stay compatible
with the component's behaviour (e.g. don't role a button as a slider).

## Tree, inspector, lifecycle

- Components register nodes during paint (`register_node`): window id,
  element path (stable identity), resolved info, and **transformed**
  screen-space bounds. Registration is allocation-free when unchanged.
- `accessibility_tree(window_id)` returns a deterministic snapshot
  (parents before children); the showcase Accessibility page renders
  it live. Hidden/decorative info registers nothing.
- Nodes are generation-swept with the frame lifecycle: unmounted
  components' nodes disappear within a frame; `clear_window` on close.
- Names/descriptions/states are PlainUI metadata today; a future UIA
  provider will consume this tree without component changes.

## Labels & relationships

`labelled_by` / `described_by` carry target node ids (strings) for
name/description relationships. A `Label` next to an input is visual
text; pair it semantically with `.accessible_label(..)` on the input
(or a shared relationship id) — PlainUI does not auto-wire visual
proximity. `error_description` is announced with invalid state by
future native providers; today it is tree metadata.
TOML: `[components.<name>] accessible_label = "..."`,
`accessible_description = "..."`, plus global `[accessibility]`.

## Focus-visible, high contrast, reduced motion

- `.focus_visible(|style| ...)` paints an indicator only for
  **keyboard** focus (GPUI input-modality tracking, vendored patch).
  See `FOCUS.md`.
- `system_high_contrast()` queries Windows `SPI_GETHIGHCONTRAST`;
  `HighContrastPreference::{System,On,Off}` + `[accessibility]
  high_contrast` drive `effective_high_contrast()`. High-contrast
  fallbacks for glass/blur gradients are policy via config, not
  automatic theme switching.
- Reduced motion: Windows native query + env override (see
  `MOTION.md`). `contrast_ratio` / `meets_contrast` helpers measure
  WCAG ratios; no theme is claimed accessible by default.

## Coverage matrix

| Component | Default role | Name source | States exposed |
| --- | --- | --- | --- |
| Button / IconButton | Button | label text / `.accessible_label` | disabled |
| Checkbox | Checkbox | label / accessible_label | checked, disabled, required/invalid via config |
| Switch | Switch | label / accessible_label | checked, disabled |
| Slider | Slider | accessible_label | disabled, value_text (via config) |
| RadioButton / Group | RadioButton / RadioGroup | label | selected, disabled |
| Select | ComboBox | placeholder/value via label | expanded (config), disabled |
| Tabs | TabList | accessible_label | — (tab child states via config) |
| TextInput/Textarea | TextInput/TextArea | accessible_label, placeholder fallback | read-only, invalid, disabled |
| ProgressBar | ProgressBar | accessible_label | disabled |
| Separator | Separator | — (decorative default) | — |
| Dialog / AlertDialog | Dialog / AlertDialog | title text | modal (structure) |
| Menus | Menu / MenuItem* | item labels | checked/selected (items) |
| Toast | Status (Alert for error variant in tree metadata parents) | title | — |
| Badge / Spinner | Status | label text | — |
| Avatar | Image | initials / accessible_label | — |
| Skeleton | (decorative, unregistered) | — | — |
| Card / Popover surface | Group | accessible_label | — |

Partially implemented: native provider bridges (blocked, see above),
labelled-by *resolution* (ids carried, not yet resolved to nodes),
live-region announcement routing (needs the native bridge).
