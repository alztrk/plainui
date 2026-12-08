//! PlainUI Showcase — a sade, docs-style native GPUI component gallery.
//!
//! Layout: fixed header (brand, version, theme switch), a scrollable
//! left navigation with live search (Foundation + Components), and a
//! wide scrolling preview area with one page per component/foundation
//! topic. Every preview is a real PlainUI component driven by the
//! current theme; helper views here are showcase-local scaffolding, not
//! library components. No HTML/CSS/JS, no WebView, no third-party UI
//! library.
// This is a binary crate; its internal page enum needs no rustdoc.
#![allow(missing_docs)]

mod components_pages;
mod foundation;
mod guide_pages;
mod motion_pages;
mod overlay_pages;

use plainui::gpui::{
    App, AppContext, Application, Bounds, ClickEvent, Context, CursorStyle, Div, Entity,
    FocusHandle, Hsla, InteractiveElement, ParentElement, Render, ScrollHandle, Stateful,
    StatefulInteractiveElement, Styled, TitlebarOptions, WeakEntity, Window, WindowBounds,
    WindowOptions, div, point, prelude::*, px, size,
};
use plainui::prelude::*;
use plainui::semantic::SemanticColor;
use plainui::styling::TokenStyleExt;
use plainui::theme::{Theme, ThemeMode};
use plainui::tokens::{LineHeight, TextSize, Weight};

/// Showcase page (foundation topics + one page per component).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Page {
    // Guide
    GettingStarted,
    Configuration,
    Styling,
    Layout,
    Responsive,
    Icons,
    Interaction,
    Utilities,
    Compositions,
    Reactive,
    Command,
    Routing,
    Shell,
    Assets,
    DevTools,
    DesignSystems,
    Recipes,
    // Foundation
    Colors,
    SemanticColors,
    Typography,
    Spacing,
    Radius,
    Shadows,
    Themes,
    Tokens,
    Motion,
    Effects,
    Connected,
    NativeRendering,
    GpuPlayground,
    Glass,
    // Components
    Button,
    IconButton,
    ButtonGroup,
    SplitButton,
    ToggleButton,
    Input,
    Textarea,
    Label,
    Checkbox,
    Radio,
    Switch,
    Slider,
    Select,
    Badge,
    Avatar,
    Card,
    Separator,
    Progress,
    Spinner,
    Skeleton,
    Tabs,
    Tooltip,
    ScrollArea,
    Accordion,
    ListBox,
    NumberInput,
    DragDrop,
    Virtualization,
    Charts,
    TextContent,
    Canvas,
    Accessibility,
    Overlays,
}

impl Page {
    pub const GUIDE: [Page; 17] = [
        Page::GettingStarted,
        Page::Configuration,
        Page::Styling,
        Page::Layout,
        Page::Responsive,
        Page::Icons,
        Page::Interaction,
        Page::Utilities,
        Page::Compositions,
        Page::Reactive,
        Page::Command,
        Page::Routing,
        Page::Shell,
        Page::Assets,
        Page::DevTools,
        Page::DesignSystems,
        Page::Recipes,
    ];

    pub const FOUNDATION: [Page; 14] = [
        Page::Colors,
        Page::SemanticColors,
        Page::Typography,
        Page::Spacing,
        Page::Radius,
        Page::Shadows,
        Page::Themes,
        Page::Tokens,
        Page::Motion,
        Page::Effects,
        Page::Connected,
        Page::NativeRendering,
        Page::GpuPlayground,
        Page::Glass,
    ];

    pub const OVERLAYS: [Page; 2] = [Page::Accessibility, Page::Overlays];

    pub const COMPONENTS: [Page; 31] = [
        Page::Button,
        Page::IconButton,
        Page::ButtonGroup,
        Page::SplitButton,
        Page::ToggleButton,
        Page::Input,
        Page::Textarea,
        Page::Label,
        Page::Checkbox,
        Page::Radio,
        Page::Switch,
        Page::Slider,
        Page::Select,
        Page::Badge,
        Page::Avatar,
        Page::Card,
        Page::Separator,
        Page::Progress,
        Page::Spinner,
        Page::Skeleton,
        Page::Tabs,
        Page::Tooltip,
        Page::ScrollArea,
        Page::Accordion,
        Page::ListBox,
        Page::NumberInput,
        Page::DragDrop,
        Page::Virtualization,
        Page::Charts,
        Page::TextContent,
        Page::Canvas,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Page::GettingStarted => "Getting Started",
            Page::Configuration => "Configuration",
            Page::Styling => "Styling",
            Page::Layout => "Layout",
            Page::Responsive => "Responsive",
            Page::Icons => "Icons",
            Page::Interaction => "Interaction",
            Page::Utilities => "Utilities",
            Page::Compositions => "Compositions",
            Page::Reactive => "Reactive State & Forms",
            Page::Command => "Command Engine",
            Page::Routing => "Routing & Persistence",
            Page::Shell => "Application Shell",
            Page::Assets => "Assets, Fonts & i18n",
            Page::DevTools => "DevTools",
            Page::DesignSystems => "Design Systems",
            Page::Recipes => "Recipes Gallery",
            Page::Colors => "Colors",
            Page::SemanticColors => "Semantic Colors",
            Page::Typography => "Typography",
            Page::Spacing => "Spacing",
            Page::Radius => "Radius",
            Page::Shadows => "Shadows",
            Page::Themes => "Themes",
            Page::Tokens => "Tokens",
            Page::Motion => "Motion",
            Page::Effects => "Effects",
            Page::Connected => "Connected Components",
            Page::NativeRendering => "Native Rendering",
            Page::GpuPlayground => "GPU Playground",
            Page::Glass => "Glass Engine",
            Page::Button => "Button",
            Page::IconButton => "Icon Button",
            Page::ButtonGroup => "Button Group",
            Page::SplitButton => "Split Button",
            Page::ToggleButton => "Toggle Button",
            Page::Input => "Input",
            Page::Textarea => "Textarea",
            Page::Label => "Label",
            Page::Checkbox => "Checkbox",
            Page::Radio => "Radio Button",
            Page::Switch => "Switch",
            Page::Slider => "Slider",
            Page::Select => "Select",
            Page::Badge => "Badge",
            Page::Avatar => "Avatar",
            Page::Card => "Card",
            Page::Separator => "Separator",
            Page::Progress => "Progress Bar",
            Page::Spinner => "Spinner",
            Page::Skeleton => "Skeleton",
            Page::Tabs => "Tabs",
            Page::Tooltip => "Tooltip",
            Page::ScrollArea => "Scroll Area & Scrollbar",
            Page::Accordion => "Accordion & Collapsible",
            Page::ListBox => "ListBox",
            Page::NumberInput => "Number Input",
            Page::DragDrop => "Drag & Drop",
            Page::Virtualization => "Virtualization & Data",
            Page::Charts => "Charts",
            Page::TextContent => "Advanced Text",
            Page::Canvas => "Canvas & Vector",
            Page::Accessibility => "Accessibility",
            Page::Overlays => "Overlays",
        }
    }

    #[must_use]
    pub const fn description(self) -> &'static str {
        match self {
            Page::GettingStarted => {
                "Install PlainUI, initialize it zero-config, and build the minimal example."
            }
            Page::Configuration => {
                "plainui.toml discovery, schema, programmatic overrides, and atomic reload."
            }
            Page::Styling => {
                "Reusable const styles, composition, conditional states, custom variants, and slots."
            }
            Page::Layout => {
                "Flex, Grid, stacks, centering, spacers, splits, and scoped containers."
            }
            Page::Responsive => {
                "Viewport breakpoints and container queries evaluated at layout time."
            }
            Page::Icons => {
                "Built-in icon packs (Lucide, Tabler, Phosphor, Fluent, Heroicons, Material Symbols, Iconoir, Bootstrap, Radix) with search, styles, semantic mapping, and custom SVG support."
            }
            Page::Interaction => {
                "Unified pointer, keyboard, and focus events with reusable handlers."
            }
            Page::Utilities => {
                "Typed utility styles: rem/auto lengths, logical properties, visibility modes, insets, text transforms, named grid areas, group conditions, observers, and scroll snapping."
            }
            Page::Compositions => {
                "Headless composition examples built from public primitives: settings card, connect card, and state-machine driven controls."
            }
            Page::Reactive => {
                "Signals, derived values, and batching drive this page; the form demo wires validated fields to text inputs with live errors and submit/reset."
            }
            Page::Command => {
                "Named commands with keybindings (Ctrl+I / Ctrl+D / Ctrl+0), command buttons, and a fuzzy palette over the shared registry."
            }
            Page::Routing => {
                "History router with guards, pattern matching and params, plus signal persistence in memory/file stores."
            }
            Page::Shell => {
                "Data-driven menu bar bound to the command registry (live shortcut hints + enablement), window config helpers, and platform capability facts."
            }
            Page::Assets => {
                "Embedded/memory/directory asset sources, runtime font registration helpers, and locale string tables with fallback, plurals, and number grouping."
            }
            Page::DevTools => {
                "Live diagnostics panel, bounded perf sampling, and the accessibility-tree inspector over the shared metadata/registry state."
            }
            Page::DesignSystems => {
                "Built-in design systems (Plain Modern, Material, Fluent, Cupertino, Minimal, Retro, Headless) — same behaviours, different tokens/themes/variants."
            }
            Page::Recipes => {
                "Copyable specialized designs built only from public API: color, gradient, glass, easing and shadow editors, a theme builder, and a floating dock."
            }
            Page::Colors => {
                "The original OKLCH palette: 15 families × steps 50–950, gamut-mapped to sRGB. Click a swatch to copy its hex value."
            }
            Page::SemanticColors => "Design roles components consume instead of raw shades.",
            Page::Typography => "Font sizes, weights, and line heights from the token scale.",
            Page::Spacing => "The spacing unit and density-adjusted scale.",
            Page::Radius => "Corner-radius steps from none to full.",
            Page::Shadows => "Elevation shadows coloured by the theme shadow role.",
            Page::Themes => "Light, dark, custom themes, and live accent switching.",
            Page::Tokens => "Every token value, with live density and spacing controls.",
            Page::Motion => {
                "Shared Motion Engine: enter/hover/focus animations, springs, stagger, presence, and programmatic control."
            }
            Page::Effects => {
                "Shared Effects Engine: linear gradients, layered shadows, glass/glow compositions, transforms, and capability truth."
            }
            Page::Connected => {
                "ConnectedComponentGeometry: shared outer shape for SplitButton/ButtonGroup — square junctions, one shared border."
            }
            Page::NativeRendering => {
                "Native Rendering Engine: advanced gradient textures, animated effect transitions, and the honest renderer capability matrix."
            }
            Page::GpuPlayground => {
                "Advanced GPU graphics: blend modes, isolation, masks, mesh gradients, shader materials, and live capability/diagnostic reporting (estimates, not measurements)."
            }
            Page::Glass => {
                "Independent Glass Engine: optical materials (backdrop blur, edge refraction, chromatic aberration, fresnel/specular terms) over a live gradient backdrop, with capability truth and reduced transparency."
            }
            Page::Button => {
                "Text button with visual variants, sizes, icons, loading and disabled states."
            }
            Page::IconButton => "Square icon-only button.",
            Page::ButtonGroup => "Joined buttons sharing borders and squared inner corners.",
            Page::SplitButton => "Primary action with a dropdown menu trigger.",
            Page::ToggleButton => "Controlled pressed/unpressed toggle button.",
            Page::Input => {
                "Single-line text editing: type, select, copy/paste, undo, IME, validation."
            }
            Page::Textarea => "Multi-line editing with wrapping and Enter for new lines.",
            Page::Label => "Form labels, required markers, and selectable text.",
            Page::Checkbox => "Controlled checkbox with indeterminate state.",
            Page::Radio => "Radio buttons and a single-choice radio group.",
            Page::Switch => "On/off switch.",
            Page::Slider => "Draggable value slider with optional step snapping.",
            Page::Select => "Controlled dropdown select (mouse and keyboard).",
            Page::Badge => "Small status pills and dots.",
            Page::Avatar => "Circular avatars with initials or custom content.",
            Page::Card => "Surface container with header, body, and footer slots.",
            Page::Separator => "Horizontal and vertical dividers.",
            Page::Progress => "Determinate and indeterminate progress bars.",
            Page::Spinner => "Rotating eight-spoke loading indicator.",
            Page::Skeleton => "Shimmering loading placeholders.",
            Page::Tabs => "Controlled tab selection with keyboard navigation.",
            Page::Tooltip => "Hover tooltips above and below a trigger.",
            Page::ScrollArea => {
                "Scrollable viewport with classic/overlay scrollbars: auto, always, auto-hide, horizontal and both-axis modes."
            }
            Page::Accordion => {
                "Expandable disclosure sections: single-open accordion and a standalone collapsible on the shared ExpandableBehavior."
            }
            Page::ListBox => {
                "Keyboard-navigable option list: single selection follows focus, multiple selection toggles with Space, typeahead by first letter."
            }
            Page::NumberInput => {
                "Numeric text field with steppers: typed commits are range/step-normalized, invalid text is marked, Up/Down step."
            }
            Page::DragDrop => {
                "Typed drag sources and drop targets on GPUI drag sessions: drag a chip onto Basket (accepts all) or Favorites (C-names only); hover highlights from the shared session signal."
            }
            Page::Virtualization => {
                "10,000-row fixed virtual list, variable-height list, and a sortable/selectable DataGrid — only visible rows are built."
            }
            Page::Charts => {
                "Bar, line, area and pie charts painted on GPUI canvas with nice ticks, legends, and accessible data summaries."
            }
            Page::TextContent => {
                "Rich text spans, inline links, code blocks with copy, and callouts — composed on GPUI's text system and theme tokens."
            }
            Page::Canvas => {
                "Native canvas painting with vector paths: star polygon, Bézier wave with control points, and an arc gauge drawn in local coordinates."
            }
            Page::Accessibility => {
                "Semantic roles, live accessibility tree inspector, accessible names, focus-visible, high contrast, and reduced motion."
            }
            Page::Overlays => {
                "Popover, menus, context menu, dialog, alert dialog, drawer, toast, hover card, nested overlays, and custom shaders."
            }
        }
    }
}

/// Showcase application state. Underscore-prefixed entity fields are
/// demo inputs created once in `new`.
#[allow(clippy::struct_excessive_bools)] // independent demo toggles
pub struct Showcase {
    pub(crate) page: Page,
    pub(crate) theme: Theme,
    pub(crate) search_input: Entity<TextInputState>,
    pub(crate) name_input: Entity<TextInputState>,
    pub(crate) password_input: Entity<TextInputState>,
    pub(crate) readonly_input: Entity<TextInputState>,
    pub(crate) disabled_input: Entity<TextInputState>,
    pub(crate) textarea_input: Entity<TextInputState>,
    pub(crate) slot_input: Entity<TextInputState>,
    // Retained to keep the slot view entities alive (the input
    // holds AnyView clones; these fields are the owners).
    #[allow(dead_code)]
    pub(crate) slot_leading: Entity<IconGlyphView>,
    #[allow(dead_code)]
    pub(crate) slot_trailing: Entity<IconGlyphView>,
    pub(crate) selectable_para: Entity<SelectableTextState>,
    pub(crate) clicks: u32,
    pub(crate) last_event: String,
    pub(crate) agree: CheckboxState,
    pub(crate) updates_handle: CheckboxHandle,
    pub(crate) radio_value: &'static str,
    pub(crate) switch_handle: SwitchHandle,
    pub(crate) slider_value: f32,
    pub(crate) slider_snapped: f32,
    pub(crate) select_value: Option<&'static str>,
    pub(crate) select_open: bool,
    pub(crate) select_highlight: usize,
    pub(crate) tabs_selected: usize,
    pub(crate) progress_percent: f32,
    pub(crate) toggle_on: bool,
    pub(crate) split_open: bool,
    pub(crate) password_open: bool,
    pub(crate) nav_scroll: ScrollHandle,
    pub(crate) content_scroll: ScrollHandle,
    pub(crate) toggle_focus: FocusHandle,
    pub(crate) switch_focus: FocusHandle,
    pub(crate) tabs_focus: FocusHandle,
    pub(crate) select_focus: FocusHandle,
    pub(crate) slider_focus: FocusHandle,
    pub(crate) checkbox_focus: FocusHandle,
    pub(crate) split_focus: FocusHandle,
    pub(crate) tooltip_focus: FocusHandle,
    pub(crate) slider_handle: SliderHandle,
    pub(crate) accordion_handle: AccordionHandle,
    pub(crate) collapsible_handle: CollapsibleHandle,
    pub(crate) listbox_handle: ListBoxHandle,
    pub(crate) listbox_multi_handle: ListBoxHandle,
    pub(crate) listbox_focus: FocusHandle,
    pub(crate) number_input: Entity<NumberInputState>,
    pub(crate) virtual_scroll: plainui::gpui::UniformListScrollHandle,
    pub(crate) variable_state: gpui::ListState,
    pub(crate) grid_scroll: plainui::gpui::UniformListScrollHandle,
    pub(crate) grid_rows: Vec<Vec<String>>,
    pub(crate) grid_sort: Option<SortState>,
    pub(crate) grid_selected: Option<usize>,
    pub(crate) grid_focus: FocusHandle,
    pub(crate) dnd_session: DragSession<String>,
    pub(crate) dnd_basket: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
    pub(crate) dnd_favorites: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
    pub(crate) _dnd_binding: Option<Subscription>,
    pub(crate) counter_signal: Signal<i32>,
    pub(crate) doubled_signal: Signal<i32>,
    pub(crate) translator: Translator,
    pub(crate) window_id_cached: Option<gpui::WindowId>,
    // Recipe editor state (uncontrolled slider handles; the
    // Recipes page reads them at render and previews live).
    pub(crate) recipe_color_h: SliderHandle,
    pub(crate) recipe_color_s: SliderHandle,
    pub(crate) recipe_color_l: SliderHandle,
    pub(crate) recipe_grad_angle: SliderHandle,
    pub(crate) recipe_grad_mid: SliderHandle,
    pub(crate) recipe_glass_blur: SliderHandle,
    pub(crate) recipe_glass_refr: SliderHandle,
    pub(crate) recipe_glass_thick: SliderHandle,
    pub(crate) recipe_glass_chroma: SliderHandle,
    pub(crate) recipe_glass_fres: SliderHandle,
    pub(crate) recipe_ease_x1: SliderHandle,
    pub(crate) recipe_ease_y1: SliderHandle,
    pub(crate) recipe_ease_x2: SliderHandle,
    pub(crate) recipe_ease_y2: SliderHandle,
    pub(crate) recipe_shadow_off: SliderHandle,
    pub(crate) recipe_shadow_blur: SliderHandle,
    pub(crate) recipe_shadow_spread: SliderHandle,
    pub(crate) recipe_shadow_opacity: SliderHandle,
    pub(crate) recipe_theme_hue: SliderHandle,
    pub(crate) recipe_theme_radius: SliderHandle,
    pub(crate) recipe_theme_density: std::rc::Rc<std::cell::Cell<plainui::tokens::Density>>,
    pub(crate) router: Router,
    pub(crate) admin_allowed: std::rc::Rc<std::cell::Cell<bool>>,
    pub(crate) persist_store: std::rc::Rc<MemoryStore>,
    pub(crate) _router_binding: Option<PersistBinding<String>>,
    pub(crate) _counter_binding: Option<PersistBinding<i32>>,
    pub(crate) form: Form,
    pub(crate) form_name: FormField<String>,
    pub(crate) form_age: FormField<f32>,
    pub(crate) form_name_input: Entity<TextInputState>,
    pub(crate) form_age_input: Entity<TextInputState>,
    // Held for lifetime: dropping either subscription unbinds
    // the field-to-text-input sync.
    pub(crate) command_search_input: Entity<TextInputState>,
    pub(crate) _form_name_binding: Option<Subscription>,
    pub(crate) _form_age_binding: Option<Subscription>,
    pub(crate) motion_visible: bool,
    pub(crate) motion_handle: AnimationHandle,
    pub(crate) motion_focus: FocusHandle,
    pub(crate) transition_active: bool,
    pub(crate) dialog_open: bool,
    pub(crate) alert_open: bool,
    pub(crate) drawer_open: bool,
    pub(crate) icon_search_input: Entity<TextInputState>,
    pub(crate) icon_pack: IconPack,
    pub(crate) icon_style_index: usize,
    pub(crate) icon_size: f32,
    pub(crate) icon_page: usize,
    pub(crate) icon_color_index: usize,
    pub(crate) icon_stroke: f32,
    pub(crate) custom_toggle: ToggleBehavior,
    pub(crate) custom_editor: Entity<CustomEditor>,
    pub(crate) preset_toggle: ToggleBehavior,
    pub(crate) selection_behavior: SelectionBehavior,
    pub(crate) expandable_behavior: ExpandableBehavior,
    pub(crate) range_behavior: RangeBehavior,
}

/// Small showcase-local view used as a text-input slot (slots are
/// entity views; see `TextInputState::leading`).
pub struct IconGlyphView {
    icon: plainui::icons::IconKind,
}

/// Custom editable composition proof (Compositions page):
/// a showcase-local editor entity built **only** on public
/// PlainUI API — `TextEditingEngine` owns buffer/caret/
/// selection/undo, `TextIndexMap` helpers serve IME UTF-16
/// conversion, and `wrap_lines` shapes the display. No
/// `TextInputState` is embedded; presentation (border,
/// padding, caret) is entirely custom.
pub struct CustomEditor {
    engine: TextEditingEngine,
    focus: FocusHandle,
    lines: Vec<plainui::components::text_input::PaintLine>,
    config: EditableConfig,
}

impl CustomEditor {
    fn new(cx: &mut Context<Self>) -> CustomEditor {
        CustomEditor {
            engine: TextEditingEngine::with_content("Type here (custom editor)"),
            focus: cx.focus_handle(),
            lines: Vec::new(),
            config: EditableConfig::new(),
        }
    }

    fn editable(&self) -> bool {
        !self.config.read_only && !self.config.disabled
    }

    fn replace(&mut self, range: std::ops::Range<usize>, text: &str, cx: &mut Context<Self>) {
        if !self.editable() {
            return;
        }
        self.engine.replace_range(range, text, true);
        cx.notify();
    }

    fn act_backspace(
        &mut self,
        _a: &plainui::components::text_input::Backspace,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let cursor = self.engine.cursor_offset();
        let range = if self.engine.selected_range().is_empty() {
            self.engine.previous_boundary(cursor)..cursor
        } else {
            self.engine.selected_range()
        };
        self.replace(range, "", cx);
    }

    fn act_delete(
        &mut self,
        _a: &plainui::components::text_input::Delete,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let cursor = self.engine.cursor_offset();
        let range = if self.engine.selected_range().is_empty() {
            cursor..self.engine.next_boundary(cursor)
        } else {
            self.engine.selected_range()
        };
        self.replace(range, "", cx);
    }

    fn act_left(
        &mut self,
        _a: &plainui::components::text_input::Left,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let target = if self.engine.selected_range().is_empty() {
            self.engine.previous_boundary(self.engine.cursor_offset())
        } else {
            self.engine.selected_range().start
        };
        self.engine.move_to(target);
        cx.notify();
    }

    fn act_right(
        &mut self,
        _a: &plainui::components::text_input::Right,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let target = if self.engine.selected_range().is_empty() {
            self.engine.next_boundary(self.engine.cursor_offset())
        } else {
            self.engine.selected_range().end
        };
        self.engine.move_to(target);
        cx.notify();
    }

    fn act_home(
        &mut self,
        _a: &plainui::components::text_input::Home,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.engine.move_to(0);
        cx.notify();
    }

    fn act_end(
        &mut self,
        _a: &plainui::components::text_input::End,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.engine.move_to(self.engine.content().len());
        cx.notify();
    }

    fn act_select_all(
        &mut self,
        _a: &plainui::components::text_input::SelectAll,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.engine.select_all();
        cx.notify();
    }

    fn act_undo(
        &mut self,
        _a: &plainui::components::text_input::Undo,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.editable() {
            self.engine.undo();
            cx.notify();
        }
    }

    fn act_redo(
        &mut self,
        _a: &plainui::components::text_input::Redo,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.editable() {
            self.engine.redo();
            cx.notify();
        }
    }

    fn act_copy(
        &mut self,
        _a: &plainui::components::text_input::Copy,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.engine.selected_range().is_empty() {
            cx.write_to_clipboard(plainui::gpui::ClipboardItem::new_string(
                self.engine.selected_text().to_string(),
            ));
        }
    }

    fn act_cut(
        &mut self,
        _a: &plainui::components::text_input::Cut,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.act_copy(&plainui::components::text_input::Copy, _w, cx);
        let range = self.engine.selected_range();
        self.replace(range, "", cx);
    }

    fn act_paste(
        &mut self,
        _a: &plainui::components::text_input::Paste,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            let range = self.engine.selected_range();
            self.replace(range, &text, cx);
        }
    }

    fn act_enter(
        &mut self,
        _a: &plainui::components::text_input::Enter,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = self.engine.selected_range();
        self.replace(range, "\n", cx);
    }

    fn index_for_point(&self, position: plainui::gpui::Point<plainui::gpui::Pixels>) -> usize {
        for line in &self.lines {
            if position.y <= line.bounds.bottom() {
                let local = line
                    .line
                    .closest_index_for_x(position.x - line.bounds.left());
                return (line.range.start + local).min(self.engine.content().len());
            }
        }
        self.engine.content().len()
    }

    fn on_mouse_down(
        &mut self,
        event: &plainui::gpui::MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.focus.focus(window);
        let index = self.index_for_point(event.position);
        if event.modifiers.shift {
            self.engine.select_to(index, true);
        } else {
            self.engine.move_to(index);
        }
        cx.notify();
    }
}

impl plainui::gpui::Focusable for CustomEditor {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl plainui::gpui::EntityInputHandler for CustomEditor {
    fn text_for_range(
        &mut self,
        range_utf16: std::ops::Range<usize>,
        actual_range: &mut Option<std::ops::Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = plainui::text_mapping::range_from_utf16(self.engine.content(), &range_utf16);
        actual_range.replace(plainui::text_mapping::range_to_utf16(
            self.engine.content(),
            &range,
        ));
        Some(self.engine.content()[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<plainui::gpui::UTF16Selection> {
        Some(plainui::gpui::UTF16Selection {
            range: plainui::text_mapping::range_to_utf16(
                self.engine.content(),
                &self.engine.selected_range(),
            ),
            reversed: self.engine.selection_reversed(),
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<std::ops::Range<usize>> {
        self.engine
            .marked_range()
            .map(|range| plainui::text_mapping::range_to_utf16(self.engine.content(), &range))
    }

    fn unmark_text(&mut self, _window: &mut Window, _cx: &mut Context<Self>) {
        self.engine.set_marked_range(None);
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<std::ops::Range<usize>>,
        new_text: &str,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range| plainui::text_mapping::range_from_utf16(self.engine.content(), range))
            .or_else(|| self.engine.marked_range())
            .unwrap_or_else(|| self.engine.selected_range());
        let start = range.start;
        self.replace(range, new_text, cx);
        self.engine.set_marked_range(if new_text.is_empty() {
            None
        } else {
            Some(start..start + new_text.len())
        });
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<std::ops::Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<std::ops::Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range| plainui::text_mapping::range_from_utf16(self.engine.content(), range))
            .or_else(|| self.engine.marked_range())
            .unwrap_or_else(|| self.engine.selected_range());
        let start = range.start;
        self.replace(range, new_text, cx);
        self.engine.set_marked_range(if new_text.is_empty() {
            None
        } else {
            Some(start..start + new_text.len())
        });
        if let Some(selected) = new_selected_range_utf16 {
            let s = start
                + plainui::text_mapping::byte_offset_for_utf16(
                    self.engine.content(),
                    selected.start,
                );
            let e = start
                + plainui::text_mapping::byte_offset_for_utf16(self.engine.content(), selected.end);
            self.engine.set_selection(s..e.max(s), false);
        }
        let _ = window;
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: std::ops::Range<usize>,
        _bounds: plainui::gpui::Bounds<plainui::gpui::Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<plainui::gpui::Bounds<plainui::gpui::Pixels>> {
        let range = plainui::text_mapping::range_from_utf16(self.engine.content(), &range_utf16);
        let line = self
            .lines
            .iter()
            .find(|line| range.start >= line.range.start && range.start <= line.range.end)?;
        let x0 = line.bounds.left() + line.line.x_for_index(range.start - line.range.start);
        let x1 = line.bounds.left()
            + line
                .line
                .x_for_index(range.end.min(line.range.end) - line.range.start);
        Some(Bounds::from_corners(
            plainui::gpui::point(x0, line.bounds.top()),
            plainui::gpui::point(x1, line.bounds.bottom()),
        ))
    }

    fn character_index_for_point(
        &mut self,
        point: plainui::gpui::Point<plainui::gpui::Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let line = self
            .lines
            .iter()
            .find(|line| point.y >= line.bounds.top() && point.y <= line.bounds.bottom())?;
        let local = line.line.index_for_x(point.x - line.bounds.left())?;
        Some(plainui::text_mapping::utf16_offset_for_byte(
            self.engine.content(),
            line.range.start + local,
        ))
    }
}

/// Painting element for `CustomEditor`: shapes lines through
/// the public `wrap_lines`, draws selection + caret quads.
struct CustomEditorElement {
    editor: Entity<CustomEditor>,
}

impl plainui::gpui::IntoElement for CustomEditorElement {
    type Element = Self;
    fn into_element(self) -> Self {
        self
    }
}

impl plainui::gpui::Element for CustomEditorElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<plainui::gpui::ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&plainui::gpui::GlobalElementId>,
        _inspector_id: Option<&plainui::gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (plainui::gpui::LayoutId, ()) {
        let mut style = plainui::gpui::Style::default();
        style.size.width = plainui::gpui::relative(1.0).into();
        style.size.height = px(56.0).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&plainui::gpui::GlobalElementId>,
        _inspector_id: Option<&plainui::gpui::InspectorElementId>,
        bounds: plainui::gpui::Bounds<plainui::gpui::Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let editor = self.editor.clone();
        let content = editor.read(cx).engine.content().to_string();
        let font = window.text_style().font();
        let color = window.text_style().color;
        let font_size = px(14.0);
        let line_h = px(20.0);
        let shaped = plainui::components::text_input::wrap_lines(
            window,
            &content,
            bounds.size.width,
            true,
            font_size,
            |_text, range| {
                vec![plainui::gpui::TextRun {
                    len: range.end - range.start,
                    font: font.clone(),
                    color,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                    letter_spacing: px(0.0),
                    word_spacing: px(0.0),
                    overline: None,
                    text_shadow: None,
                }]
            },
        );
        let mut lines = Vec::with_capacity(shaped.len());
        for (index, (range, line)) in shaped.into_iter().enumerate() {
            lines.push(plainui::components::text_input::PaintLine {
                range,
                line,
                bounds: Bounds::new(
                    plainui::gpui::point(bounds.left(), bounds.top() + line_h * index as f32),
                    plainui::gpui::size(bounds.size.width, line_h),
                ),
            });
        }
        editor.update(cx, |state, _cx| {
            state.lines = lines;
        });
    }

    fn paint(
        &mut self,
        _id: Option<&plainui::gpui::GlobalElementId>,
        _inspector_id: Option<&plainui::gpui::InspectorElementId>,
        _bounds: plainui::gpui::Bounds<plainui::gpui::Pixels>,
        _request_layout: &mut (),
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let (lines, selection, caret) = {
            let editor = self.editor.read(cx);
            (
                editor.lines.clone(),
                editor.engine.selected_range(),
                editor.engine.cursor_offset(),
            )
        };
        for line in &lines {
            if !selection.is_empty() {
                let start = selection.start.max(line.range.start);
                let end = selection.end.min(line.range.end);
                if start < end {
                    window.paint_quad(plainui::gpui::fill(
                        Bounds::from_corners(
                            plainui::gpui::point(
                                line.bounds.left()
                                    + line.line.x_for_index(start - line.range.start),
                                line.bounds.top(),
                            ),
                            plainui::gpui::point(
                                line.bounds.left() + line.line.x_for_index(end - line.range.start),
                                line.bounds.bottom(),
                            ),
                        ),
                        plainui::theme::Theme::light()
                            .colors
                            .get(plainui::semantic::SemanticColor::Selection),
                    ));
                }
            }
            let _ = line.line.paint(line.bounds.origin, px(20.0), window, cx);
            if caret >= line.range.start && caret <= line.range.end {
                let x = line.bounds.left() + line.line.x_for_index(caret - line.range.start);
                window.paint_quad(plainui::gpui::fill(
                    Bounds::new(
                        plainui::gpui::point(x, line.bounds.top()),
                        plainui::gpui::size(px(2.0), line.bounds.size.height),
                    ),
                    plainui::gpui::hsla(0.0, 0.0, 0.0, 1.0),
                ));
            }
        }
    }
}

impl Render for CustomEditor {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let editor = cx.entity();
        let element = div()
            .id("custom-editor")
            .key_context("ShowcaseCustomEditor")
            .track_focus(&self.focus)
            .tab_stop(true)
            .flex()
            .w(px(420.0))
            .p(px(8.0))
            .rounded(px(8.0))
            .border_1()
            .border_color(
                plainui::theme::Theme::light()
                    .colors
                    .get(plainui::semantic::SemanticColor::Border),
            )
            .bg(plainui::theme::Theme::light()
                .colors
                .get(plainui::semantic::SemanticColor::Background))
            .on_action(cx.listener(Self::act_backspace))
            .on_action(cx.listener(Self::act_delete))
            .on_action(cx.listener(Self::act_left))
            .on_action(cx.listener(Self::act_right))
            .on_action(cx.listener(Self::act_home))
            .on_action(cx.listener(Self::act_end))
            .on_action(cx.listener(Self::act_select_all))
            .on_action(cx.listener(Self::act_undo))
            .on_action(cx.listener(Self::act_redo))
            .on_action(cx.listener(Self::act_copy))
            .on_action(cx.listener(Self::act_cut))
            .on_action(cx.listener(Self::act_paste))
            .on_action(cx.listener(Self::act_enter))
            .on_mouse_down(
                plainui::gpui::MouseButton::Left,
                cx.listener(Self::on_mouse_down),
            )
            .child(CustomEditorElement {
                editor: editor.clone(),
            });
        let mut info = plainui::accessibility::AccessibilityInfo::for_role(
            plainui::accessibility::SemanticRole::TextInput,
        );
        info.name = Some("Custom editor".into());
        let semantic_editor = editor.clone();
        let focus_handle = self.focus.clone();
        plainui::accessibility::wrap_accessible_with_actions(
            element.into_any_element(),
            info,
            Some(focus_handle),
            std::rc::Rc::new(move |action, _bounds, window, cx| {
                use plainui::semantic_actions::{ActionError, SemanticAction};
                match action {
                    SemanticAction::Invoke => {
                        semantic_editor.update(cx, |state, _cx| {
                            state.focus.focus(window);
                        });
                        Ok(())
                    }
                    _ => Err(ActionError::Unsupported),
                }
            }),
        )
    }
}

impl Render for IconGlyphView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .child(Icon::new(self.icon).size(16.0))
    }
}

impl Showcase {
    fn new(cx: &mut Context<Self>) -> Showcase {
        let theme = Theme::light();
        plainui::theme::set_global_theme(theme.clone());
        // Custom-editor keymap (same action types as text
        // inputs, scoped to the editor's own key context).
        {
            use plainui::components::text_input::{
                Backspace, Copy, Cut, Delete, End, Enter, Home, Left, Paste, Redo, Right,
                SelectAll, SelectLeft, SelectRight, Undo,
            };
            cx.bind_keys([
                plainui::gpui::KeyBinding::new(
                    "backspace",
                    Backspace,
                    Some("ShowcaseCustomEditor"),
                ),
                plainui::gpui::KeyBinding::new("delete", Delete, Some("ShowcaseCustomEditor")),
                plainui::gpui::KeyBinding::new("left", Left, Some("ShowcaseCustomEditor")),
                plainui::gpui::KeyBinding::new("right", Right, Some("ShowcaseCustomEditor")),
                plainui::gpui::KeyBinding::new(
                    "shift-left",
                    SelectLeft,
                    Some("ShowcaseCustomEditor"),
                ),
                plainui::gpui::KeyBinding::new(
                    "shift-right",
                    SelectRight,
                    Some("ShowcaseCustomEditor"),
                ),
                plainui::gpui::KeyBinding::new("ctrl-a", SelectAll, Some("ShowcaseCustomEditor")),
                plainui::gpui::KeyBinding::new("home", Home, Some("ShowcaseCustomEditor")),
                plainui::gpui::KeyBinding::new("end", End, Some("ShowcaseCustomEditor")),
                plainui::gpui::KeyBinding::new("enter", Enter, Some("ShowcaseCustomEditor")),
                plainui::gpui::KeyBinding::new("ctrl-z", Undo, Some("ShowcaseCustomEditor")),
                plainui::gpui::KeyBinding::new("ctrl-shift-z", Redo, Some("ShowcaseCustomEditor")),
                plainui::gpui::KeyBinding::new("ctrl-c", Copy, Some("ShowcaseCustomEditor")),
                plainui::gpui::KeyBinding::new("ctrl-x", Cut, Some("ShowcaseCustomEditor")),
                plainui::gpui::KeyBinding::new("ctrl-v", Paste, Some("ShowcaseCustomEditor")),
            ]);
        }
        let search_input = cx.new(|cx| TextInputState::new(cx).placeholder("Search components…"));
        let name_input = cx.new(|cx| TextInputState::new(cx).placeholder("Type something…"));
        let icon_search_input =
            cx.new(|cx| TextInputState::new(cx).placeholder("Search icons by name…"));
        let password_input = cx.new(|cx| {
            TextInputState::new(cx)
                .password(true)
                .placeholder("Password")
        });
        let readonly_input = cx.new(|cx| {
            TextInputState::new(cx)
                .initial_value("Read-only value")
                .readonly(true)
        });
        let disabled_input = cx.new(|cx| {
            TextInputState::new(cx)
                .initial_value("Disabled")
                .disabled(true)
        });
        let textarea_input = cx.new(|cx| {
            TextInputState::multiline(cx, 4)
                .initial_value("Multi-line text.\nPress Enter for a new line, drag to select, Ctrl/Cmd+Z to undo.")
                .placeholder("Write something…")
        });
        let number_weak = Self::weak(cx);
        let number_input = cx.new(|cx| {
            NumberInputState::new(cx, 0.0, 100.0, 25.0)
                .step(5.0)
                .placeholder("0–100")
                .on_change(move |value, _window, app| {
                    let _ = number_weak.update(app, |this, cx| {
                        this.last_event = format!("NumberInput: {value}");
                        cx.notify();
                    });
                })
        });
        let counter_signal = Signal::new(0i32);
        let doubled_signal = counter_signal.derive(|n| *n * 2);
        let persist_store = std::rc::Rc::new(MemoryStore::new());
        let _counter_binding = Some(persist_signal(
            &counter_signal,
            persist_store.clone(),
            "demo.counter",
            cx,
            |value: &i32| value.to_string(),
            |raw: &str| raw.parse::<i32>().ok(),
        ));
        let translator = {
            let table = StringTable::new(Locale::language_only("en"));
            table.extend(
                &Locale::language_only("en"),
                [
                    ("hello", "Hello"),
                    ("welcome", "Welcome, {name}!"),
                    ("items_one", "{count} item"),
                    ("items_other", "{count} items"),
                ],
            );
            table.extend(
                &Locale::language_only("tr"),
                [
                    ("hello", "Merhaba"),
                    ("welcome", "Hoş geldin, {name}!"),
                    ("items_one", "{count} öğe"),
                    ("items_other", "{count} öğe"),
                ],
            );
            table.extend(
                &Locale::language_only("de"),
                [
                    ("hello", "Hallo"),
                    ("welcome", "Willkommen, {name}!"),
                    ("items_one", "{count} Element"),
                    ("items_other", "{count} Elemente"),
                ],
            );
            Translator::new_default(table)
        };
        let router = Router::new("/");
        let admin_allowed = std::rc::Rc::new(std::cell::Cell::new(false));
        {
            let allowed = admin_allowed.clone();
            router.add_guard(move |_from, to| to != "/admin" || allowed.get());
        }
        let _router_binding = Some(persist_router(
            &router,
            persist_store.clone(),
            "demo.route",
            cx,
        ));
        let form_name =
            FormField::new("name", String::new()).validator("required", required_validator());
        let form_age =
            FormField::new("age", 0.0f32).validator("range", range_validator(0.0, 150.0));
        let form = Form::new().add(form_name.clone()).add(form_age.clone());
        let form_name_input = cx.new(|cx| {
            TextInputState::new(cx)
                .placeholder("Your name")
                .on_change(form_name.text_on_change())
        });
        let form_age_input = cx.new(|cx| {
            TextInputState::new(cx)
                .placeholder("Age")
                .on_change(form_age.text_on_change())
        });
        let form_name_binding = Some(form_name.bind_text_input(&form_name_input, cx));
        let form_age_binding = Some(form_age.bind_text_input(&form_age_input, cx));
        let command_search_input =
            cx.new(|cx| TextInputState::new(cx).placeholder("Filter commands…"));
        {
            let cmd_weak = Self::weak(cx);
            let cmd_counter = counter_signal.clone();
            register_command(
                Command::new("demo.increment", "Increment counter")
                    .category("Demo")
                    .keybinding("ctrl-i"),
                move |_window, app| {
                    cmd_counter.set(cmd_counter.get() + 1, app);
                    let _ = cmd_weak.update(app, |this, cx| {
                        this.last_event = "Command demo.increment".to_string();
                        cx.notify();
                    });
                },
            );
            let cmd_weak = Self::weak(cx);
            let cmd_counter = counter_signal.clone();
            register_command(
                Command::new("demo.decrement", "Decrement counter")
                    .category("Demo")
                    .keybinding("ctrl-d"),
                move |_window, app| {
                    cmd_counter.set(cmd_counter.get() - 1, app);
                    let _ = cmd_weak.update(app, |this, cx| {
                        this.last_event = "Command demo.decrement".to_string();
                        cx.notify();
                    });
                },
            );
            let cmd_weak = Self::weak(cx);
            let cmd_counter = counter_signal.clone();
            register_command(
                Command::new("demo.reset", "Reset counter")
                    .category("Demo")
                    .keybinding("ctrl-0"),
                move |_window, app| {
                    cmd_counter.set(0, app);
                    let _ = cmd_weak.update(app, |this, cx| {
                        this.last_event = "Command demo.reset".to_string();
                        cx.notify();
                    });
                },
            );
            register_command(
                Command::new("demo.disabled", "Always disabled")
                    .category("Demo")
                    .enabled(false),
                |_window, _cx| {},
            );
            install_global_listener(cx);
            let _skipped = global_registry().bind_keys(cx);
        }
        let dnd_session = DragSession::<String>::new();
        let _dnd_binding = Some(dnd_session.hover.bind_view(Self::weak(cx)));
        let dnd_basket: std::rc::Rc<std::cell::RefCell<Vec<String>>> =
            std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let dnd_favorites: std::rc::Rc<std::cell::RefCell<Vec<String>>> =
            std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let slot_leading = cx.new(|_| IconGlyphView {
            icon: plainui::icons::IconKind::Search,
        });
        let slot_trailing = cx.new(|_| IconGlyphView {
            icon: plainui::icons::IconKind::X,
        });
        let slot_input = cx.new(|cx| {
            TextInputState::new(cx)
                .placeholder("Search with slots…")
                .leading(slot_leading.clone())
                .trailing(slot_trailing.clone())
        });
        let selectable_para = cx.new(|cx| {
            SelectableTextState::new(
                cx,
                "This paragraph is selectable: drag across it, double-click a word, then copy with Ctrl/Cmd+C. Plain labels stay unselectable unless backed by this entity.",
            )

        });
        for entity in [
            &search_input,
            &name_input,
            &password_input,
            &textarea_input,
            &slot_input,
            &icon_search_input,
        ] {
            cx.observe(entity, |_this, _entity, cx| cx.notify())
                .detach();
        }
        // Optional deep link for testing/screenshots:
        // PLAINUI_SHOWCASE_PAGE=<label> (case-insensitive, e.g. "Input").
        let initial_page = std::env::var("PLAINUI_SHOWCASE_PAGE")
            .ok()
            .and_then(|name| {
                Page::GUIDE
                    .iter()
                    .chain(Page::FOUNDATION.iter())
                    .chain(Page::COMPONENTS.iter())
                    .find(|page| page.label().eq_ignore_ascii_case(name.trim()))
                    .copied()
            })
            .unwrap_or(Page::Button);
        Showcase {
            page: initial_page,
            theme,
            search_input,
            name_input,
            password_input,
            readonly_input,
            disabled_input,
            textarea_input,
            slot_input,
            slot_leading,
            slot_trailing,
            selectable_para,
            clicks: 0,
            last_event: String::new(),
            agree: CheckboxState::new(false),
            updates_handle: CheckboxHandle::new(true),
            radio_value: "a",
            switch_handle: SwitchHandle::new(true),
            slider_value: 40.0,
            slider_snapped: 60.0,
            select_value: Some("pear"),
            select_open: false,
            select_highlight: 1,
            tabs_selected: 0,
            progress_percent: 72.0,
            toggle_on: true,
            split_open: false,
            password_open: false,
            nav_scroll: ScrollHandle::new(),
            content_scroll: ScrollHandle::new(),
            toggle_focus: cx.focus_handle(),
            switch_focus: cx.focus_handle(),
            tabs_focus: cx.focus_handle(),
            select_focus: cx.focus_handle(),
            slider_focus: cx.focus_handle(),
            checkbox_focus: cx.focus_handle(),
            split_focus: cx.focus_handle(),
            tooltip_focus: cx.focus_handle(),
            slider_handle: SliderHandle::new(35.0),
            accordion_handle: AccordionHandle::new(),
            listbox_handle: ListBoxHandle::new(),
            listbox_multi_handle: ListBoxHandle::new(),
            listbox_focus: cx.focus_handle(),
            number_input,
            virtual_scroll: plainui::gpui::UniformListScrollHandle::new(),
            variable_state: variable_list_state(200, gpui::ListAlignment::Top, 60.0),
            grid_scroll: plainui::gpui::UniformListScrollHandle::new(),
            grid_rows: vec![
                vec!["Alice".into(), "Engineer".into(), "92".into()],
                vec!["Bob".into(), "Designer".into(), "78".into()],
                vec!["Carol".into(), "Engineer".into(), "88".into()],
                vec!["Dan".into(), "Manager".into(), "64".into()],
                vec!["Erin".into(), "Designer".into(), "95".into()],
                vec!["Frank".into(), "Engineer".into(), "71".into()],
            ],
            grid_sort: None,
            grid_selected: None,
            grid_focus: cx.focus_handle(),
            dnd_session,
            dnd_basket,
            dnd_favorites,
            _dnd_binding,
            counter_signal,
            doubled_signal,
            translator,
            window_id_cached: None,
            recipe_color_h: SliderHandle::new(210.0),
            recipe_color_s: SliderHandle::new(0.6),
            recipe_color_l: SliderHandle::new(0.55),
            recipe_grad_angle: SliderHandle::new(35.0),
            recipe_grad_mid: SliderHandle::new(0.5),
            recipe_glass_blur: SliderHandle::new(18.0),
            recipe_glass_refr: SliderHandle::new(4.0),
            recipe_glass_thick: SliderHandle::new(8.0),
            recipe_glass_chroma: SliderHandle::new(0.4),
            recipe_glass_fres: SliderHandle::new(0.35),
            recipe_ease_x1: SliderHandle::new(0.25),
            recipe_ease_y1: SliderHandle::new(0.1),
            recipe_ease_x2: SliderHandle::new(0.25),
            recipe_ease_y2: SliderHandle::new(1.0),
            recipe_shadow_off: SliderHandle::new(8.0),
            recipe_shadow_blur: SliderHandle::new(24.0),
            recipe_shadow_spread: SliderHandle::new(0.0),
            recipe_shadow_opacity: SliderHandle::new(0.25),
            recipe_theme_hue: SliderHandle::new(210.0),
            recipe_theme_radius: SliderHandle::new(1.0),
            recipe_theme_density: std::rc::Rc::new(std::cell::Cell::new(
                plainui::tokens::Density::Comfortable,
            )),
            router,
            admin_allowed,
            persist_store,
            _router_binding,
            _counter_binding,
            form,
            form_name,
            form_age,
            form_name_input,
            form_age_input,
            command_search_input,
            _form_name_binding: form_name_binding,
            _form_age_binding: form_age_binding,
            collapsible_handle: CollapsibleHandle::new(false),
            motion_visible: true,
            motion_handle: AnimationHandle::new(),
            motion_focus: cx.focus_handle(),
            transition_active: false,
            dialog_open: false,
            alert_open: false,
            drawer_open: false,
            icon_search_input,
            icon_pack: IconPack::Lucide,
            icon_style_index: 0,
            icon_size: 24.0,
            icon_page: 0,
            icon_color_index: 0,
            icon_stroke: 1.5,
            custom_toggle: ToggleBehavior::uncontrolled(TriState::Unchecked),
            custom_editor: cx.new(CustomEditor::new),
            preset_toggle: BehaviorPreset {
                kind: Some("toggle"),
                checked: Some(TriState::Unchecked),
                allow_indeterminate: Some(true),
                ..BehaviorPreset::new()
            }
            .toggle_behavior(),
            selection_behavior: SelectionBehavior::new(3).required(true),
            expandable_behavior: ExpandableBehavior::new(),
            range_behavior: RangeBehavior::new(0.0, 100.0, 40.0).with_step(5.0),
        }
    }

    /// Apply a new theme everywhere (showcase + demo input entities).
    pub(crate) fn apply_theme(&mut self, theme: &Theme, cx: &mut Context<Self>) {
        self.theme = theme.clone();
        plainui::theme::set_global_theme(theme.clone());
        self.clicks += 1;
        self.last_event = format!("Theme: {} ({:?})", theme.name, theme.mode);
        for input in [
            &self.search_input,
            &self.name_input,
            &self.password_input,
            &self.readonly_input,
            &self.disabled_input,
            &self.textarea_input,
        ] {
            input.update(cx, |state, cx| state.set_theme(theme.clone(), cx));
        }
        self.selectable_para
            .update(cx, |state, cx| state.set_theme(theme.clone(), cx));
        cx.notify();
    }

    /// Weak handle for constructing handlers that update this view.
    pub(crate) fn weak(cx: &Context<Self>) -> WeakEntity<Self> {
        cx.entity().downgrade()
    }

    /// Click handler that counts clicks and records `message`.
    pub(crate) fn click_log(
        cx: &Context<Self>,
        message: &'static str,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        let weak = Self::weak(cx);
        move |_event, _window, app| {
            let _ = weak.update(app, |this, cx| {
                this.clicks += 1;
                this.last_event = message.to_string();
                cx.notify();
            });
        }
    }

    pub(crate) fn page_header(&self, page: Page) -> Div {
        let theme = &self.theme;
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(1.5))
            .child(
                div()
                    .typography_token(
                        &theme.tokens,
                        TextSize::TwoXl,
                        Weight::SemiBold,
                        LineHeight::Snug,
                    )
                    .text_theme(theme, SemanticColor::Foreground)
                    .child(page.label()),
            )
            .child(
                div()
                    .typography_token(
                        &theme.tokens,
                        TextSize::Base,
                        Weight::Normal,
                        LineHeight::Normal,
                    )
                    .text_theme(theme, SemanticColor::MutedForeground)
                    .child(page.description()),
            )
    }

    pub(crate) fn section(&self, title: &str, body: impl IntoElement) -> Div {
        let theme = &self.theme;
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(3.0))
            .child(
                div()
                    .typography_token(
                        &theme.tokens,
                        TextSize::Lg,
                        Weight::SemiBold,
                        LineHeight::Snug,
                    )
                    .text_theme(theme, SemanticColor::Foreground)
                    .child(title.to_string()),
            )
            .child(body)
    }

    pub(crate) fn preview(&self, body: impl IntoElement) -> Div {
        let theme = &self.theme;
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(4.0))
            .p(theme.tokens.spacing(5.0))
            .rounded_token(&theme.tokens, plainui::tokens::Radius::Lg)
            .border_1()
            .border_theme(theme, SemanticColor::Border)
            .bg(theme.colors.get(SemanticColor::Surface))
            .child(body)
    }

    pub(crate) fn event_line(&self) -> Div {
        let theme = &self.theme;
        let text = if self.last_event.is_empty() {
            "Interact with a component — events are logged here.".to_string()
        } else {
            format!("{} ({} clicks so far)", self.last_event, self.clicks)
        };
        div()
            .typography_token(
                &theme.tokens,
                TextSize::Sm,
                Weight::Normal,
                LineHeight::Snug,
            )
            .text_theme(theme, SemanticColor::MutedForeground)
            .child(text)
    }

    fn nav_item(&self, cx: &mut Context<Self>, page: Page) -> Stateful<Div> {
        let theme = self.theme.clone();
        let active = self.page == page;
        let weak = Self::weak(cx);
        let scroll = self.content_scroll.clone();
        let label = page.label();
        div()
            .id((label, 0_usize))
            .flex()
            .items_center()
            .px(theme.tokens.spacing(2.5))
            .py(theme.tokens.spacing(1.5))
            .rounded_token(&theme.tokens, plainui::tokens::Radius::Sm)
            .cursor(CursorStyle::PointingHand)
            .when(active, |item| {
                item.bg(Hsla {
                    a: 0.14,
                    ..theme.colors.primary
                })
            })
            .hover(|style| style.bg(theme.colors.get(SemanticColor::Muted)))
            .child(
                div()
                    .typography_token(
                        &theme.tokens,
                        TextSize::Sm,
                        if active {
                            Weight::SemiBold
                        } else {
                            Weight::Normal
                        },
                        LineHeight::Snug,
                    )
                    .text_theme(
                        &theme,
                        if active {
                            SemanticColor::Primary
                        } else {
                            SemanticColor::MutedForeground
                        },
                    )
                    .child(label),
            )
            .on_click(move |_event: &ClickEvent, _window, app| {
                let _ = weak.update(app, |this, cx| {
                    this.page = page;
                    scroll.set_offset(point(px(0.0), px(0.0)));
                    cx.notify();
                });
            })
    }

    fn sidebar(&mut self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let query = self.search_input.read(cx).value().to_lowercase();
        let matches = |page: Page| query.is_empty() || page.label().to_lowercase().contains(&query);
        let mut nav = div().flex().flex_col().gap(theme.tokens.spacing(0.5));
        for (caption, pages) in [
            ("Guide", Page::GUIDE.to_vec()),
            ("Foundation", Page::FOUNDATION.to_vec()),
            ("Components", Page::COMPONENTS.to_vec()),
            ("Overlays & Accessibility", Page::OVERLAYS.to_vec()),
        ] {
            let visible: Vec<Page> = pages.into_iter().filter(|page| matches(*page)).collect();
            if visible.is_empty() {
                continue;
            }
            nav = nav.child(
                div()
                    .px(theme.tokens.spacing(2.5))
                    .pt(theme
                        .tokens
                        .spacing(if caption == "Guide" || caption == "Foundation" {
                            1.0
                        } else {
                            5.0
                        }))
                    .pb(theme.tokens.spacing(1.5))
                    .typography_token(
                        &theme.tokens,
                        TextSize::Xs,
                        Weight::SemiBold,
                        LineHeight::Snug,
                    )
                    .text_theme(&theme, SemanticColor::MutedForeground)
                    .child(caption.to_uppercase()),
            );
            for page in visible {
                nav = nav.child(self.nav_item(cx, page));
            }
        }
        div()
            .w(px(264.0))
            .h_full()
            .flex()
            .flex_col()
            .border_r_1()
            .border_theme(&theme, SemanticColor::Border)
            .bg(theme.colors.get(SemanticColor::Surface))
            .child(
                div()
                    .p(theme.tokens.spacing(3.0))
                    .child(self.search_input.clone()),
            )
            .child(
                div()
                    .id("showcase-nav-scroll")
                    .flex_1()
                    .overflow_y_scroll()
                    .track_scroll(&self.nav_scroll.clone())
                    .px(theme.tokens.spacing(2.0))
                    .pb(theme.tokens.spacing(4.0))
                    .child(nav),
            )
    }

    #[allow(clippy::too_many_lines)] // header assembly in one pass
    fn header(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let mode = theme.mode;
        let density = theme.tokens.density;
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(theme.tokens.spacing(4.0))
            .px(theme.tokens.spacing(5.0))
            .py(theme.tokens.spacing(3.0))
            .border_b_1()
            .border_theme(theme, SemanticColor::Border)
            .bg(theme.colors.get(SemanticColor::Surface))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_baseline()
                    .gap(theme.tokens.spacing(2.5))
                    .child(
                        div()
                            .typography_token(
                                &theme.tokens,
                                TextSize::Lg,
                                Weight::SemiBold,
                                LineHeight::Snug,
                            )
                            .text_theme(theme, SemanticColor::Foreground)
                            .child("PlainUI"),
                    )
                    .child(
                        div()
                            .typography_token(
                                &theme.tokens,
                                TextSize::Sm,
                                Weight::Normal,
                                LineHeight::Snug,
                            )
                            .text_theme(theme, SemanticColor::MutedForeground)
                            .child(format!(
                                "v{} · Design System Showcase",
                                env!("CARGO_PKG_VERSION")
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(theme.tokens.spacing(2.0))
                    .child(
                        Button::with_id("showcase-theme-light", "Light")
                            .size(ButtonSize::Sm)
                            .variant(if mode == ThemeMode::Light {
                                ButtonVariant::Solid
                            } else {
                                ButtonVariant::Ghost
                            })
                            .on_click({
                                let weak = Self::weak(cx);
                                move |_event, _window, app| {
                                    let _ = weak.update(app, |this, cx| {
                                        let next = Theme::light().with_density(density);
                                        this.apply_theme(&next, cx);
                                    });
                                }
                            }),
                    )
                    .child(
                        Button::with_id("showcase-theme-dark", "Dark")
                            .size(ButtonSize::Sm)
                            .variant(if mode == ThemeMode::Dark {
                                ButtonVariant::Solid
                            } else {
                                ButtonVariant::Ghost
                            })
                            .on_click({
                                let weak = Self::weak(cx);
                                move |_event, _window, app| {
                                    let _ = weak.update(app, |this, cx| {
                                        let next = Theme::dark().with_density(density);
                                        this.apply_theme(&next, cx);
                                    });
                                }
                            }),
                    )
                    .child(
                        Button::with_id("showcase-theme-system", "System")
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Ghost)
                            .on_click({
                                let weak = Self::weak(cx);
                                move |_event, _window, app| {
                                    let _ = weak.update(app, |this, cx| {
                                        let next = Theme::system(cx).with_density(density);
                                        this.apply_theme(&next, cx);
                                    });
                                }
                            }),
                    ),
            )
    }

    fn page_content(&mut self, cx: &mut Context<Self>) -> Div {
        match self.page {
            Page::GettingStarted => self.getting_started_page(),
            Page::Configuration => self.configuration_page(cx),
            Page::Styling => self.styling_page(),
            Page::Layout => self.layout_page(),
            Page::Responsive => self.responsive_page(),
            Page::Icons => self.icons_page(cx),
            Page::Interaction => self.interaction_page(cx),
            Page::Utilities => self.utilities_page(cx),
            Page::Compositions => self.compositions_page(cx),
            Page::Reactive => self.reactive_page(cx),
            Page::Command => self.command_page(cx),
            Page::Routing => self.routing_page(cx),
            Page::Shell => self.shell_page(cx),
            Page::Assets => self.assets_page(cx),
            Page::DevTools => self.devtools_page(cx),
            Page::DesignSystems => self.design_systems_page(cx),
            Page::Recipes => self.recipes_page(cx),
            Page::GpuPlayground => self.gpu_playground_page(),
            Page::Glass => self.glass_page(),
            Page::Colors => self.colors_page(cx),
            Page::SemanticColors => self.semantic_page(),
            Page::Typography => self.typography_page(),
            Page::Spacing => self.spacing_page(),
            Page::Radius => self.radius_page(),
            Page::Shadows => self.shadows_page(),
            Page::Themes => self.themes_page(cx),
            Page::Tokens => self.tokens_page(cx),
            Page::Motion => self.motion_page(cx),
            Page::Effects => self.effects_page(),
            Page::Connected => self.connected_page(cx),
            Page::NativeRendering => self.native_rendering_page(cx),
            Page::Button => self.button_page(cx),
            Page::IconButton => self.icon_button_page(cx),
            Page::ButtonGroup => self.button_group_page(cx),
            Page::SplitButton => self.split_button_page(cx),
            Page::ToggleButton => self.toggle_button_page(cx),
            Page::Input => self.input_page(cx),
            Page::Textarea => self.textarea_page(cx),
            Page::Label => self.label_page(cx),
            Page::Checkbox => self.checkbox_page(cx),
            Page::Radio => self.radio_page(cx),
            Page::Switch => self.switch_page(cx),
            Page::Slider => self.slider_page(cx),
            Page::Select => self.select_page(cx),
            Page::Badge => self.badge_page(),
            Page::Avatar => self.avatar_page(),
            Page::Card => self.card_page(cx),
            Page::Separator => self.separator_page(),
            Page::Progress => self.progress_page(cx),
            Page::Spinner => self.spinner_page(),
            Page::Skeleton => self.skeleton_page(),
            Page::Tabs => self.tabs_page(cx),
            Page::Tooltip => self.tooltip_page(),
            Page::ScrollArea => self.scroll_area_page(),
            Page::Accordion => self.accordion_page(cx),
            Page::ListBox => self.listbox_page(cx),
            Page::NumberInput => self.number_input_page(cx),
            Page::DragDrop => self.dragdrop_page(cx),
            Page::Virtualization => self.virtualization_page(cx),
            Page::Charts => self.charts_page(cx),
            Page::TextContent => self.textcontent_page(cx),
            Page::Canvas => self.canvas_page(cx),
            Page::Accessibility => self.accessibility_page(cx),
            Page::Overlays => self.overlays_page(cx),
        }
    }
}

impl Render for Showcase {
    #[allow(clippy::too_many_lines)] // shell assembly in one pass
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.window_id_cached = Some(window.window_handle().window_id());
        let theme = self.theme.clone();
        // Keep the search/demos' themes in sync with the showcase theme
        // without recreating entities: inputs read their stored theme,
        // so theme switching re-renders via the fields below (search
        // input) and each page passes `theme` explicitly to components.
        // The search input entity was created with the light theme; its
        // border/background follow its own stored theme — acceptable
        // for the search field, and visibly consistent enough.
        let _ = &theme;
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme.colors.get(SemanticColor::Background))
            .child(self.header(cx))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_row()
                    .child(self.sidebar(cx))
                    .child(
                        div()
                            .id("showcase-content-scroll")
                            .flex_1()
                            .min_w_0()
                            .overflow_y_scroll()
                            .track_scroll(&self.content_scroll.clone())
                            .child(
                                div()
                                    .w_full()
                                    .max_w(px(1040.0))
                                    .mx_auto()
                                    .p(theme.tokens.spacing(8.0))
                                    .flex()
                                    .flex_col()
                                    .gap(theme.tokens.spacing(8.0))
                                    .child(self.page_header(self.page))
                                    .child(self.page_content(cx)),
                            ),
                    ),
            )
    }
}

fn main() {
    Application::new()
        .with_assets(plainui::icons::PlainUiAssets::new())
        .run(|cx: &mut App| {
            // Demo presets for the Motion/Effects pages (merged
            // over plainui.toml discovery; same names as the
            // example [animations.*]/[effects.*] tables).
            let demo_overrides = plainui::config::PlainUIConfig::default()
                .animation_preset(
                    "demo-enter",
                    AnimationConfig::new()
                        .duration(500)
                        .translate_y(-8.0)
                        .fill_forwards(),
                )
                .effect_preset(
                    "demo-glow",
                    EffectConfig::glow(StyleColor::Custom(
                        Theme::light().colors.get(SemanticColor::Primary),
                    )),
                );
            if let Err(error) = plainui::config::PlainUI::builder()
                .overrides(demo_overrides)
                .init()
            {
                eprintln!("PlainUI configuration: {error}");
            }
            plainui::components::bind_text_input_keys(cx);
            let bounds = Bounds::centered(None, size(px(1280.0), px(840.0)), cx);
            let result = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("PlainUI Showcase".into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                |_window, cx| cx.new(Showcase::new),
            );
            match result {
                Ok(_) => cx.activate(true),
                Err(error) => {
                    eprintln!("failed to open PlainUI Showcase window: {error}");
                    std::process::exit(1);
                }
            }
        });
}

pub(crate) fn glyph(theme: &Theme, text: &str, size: plainui::tokens::IconSize) -> Div {
    let _ = theme;
    div()
        .text_size(px(match size {
            plainui::tokens::IconSize::Xs => 12.0,
            plainui::tokens::IconSize::Sm => 14.0,
            plainui::tokens::IconSize::Md => 16.0,
            plainui::tokens::IconSize::Lg => 20.0,
            plainui::tokens::IconSize::Xl => 24.0,
        }))
        .child(text.to_string())
}
