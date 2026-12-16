# Accessibility Engine

PlainUI's semantic layer: typed roles, accessible names/descriptions,
state (required/invalid/read-only/expanded/selected/checked/disabled),
relationships, and a real window-scoped accessibility tree built from
component registrations during paint.

**Honest boundary:** the semantic model and tree are implemented and
live. On Windows the tree is bridged to **UI Automation**
(`AccessibilityPlatform::current() == WindowsUiAutomation` on
Windows builds): a raw-element fragment provider in the vendored
GPUI Windows platform (handling both UIA's `UiaRootObjectId` and
MSAA's `OBJID_CLIENT` in `WM_GETOBJECT`) serves the fragment tree and
name/control-type/bounds/focus/state properties and the patterns
below, all activated through the **Semantic Action Engine**
(`SEMANTIC_ACTIONS.md`) — handlers are the components' own, with
no synthetic pointer coordinates. macOS/Linux remain
`MetadataOnly` — metadata alone is never reported as
screen-reader support there.

## Windows UIA pattern status

| Pattern / feature | Status |
| --- | --- |
| Fragment navigation (parent/children/siblings), `ElementProviderFromPoint`, `GetFocus` | Implemented (current-snapshot resolution; stale providers report element-not-available) |
| Invoke, Toggle, SelectionItem (+ container Selection), ExpandCollapse, Value, RangeValue | Implemented via semantic actions |
| Text (document/selection/visible ranges, move/expand/find, UTF-16↔UTF-8 conversion, grapheme-ish character units) | Implemented; bounding rects are node-level (no per-line geometry in snapshot); password content never exposed |
| Scroll + ScrollItem | Implemented from real `ScrollHandle` offsets/extents (ScrollArea) |
| Grid / GridItem | **Foundation only** — snapshot fields + provider patterns exist, no component emits grid data yet (future DataGrid) |
| Runtime IDs | Implemented (stable per automation id) |
| BoundingRectangle property | Implemented (VT_R8 safearray, screen physical px, consistent with fragment method) |
| Events (focus, property-changed, structure, selection, text/selection-changed) | Implemented by snapshot diffing at publish (bounded 256/publish, none on first publish); no per-frame re-raise |
| RangeValue step sizes | Decimated from span (10% / 1%) — snapshot carries no step model |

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
- Live state is wired per component at paint (`checked`, `selected`,
  `expanded`, `disabled`, slider/progress range values, select and
  text-input values via `wrap_accessible_dynamic`), so the tree —
  and therefore UIA — reflects current values, not just config.
- On Windows the lifecycle sweep publishes a `UiaSnapshotNode`
  snapshot per frame (`sync_uia_snapshot`); the GPUI provider
  compares before storing, so unchanged trees cost one compare.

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
| ToggleButton | ToggleButton | label text | checked (= selected), disabled |
| Checkbox | Checkbox | label / accessible_label | checked + indeterminate, disabled, required/invalid via config |
| Switch | Switch | label / accessible_label | checked, disabled |
| Slider | Slider | accessible_label | disabled, range min/max/now + value_text |
| RadioButton / Group | RadioButton / RadioGroup | label | selected (+checked mirror), disabled |
| Select | ComboBox | placeholder/value via label | expanded (live open state), value_text (selection), disabled |
| Tabs | TabList (+ per-tab Tab nodes) | per-tab labels | per-tab selected, disabled |
| TextInput/Textarea | TextInput/TextArea | accessible_label, placeholder fallback | value_text (live content, bullets when password), read-only, invalid, disabled |
| ProgressBar | ProgressBar | accessible_label | range 0..=1 (determinate only), read-only in UIA |
| Separator | Separator | — (decorative default) | — |
| Dialog / AlertDialog | Dialog / AlertDialog | title text | modal (structure) |
| Menus | Menu / MenuItem* | item labels | checked/selected (items) |
| Toast | Status (Alert for error variant in tree metadata parents) | title | — |
| Badge / Spinner | Status | label text | — |
| Avatar | Image | initials / accessible_label | — |
| Skeleton | (decorative, unregistered) | — | — |
| Card / Popover surface | Group | accessible_label | — |

Partially implemented: macOS/Linux native bridges (MetadataOnly),
UIA events and Text/Scroll/Grid patterns on Windows (see boundary
above), labelled-by *resolution* (ids carried, not yet resolved to
nodes), live-region announcement routing (needs UIA events).
