//! Canonical reading order and compiler-checked usage examples.

use crate::app::Page;
use plainui::prelude::*;

pub(crate) struct Example {
    pub code: &'static str,
    pub methods: &'static str,
    pub note: &'static str,
}

pub(crate) type Group = (&'static str, &'static [Page]);

// The exhaustive match catches omissions, and duplicate entries are
// unreachable patterns. Derive the flat list used by the existing gallery
// tooling from the same groups that the directory and sidebar render.
macro_rules! catalog {
    (Guide [$($guide:ident),+], Foundation [$($base:ident),+],
     $($name:literal [$($page:ident),+]),+ $(,)?) => {
        pub(crate) const COMPONENT_GROUPS: &[Group] = &[
            $(($name, &[$(Page::$page),+])),+
        ];

        impl Page {
            pub const GUIDE: &[Page] = &[$(Page::$guide),+];
            pub const FOUNDATION: &[Page] = &[$(Page::$base),+];
            pub const COMPONENTS: &[Page] = &[$($(Page::$page),+),+];

            pub const fn category(self) -> &'static str {
                match self {
                    Self::ComponentsOverview => "Overview",
                    $(Self::$guide)|+ => "Guide",
                    $(Self::$base)|+ => "Foundation",
                    $($(Self::$page)|+ => $name,)+
                }
            }
        }
    };
}

catalog! {
    Guide [
        GettingStarted, Configuration, Styling, Layout, Responsive, Icons, Interaction,
        Utilities, Compositions, Reactive, Command, Routing, Shell, Assets, DevTools,
        DesignSystems, Recipes
    ],
    Foundation [
        Colors, SemanticColors, Typography, Spacing, Radius, Shadows, Themes, Tokens,
        Motion, Effects, Connected, NativeRendering, GpuPlayground, Glass, Accessibility
    ],
    "Actions" [
        Button, IconButton, ButtonGroup, SplitButton, ToggleButton
    ],
    "Inputs" [
        Input, Field, FieldGroup, SearchField, TagsInput, PinInput, OtpInput, FileInput, Dropzone,
        EditableText, HotkeyInput, PasswordInput, MaskedInput, InputGroup, Textarea,
        Checkbox, Radio, RadioGroup, Switch, Slider, RangeSlider, NumberInput, Rating
    ],
    "Selection" [
        Select, MultiSelect, Combobox, Autocomplete, ListBox, SegmentedControl,
        ToggleGroup, TreeSelect, TransferList
    ],
    "Date & Time" [
        Calendar, DatePicker, DateRangePicker, TimePicker
    ],
    "Navigation" [
        Accordion, Collapsible, Breadcrumb, Pagination, Tabs, Stepper, NavigationMenu, CommandPalette
    ],
    "Display" [
        Label, Avatar, AvatarGroup, Badge, Card, SettingsSurface, Chip, Kbd, Separator, Timeline,
        TypographyText, SelectableText, RichText, TextLink, CodeBlock, Callout, TextContent,
        AspectRatio, Carousel, ImagePage, Canvas
    ],
    "Feedback" [
        Alert, Banner, EmptyState, Progress, CircularProgress, Spinner, Skeleton,
        ToastPage, LoadingOverlay
    ],
    "Overlays" [
        Tooltip, HoverCard, Popover, DropdownMenu, ContextMenu, DialogPage, AlertDialog,
        DrawerPage, SheetPage, Overlays
    ],
    "Data" [
        Virtualization, VirtualList, DataTablePage, TablePage, DataGridPage, ListViewPage, TreeViewPage,
        TreeGridPage, PropertyGridPage, KanbanPage, Charts, Sparkline
    ],
    "Application" [
        ScrollArea, Scrollbar, ResizablePanel, SplitPanel, MultiSplitPanel, DockablePanelPage,
        SidebarPage, Toolbar, StatusBar, TitleBar, MenuBarPage, FileExplorerPage, DragDrop
    ],
    "Color" [
        ColorPickerPage, ColorInputPage, ColorPalettePage, ColorSwatchPage
    ],
}

pub(crate) fn groups() -> impl Iterator<Item = Group> {
    [
        ("Overview", &[Page::ComponentsOverview][..]),
        ("Guide", Page::GUIDE),
        ("Foundation", Page::FOUNDATION),
    ]
    .into_iter()
    .chain(COMPONENT_GROUPS.iter().copied())
}

// Stringify exactly the expression Rust checks. The closures are never
// called, so documenting an action cannot perform it or create entities.
macro_rules! example {
    ($methods:literal, $note:literal, $expr:expr $(,)?) => {{
        let _ = || $expr;
        Example {
            code: stringify!($expr),
            methods: $methods,
            note: $note,
        }
    }};
    ($methods:literal, $note:literal, @ $cx:ident => $expr:expr $(,)?) => {{
        let _ = |$cx: &mut gpui::App| {
            use gpui::AppContext as _;
            $expr
        };
        Example {
            code: concat!("use gpui::AppContext as _;\n\n", stringify!($expr)),
            methods: $methods,
            note: $note,
        }
    }};
}

impl Page {
    pub(crate) fn all() -> impl DoubleEndedIterator<Item = Page> {
        std::iter::once(Self::ComponentsOverview)
            .chain(Self::GUIDE.iter().copied())
            .chain(Self::FOUNDATION.iter().copied())
            .chain(Self::COMPONENTS.iter().copied())
    }

    pub(crate) fn neighbors(self) -> (Option<Page>, Option<Page>) {
        let mut pages = Self::all();
        let previous = pages.by_ref().take_while(|&page| page != self).last();
        (previous, pages.next())
    }

    #[allow(clippy::too_many_lines)] // One exhaustive entry per page.
    pub(crate) fn example(self) -> Example {
        // Snippet expressions name the ambient `theme` (the host app's
        // current theme, published via set_global_theme) rather than
        // freezing a light/dark preset into the taught code. Bound
        // here at fn scope (not inside the macro) so the spliced
        // expressions can resolve it.
        #[allow(unused_variables)]
        let theme = plainui::theme::global_theme().unwrap_or_default();
        match self {
            // Overview
            Self::ComponentsOverview => example!(
                "title · child",
                "Give each card a title and place any PlainUI element in its body.",
                Card::new().title("Components").child(Badge::new("Docs")),
            ),
            Self::FieldGroup => example!(
                "title · description · child",
                "Wrap individual fields to share context across a form.",
                @ cx => FieldGroup::new().title("Profile").child(Field::new("Email").control(cx.new(TextInputState::new))),
            ),
            Self::RadioGroup => example!(
                "option · on_change",
                "Each option has an ID, a value and a visible label.",
                RadioGroup::new("inbox")
                    .option("mail", "inbox", "Inbox")
                    .option("all", "all", "All mail"),
            ),
            Self::Collapsible => example!(
                "uncontrolled · child · on_toggle",
                "Retain the handle to keep the expanded state across renders.",
                Collapsible::uncontrolled("details", "Details", CollapsibleHandle::new(false))
                    .child(Label::new("Free shipping")),
            ),
            Self::SelectableText => example!(
                "SelectableTextState::new",
                "Retain the entity so selection survives view updates.",
                @ cx => cx.new(|cx| SelectableTextState::new(cx, "Select this text")),
            ),
            Self::TypographyText => example!(
                "variant · size · weight",
                "Use a variant for defaults and override individual properties as needed.",
                Typography::new("Documentation").variant(TypographyVariant::Heading),
            ),
            Self::CodeBlock => example!(
                "language · show_line_numbers · on_copy",
                "The built-in copy button writes the original source to the clipboard.",
                CodeBlock::new("sample", "let n = 42;")
                    .language("rust")
                    .show_line_numbers(true),
            ),
            Self::TextLink => example!(
                "new · on_click",
                "Provide an ID and handle activation through the link callback.",
                TextLink::new("docs", "View docs").on_click(|_, cx| {
                    let _ = notify_toast(cx, ToastData::info("Link activated"));
                }),
            ),
            Self::Callout => example!(
                "new · title · child",
                "Choose a semantic variant and supply the body as an element.",
                Callout::new(CalloutVariant::Info)
                    .title("Tip")
                    .child(Label::new("Press Ctrl+K to search.")),
            ),
            Self::Scrollbar => example!(
                "vertical · visibility · thickness",
                "Share the scroll handle with the viewport that the scrollbar controls.",
                {
                    let handle = gpui::ScrollHandle::new();
                    Scrollbar::vertical("side", handle).visibility(ScrollbarVisibility::Always)
                },
            ),
            Self::VirtualList => example!(
                "new · item · scroll_handle",
                "Match the height of each rendered row to the declared row height.",
                VirtualList::new("rows", 1000, 32.0).item(|i, _, _| {
                    gpui::IntoElement::into_any_element(Label::new(format!("Row {i}")))
                }),
            ),
            Self::RichText => example!(
                "span · push · span_styled",
                "Build a single paragraph from text and styled spans.",
                RichText::new()
                    .span("Learn ")
                    .push(TextSpan::strong("PlainUI")),
            ),
            // Guide
            Self::GettingStarted => example!(
                "new · tooltip",
                "Import the prelude, then add the button to your view.",
                Button::new("Save").tooltip("Save changes"),
            ),
            Self::Configuration => example!(
                "builder · init",
                "Initialize once at startup and handle configuration errors.",
                PlainUI::builder().init(),
            ),
            Self::Styling => example!(
                "style · rounded",
                "Compose a reusable Style and pass it to the control.",
                Button::new("Save").style(Style::new().rounded(8.0)),
            ),
            Self::Layout => example!(
                "row · gap · child",
                "Choose an axis and set spacing between children.",
                Flex::new().row().gap(12.0).child(Button::new("Save")),
            ),
            Self::Responsive => example!(
                "column · responsive",
                "Start with a column and switch to a row at the medium breakpoint.",
                Flex::new().column().responsive(
                    ResponsiveCondition::breakpoint("md"),
                    LayoutConfig::new().row()
                ),
            ),
            Self::Icons => example!(
                "Search · size",
                "Use a built-in icon with a size in pixels.",
                Icon::Search.size(18.0),
            ),
            Self::Interaction => example!(
                "on_click",
                "Handle activation with the event, window and app context.",
                Button::new("Save").on_click(|_, _, cx| {
                    let _ = notify_toast(cx, ToastData::success("Saved"));
                }),
            ),
            Self::Utilities => example!(
                "p · bg_semantic",
                "Use semantic roles to adapt the surface to theme changes.",
                Style::new().p(12.0).bg_semantic(SemanticColor::Muted),
            ),
            Self::Compositions => example!(
                "title · child",
                "Compose independent controls inside a shared surface.",
                Card::new()
                    .title("Updates")
                    .child(Switch::new("news", true)),
            ),
            Self::Reactive => example!(
                "Signal::new",
                "Keep the signal in view state so updates survive renders.",
                Signal::new(0_i32),
            ),
            Self::Command => example!(
                "new · keybinding",
                "Register the command with a handler before invoking it.",
                Command::new("file.save", "Save").keybinding("ctrl-s"),
            ),
            Self::Routing => example!(
                "Router::new",
                "Pass the initial path when constructing the router.",
                Router::new("/docs"),
            ),
            Self::Shell => example!(
                "PlatformInfo::current",
                "Check host capabilities before enabling platform actions.",
                PlatformInfo::current(),
            ),
            Self::Assets => example!(
                "language_only · new",
                "Set a fallback locale before adding translations.",
                StringTable::new(Locale::language_only("en")),
            ),
            Self::DevTools => example!(
                "new · theme",
                "Use a scoped theme to override the global appearance.",
                DiagnosticsPanel::new().theme(Theme::dark()),
            ),
            Self::DesignSystems => example!(
                "preset",
                "Choose the preset before applying local overrides.",
                DesignSystem::preset(DesignSystemKind::PlainModern),
            ),
            Self::Recipes => example!(
                "preset · with_accent",
                "Apply a custom accent to the base design system.",
                DesignSystem::preset(DesignSystemKind::PlainModern)
                    .with_accent(theme.colors.primary),
            ),
            // Foundation
            Self::Colors => example!(
                "bg_palette",
                "Select a named family and shade for a fixed background.",
                Style::new().bg_palette(Color::AZURE_600),
            ),
            Self::SemanticColors => example!(
                "colors.get",
                "Resolve a color by its role in the current theme.",
                theme.colors.get(SemanticColor::Foreground),
            ),
            Self::Typography => example!(
                "font_size",
                "Select a text size from the type scale.",
                theme.tokens.font_size(TextSize::Lg),
            ),
            Self::Spacing => example!(
                "spacing",
                "Convert spacing steps to density-aware pixels.",
                theme.tokens.spacing(4.0),
            ),
            Self::Radius => example!(
                "radius",
                "Resolve a named corner radius to pixels.",
                theme.tokens.radius(Radius::Md),
            ),
            Self::Shadows => example!(
                "elevated",
                "Let the theme supply elevation for the surface.",
                Card::new().elevated(true).title("Raised card"),
            ),
            Self::Themes => example!(
                "dark · with_density",
                "Choose a mode and adjust the spacing scale.",
                Theme::dark().with_density(plainui::tokens::Density::Compact),
            ),
            Self::Tokens => example!(
                "icon_size",
                "Use the same icon token across related controls.",
                theme.tokens.icon_size(IconSize::Md),
            ),
            Self::Motion => example!(
                "duration · translate_y",
                "Specify the duration in milliseconds and the displacement in pixels.",
                AnimationConfig::new().duration(350).translate_y(-8.0),
            ),
            Self::Effects => example!(
                "rounded",
                "Set the radius of the effect surface.",
                EffectConfig::new().rounded(12.0),
            ),
            Self::Connected => example!(
                "ButtonGroup::new",
                "Pass the buttons in visual order to join their borders.",
                ButtonGroup::new(vec![Button::new("Back"), Button::new("Next")]),
            ),
            Self::NativeRendering => example!(
                "RendererCapabilities::current",
                "Inspect the renderer before choosing an effect.",
                RendererCapabilities::current(),
            ),
            Self::GpuPlayground => example!(
                "blend_mode · isolate",
                "Limit blending to the isolated group.",
                EffectConfig::new()
                    .blend_mode(BlendMode::Multiply)
                    .isolate(true),
            ),
            Self::Glass => example!(
                "frosted · reduced_transparency",
                "Use the opaque fallback when transparency is reduced.",
                GlassMaterial::frosted().reduced_transparency(true),
            ),
            Self::Accessibility => example!(
                "accessible_label",
                "Supply a descriptive name for assistive technology.",
                Button::new("Save").accessible_label("Save document"),
            ),
            // Actions
            Self::Button => example!(
                "variant · size · on_click",
                "Choose a visual weight and size, then attach the activation handler.",
                Button::new("Save")
                    .variant(ButtonVariant::Solid)
                    .size(ButtonSize::Sm),
            ),
            Self::IconButton => example!(
                "new · label",
                "Pair the icon with an accessible name and a stable ID.",
                IconButton::new("search", Icon::Search).label("Search"),
            ),
            Self::ButtonGroup => example!(
                "ButtonGroup::new",
                "Pass a vector of related buttons in display order.",
                ButtonGroup::new(vec![Button::new("Cut"), Button::new("Copy")]),
            ),
            Self::SplitButton => example!(
                "SplitButton::new",
                "Pass the primary button and the current menu visibility.",
                SplitButton::new(Button::new("Save"), false),
            ),
            Self::ToggleButton => example!(
                "new · on_change",
                "The last argument is the selected state. Store changes in your view.",
                ToggleButton::new("bold", "Bold", true),
            ),
            // Inputs
            Self::Input => example!(
                "new · placeholder",
                "Create the input entity once and retain it across renders.",
                @ cx => cx.new(|cx| TextInputState::new(cx).placeholder("Name")),
            ),
            Self::Field => example!(
                "required · control · error",
                "Attach a control and supply a validation message when needed.",
                @ cx => Field::new("Email").required(true).control(cx.new(TextInputState::new)),
            ),
            Self::SearchField => example!(
                "placeholder · on_change · on_submit",
                "Filter on changes and use submit for the Enter action.",
                @ cx => cx.new(|cx| SearchFieldState::new(cx).placeholder("Search docs")),
            ),
            Self::TagsInput => example!(
                "new · max_tags",
                "Provide initial tags and cap the number of entries.",
                @ cx => cx.new(|cx| TagsInputState::new(cx, vec!["rust".into()]).max_tags(8)),
            ),
            Self::PinInput => example!(
                "uncontrolled · focus_handle",
                "Retain the handle to read the masked value.",
                PinInput::uncontrolled("pin", PinInputHandle::new(String::new())),
            ),
            Self::OtpInput => example!(
                "uncontrolled · masked",
                "Use a retained handle for the digits and enable masking for private entry.",
                OTPInput::uncontrolled(
                    "otp",
                    plainui::components::forms::OTPInputHandle::new(String::new())
                ),
            ),
            Self::FileInput => example!(
                "multiple · accept_extensions",
                "Enable multiple paths and restrict accepted extensions as needed.",
                @ cx => cx.new(|cx| FileInputState::new(cx).multiple(true)),
            ),
            Self::Dropzone => example!(
                "Dropzone::new",
                "Give the drop region a stable ID and a visible instruction.",
                Dropzone::new("upload", "Drop files here"),
            ),
            Self::EditableText => example!(
                "EditableTextState::new",
                "Pass the starting text when creating the editor entity.",
                @ cx => cx.new(|cx| EditableTextState::new(cx, "Untitled")),
            ),
            Self::HotkeyInput => example!(
                "HotkeyInputState::new",
                "Keep the entity alive to retain the captured shortcut.",
                @ cx => cx.new(HotkeyInputState::new),
            ),
            Self::PasswordInput => example!(
                "new · placeholder",
                "Use a hint that stays visible until typing begins.",
                @ cx => cx.new(|cx| PasswordInputState::new(cx).placeholder("Password")),
            ),
            Self::MaskedInput => example!(
                "new · placeholder",
                "Use zeroes for digit positions and literals for separators.",
                @ cx => cx.new(|cx| MaskedInputState::new(cx, "0000-00").placeholder("Serial")),
            ),
            Self::InputGroup => example!(
                "prefix · child · suffix",
                "Place units or symbols on either side of the editable field.",
                @ cx => InputGroup::new().prefix(Label::new("$")).child(cx.new(TextInputState::new)),
            ),
            Self::Textarea => example!(
                "multiline · placeholder",
                "The row count sets the initial height.",
                @ cx => cx.new(|cx| TextInputState::multiline(cx, 4).placeholder("Notes")),
            ),
            Self::Checkbox => example!(
                "label · indeterminate · on_change",
                "Use indeterminate for a partially selected group.",
                Checkbox::new("terms", false).label("Accept terms"),
            ),
            Self::Radio => example!(
                "label · on_select",
                "Pass a stable ID, the option value and its selected state.",
                RadioButton::new("inbox", "mail", true).label("Inbox"),
            ),
            Self::Switch => example!(
                "label · on_change",
                "Supply the current boolean value and store changes in your view.",
                Switch::new("updates", true).label("Notifications"),
            ),
            Self::Slider => example!(
                "new · step · orientation",
                "Pass lower and upper bounds, then the current value.",
                Slider::new("volume", 0.0, 100.0, 40.0).step(5.0),
            ),
            Self::RangeSlider => example!(
                "uncontrolled · min_distance",
                "Keep both thumb values together in the handle.",
                RangeSlider::uncontrolled(
                    "price",
                    0.0,
                    100.0,
                    plainui::components::forms::RangeSliderHandle::new((20.0, 80.0))
                ),
            ),
            Self::NumberInput => example!(
                "new · step",
                "Choose bounds, initial value and step in the same units.",
                @ cx => cx.new(|cx| NumberInputState::new(cx, 0.0, 100.0, 25.0).step(5.0)),
            ),
            Self::Rating => example!(
                "uncontrolled · show_value",
                "Show the numeric value next to the stars.",
                Rating::uncontrolled("score", RatingHandle::new(3.5)).show_value(true),
            ),
            // Selection
            Self::Select => example!(
                "new · option · placeholder",
                "Use the option value as the selection and None for an empty field.",
                Select::new("fruit", Some("pear"))
                    .option("pear", "Pear")
                    .option("plum", "Plum"),
            ),
            Self::MultiSelect => example!(
                "option · max_selections",
                "Limit additions without blocking removal of selected values.",
                MultiSelect::uncontrolled("fruit", MultiSelectHandle::new(Vec::new()))
                    .option("pear", "Pear")
                    .max_selections(3),
            ),
            Self::Combobox => example!(
                "new · option · group",
                "Keep editable text separate from the selected value.",
                @ cx => Combobox::new("fruit", None, cx.new(TextInputState::new)).option("pear", "Pear"),
            ),
            Self::Autocomplete => example!(
                "uncontrolled · suggestion",
                "Provide a retained input entity and one suggestion per candidate.",
                @ cx => Autocomplete::uncontrolled("fruit", AutocompleteHandle::new(String::new()), cx.new(TextInputState::new)).suggestion("Pear"),
            ),
            Self::ListBox => example!(
                "multiple · required · wrap",
                "Configure selection rules independently of keyboard wrapping.",
                ListBox::uncontrolled(
                    "list",
                    vec![ListBoxItem::new("a", "Alpha")],
                    ListBoxHandle::new()
                )
                .multiple(true),
            ),
            Self::SegmentedControl => example!(
                "option · on_change",
                "Use the zero-based index of the active segment.",
                SegmentedControl::new(0)
                    .option("day", "Day")
                    .option("week", "Week"),
            ),
            Self::ToggleGroup => example!(
                "selected · on_change",
                "Supply a list of selected button indices.",
                ToggleGroup::new(vec![
                    ("bold".into(), "Bold".into()),
                    ("italic".into(), "Italic".into())
                ])
                .selected(vec![0]),
            ),
            Self::TreeSelect => example!(
                "new · initial_value",
                "Use stable node IDs for initial selection.",
                @ cx => cx.new(|cx| TreeSelectState::new(cx, "topics", vec![TreeItem::new("docs", "Docs")])),
            ),
            Self::TransferList => example!(
                "new · disabled_items",
                "Provide source and destination lists in that order.",
                @ cx => cx.new(|cx| TransferListState::new(cx, vec!["A".into()], vec!["B".into()])),
            ),
            // Date & Time
            Self::Calendar => example!(
                "uncontrolled · CalendarHandle::new",
                "Pass an optional selected date to the retained handle.",
                Calendar::uncontrolled("calendar", CalendarHandle::new(Some(PlainDate::today()))),
            ),
            Self::DatePicker => example!(
                "uncontrolled · DatePickerHandle::new",
                "Start with None for an empty date field.",
                DatePicker::uncontrolled("date", DatePickerHandle::new(None)),
            ),
            Self::DateRangePicker => example!(
                "uncontrolled · DateRangeHandle::new",
                "Keep the start and end together in a range handle.",
                DateRangePicker::uncontrolled("stay", DateRangeHandle::new(None)),
            ),
            Self::TimePicker => example!(
                "uncontrolled · TimePickerHandle::new",
                "Use an optional time for the initial selection.",
                TimePicker::uncontrolled("time", TimePickerHandle::new(None)),
            ),
            // Navigation
            Self::Accordion => {
                example!(
                    "item · open_indices · on_change",
                    "Give each disclosure a stable ID, a header and a body.",
                    Accordion::uncontrolled("faq", AccordionHandle::new()).item(
                        AccordionItem::new("install", "Install", Label::new("Use Cargo"))
                    ),
                )
            }
            Self::Breadcrumb => example!(
                "item · current · on_click",
                "Mark the last item as current and attach handlers to ancestors.",
                Breadcrumb::new()
                    .item(BreadcrumbItem::new("Docs"))
                    .item(BreadcrumbItem::current("Tabs")),
            ),
            Self::Pagination => example!(
                "new · on_change",
                "Provide the total page count followed by the current page.",
                Pagination::new(10, 1),
            ),
            Self::Tabs => example!(
                "tab · variant · on_change",
                "Keep the selected index in sync with the displayed panel.",
                Tabs::new(0).tab("preview", "Preview").tab("code", "Code"),
            ),
            Self::Stepper => example!(
                "new · step",
                "Add steps in order and set the active index.",
                Stepper::new(1)
                    .step(Step::new("Cart"))
                    .step(Step::new("Payment")),
            ),
            Self::NavigationMenu => example!(
                "new · item · active",
                "Set the active item by index or clear it with None.",
                NavigationMenu::new(Some(0)).item(NavigationMenuItem::new("Overview")),
            ),
            Self::CommandPalette => example!(
                "trigger · item · on_select",
                "Route the selected command by its stable ID.",
                CommandPalette::new()
                    .trigger(Button::new("Search"))
                    .item(CommandPaletteItem::new("save", "Save file")),
            ),
            // Display
            Self::Label => example!(
                "new · required",
                "Mark a required field beside its visible label.",
                Label::new("Email").required(true),
            ),
            Self::Avatar => example!(
                "new · size · content",
                "Use initials or supply custom avatar content.",
                Avatar::new("AM").size(AvatarSize::Md),
            ),
            Self::AvatarGroup => example!(
                "max_visible · avatar",
                "Limit the number of avatars shown in the stack.",
                AvatarGroup::new()
                    .max_visible(3)
                    .avatar(Avatar::new("AM"))
                    .avatar(Avatar::new("KW")),
            ),
            Self::Badge => example!(
                "new · variant",
                "Keep the status short and choose a visual weight.",
                Badge::new("Published").variant(BadgeVariant::Soft),
            ),
            Self::Card => example!(
                "title · child · footer",
                "Separate supporting text, body content and footer actions.",
                Card::new()
                    .title("Profile")
                    .description("Account details")
                    .child(Label::new("Ada")),
            ),
            Self::SettingsSurface => example!(
                "row · control · detail · density",
                "Compose preference rows inside section cards; token dividers, \
                 density and accessibility come from the theme.",
                SectionCard::new()
                    .title("Behaviour")
                    .row(
                        SettingRow::new("autohide", "Hide automatically")
                            .description("Reveal when the pointer touches the edge.")
                            .control(Switch::new("autohide-switch", false)),
                    )
                    .row(SettingRow::new("opacity", "Opacity").detail(Label::new("Advanced"))),
            ),
            Self::Chip => example!(
                "icon · removable",
                "Enable the remove affordance for editable collections.",
                Chip::new("Design").removable(true),
            ),
            Self::Kbd => example!(
                "new · combo",
                "Use one key cap for a key or combine several for a shortcut.",
                Kbd::new("Enter"),
            ),
            Self::Separator => example!(
                "orientation",
                "Place vertical dividers between items in a row.",
                Separator::new().orientation(Orientation::Vertical),
            ),
            Self::Timeline => example!(
                "event · TimelineEvent::new",
                "Append events in the order they should appear.",
                Timeline::new()
                    .event(TimelineEvent::new("Ordered"))
                    .event(TimelineEvent::new("Shipped")),
            ),
            Self::TextContent => example!(
                "push · strong · emphasis",
                "Compose styled spans in reading order.",
                RichText::new()
                    .push(TextSpan::strong("Release notes"))
                    .push(TextSpan::emphasis(" v1")),
            ),
            Self::AspectRatio => example!(
                "new · child",
                "Pass width divided by height and constrain the available width.",
                AspectRatio::new(16.0 / 9.0).child(Label::new("Video")),
            ),
            Self::Carousel => example!(
                "uncontrolled · page",
                "Choose an initial slide index and append pages in sequence.",
                Carousel::uncontrolled("slides", CarouselHandle::new(0))
                    .page(Label::new("First"))
                    .page(Label::new("Second")),
            ),
            Self::ImagePage => example!(
                "new · fallback",
                "Provide a local asset and a fallback for an unreadable file.",
                Image::new(std::path::PathBuf::from("logo.svg")).fallback(Label::new("Logo")),
            ),
            Self::Canvas => example!(
                "height · paint · stroke_circle",
                "Draw in local coordinates inside the paint callback.",
                CanvasView::new().height(120.0).paint(|p, _, _| {
                    p.stroke_circle(
                        Vec2::new(60.0, 60.0),
                        40.0,
                        2.0,
                        plainui::theme::global_theme()
                            .unwrap_or_default()
                            .colors
                            .primary,
                    );
                }),
            ),
            // Feedback
            Self::Alert => example!(
                "new · title · description",
                "Match the variant to the outcome of the action.",
                Alert::new(AlertVariant::Success)
                    .title("Saved")
                    .description("Changes are live."),
            ),
            Self::Banner => example!(
                "new · title · description",
                "Use a prominent title for a page-wide notice.",
                Banner::new(AlertVariant::Warning).title("Scheduled maintenance"),
            ),
            Self::EmptyState => example!(
                "title · description",
                "Explain what is missing and suggest a first action.",
                EmptyState::new()
                    .title("No files")
                    .description("Drop a file to begin."),
            ),
            Self::Progress => example!(
                "percent · show_label · indeterminate",
                "Use a percentage for known progress and indeterminate for unknown totals.",
                ProgressBar::percent("upload", 65.0).show_label(true),
            ),
            Self::CircularProgress => example!(
                "new · show_percent",
                "The ring maps the current value onto the supplied range.",
                CircularProgress::new("sync", 0.0, 100.0, 72.0).show_percent(true),
            ),
            Self::Spinner => example!(
                "variant · size · duration",
                "Choose a motion pattern and adjust the cycle duration.",
                Spinner::new("loading").variant(SpinnerVariant::Dots),
            ),
            Self::Skeleton => example!(
                "new · duration",
                "Match the placeholder to the shape of the incoming content.",
                Skeleton::new("placeholder").duration(std::time::Duration::from_millis(1200)),
            ),
            Self::ToastPage => example!(
                "notify_toast · success · ToastHost",
                "Mount one ToastHost at the root and notify from an event handler.",
                Button::new("Notify").on_click(|_, _, cx| {
                    let _ = notify_toast(cx, ToastData::success("Saved"));
                }),
            ),
            Self::LoadingOverlay => example!(
                "loading · description",
                "Cover only the region affected by the pending operation.",
                LoadingOverlay::new("loading", Label::new("Results"))
                    .loading(true)
                    .description("Loading…"),
            ),
            // Overlays
            Self::Tooltip => example!(
                "tooltip",
                "Provide a short hint for the trigger.",
                Button::new("Save").tooltip("Save changes"),
            ),
            Self::HoverCard => example!(
                "trigger · content",
                "Use the trigger as the hover target and supply the preview separately.",
                HoverCard::new()
                    .trigger(Button::new("Profile"))
                    .content(Label::new("Ada")),
            ),
            Self::Popover => example!(
                "trigger · header · content · footer",
                "Anchor the panel to its trigger and supply independent slots.",
                Popover::new()
                    .trigger(Button::new("Details"))
                    .content(Label::new("Version 1")),
            ),
            Self::DropdownMenu => example!(
                "trigger · item",
                "Use stable IDs to distinguish menu choices.",
                DropdownMenu::new()
                    .trigger(Button::new("Actions"))
                    .item(MenuItem::new("copy", "Copy")),
            ),
            Self::ContextMenu => example!(
                "trigger · item",
                "Wrap the region that should respond to a context click.",
                ContextMenu::new()
                    .trigger(Label::new("Right-click"))
                    .item(MenuItem::new("copy", "Copy")),
            ),
            Self::DialogPage => example!(
                "open · content · on_open_change",
                "Update the controlled open state on dismissal.",
                Dialog::new()
                    .open(true)
                    .title("Settings")
                    .content(Label::new("Profile")),
            ),
            Self::AlertDialog => example!(
                "title · destructive · cancel",
                "Explain the consequence and offer a safe cancel action.",
                AlertDialog::new()
                    .open(true)
                    .title("Remove item?")
                    .destructive(true),
            ),
            Self::DrawerPage => example!(
                "open · header · content",
                "Control visibility independently from the panel content.",
                Drawer::new()
                    .open(true)
                    .header(Label::new("Filters"))
                    .content(Label::new("Status")),
            ),
            Self::SheetPage => example!(
                "open · side · content",
                "Choose the viewport edge where the sheet appears.",
                Sheet::new()
                    .open(true)
                    .side(EdgeSide::Right)
                    .content(Label::new("Details")),
            ),
            Self::Overlays => example!(
                "trigger · content",
                "Place an interactive control in an anchored layer.",
                Popover::new()
                    .trigger(Button::new("Options"))
                    .content(Switch::new("tips", true).label("Tips")),
            ),
            // Data
            Self::Virtualization => example!(
                "new · item · scroll_handle",
                "Provide the total count, fixed row height and row builder.",
                VirtualList::new("rows", 1000, 32.0).item(|i, _, _| {
                    gpui::IntoElement::into_any_element(Label::new(format!("Row {i}")))
                }),
            ),
            Self::DataTablePage => example!(
                "new · DataTableColumn::new",
                "Use one cell per column in each row.",
                DataTable::new(
                    "people",
                    vec![DataTableColumn::new("Name")],
                    vec![vec!["Ada".into()]]
                ),
            ),
            Self::TablePage => example!(
                "new · TableColumn::new",
                "Define the columns before supplying the static rows.",
                Table::new(
                    "people",
                    vec![TableColumn::new("Name")],
                    vec![vec!["Ada".into()]]
                ),
            ),
            Self::DataGridPage => example!(
                "sortable · sort · scroll_handle",
                "Set column widths and opt into sorting per column.",
                DataGrid::new(
                    "grid",
                    vec![DataColumn::new("Name", 180.0).sortable(true)],
                    vec![vec!["Ada".into()]]
                ),
            ),
            Self::ListViewPage => example!(
                "uncontrolled · ListViewHandle::new",
                "Keep the selection handle in view state.",
                ListView::uncontrolled("files", vec!["Readme".into()], ListViewHandle::new()),
            ),
            Self::TreeViewPage => example!(
                "uncontrolled · with_children",
                "Use unique node IDs and attach descendants to their parent.",
                TreeView::uncontrolled(
                    "files",
                    TreeViewHandle::new(),
                    vec![TreeItem::new("src", "Source")]
                ),
            ),
            Self::TreeGridPage => example!(
                "values · DataColumn::new",
                "Match each node’s additional values to the column order.",
                TreeGrid::new(
                    "files",
                    vec![TreeItem::new("lib", "lib.rs").values(vec!["1 KB".into()])],
                    vec![DataColumn::new("Size", 100.0)]
                ),
            ),
            Self::PropertyGridPage => example!(
                "PropertyRow::new · text",
                "Pair each property name with a typed value.",
                PropertyGrid::new(
                    "profile",
                    vec![PropertyRow::new("Name", PropertyValue::text("Ada"))]
                ),
            ),
            Self::KanbanPage => example!(
                "cards · KanbanCard::new",
                "Keep column and card IDs stable when reordering.",
                Kanban::new(
                    "work",
                    vec![
                        KanbanColumn::new("next", "Next")
                            .cards(vec![KanbanCard::new("docs", "Write docs")])
                    ]
                ),
            ),
            Self::Charts => example!(
                "categories · add_series",
                "Align series values with the category order.",
                Chart::new("traffic", ChartKind::Lines)
                    .add_series("Visits", vec![12.0, 24.0, 18.0]),
            ),
            Self::Sparkline => example!(
                "line / area / bar · trend_colored · markers · baseline",
                "Empty, single-point, flat and non-finite inputs render safely without panicking.",
                Sparkline::from_slice(&[12.0, 18.0, 15.0, 24.0, 29.0])
                    .area()
                    .trend_colored(true)
                    .show_last_marker(true)
                    .baseline(SparklineBaseline::Mean),
            ),
            // Application
            Self::ScrollArea => example!(
                "vertical · child · scroll_handle",
                "Constrain the parent height to create a scrollable viewport.",
                ScrollArea::new("feed")
                    .vertical()
                    .child(Label::new("Activity")),
            ),
            Self::ResizablePanel => example!(
                "new · first · second",
                "Set an initial ratio for the first pane.",
                ResizablePanel::new("panes", 0.4)
                    .first(Label::new("Files"))
                    .second(Label::new("Editor")),
            ),
            Self::SplitPanel => example!(
                "first · second",
                "Assign content to each side of the divider.",
                SplitPanel::new("split")
                    .first(Label::new("Files"))
                    .second(Label::new("Editor")),
            ),
            Self::MultiSplitPanel => example!(
                "pane · orientation · divider_focus_handles · collapsible",
                "Compose 3+ resizable panes with min/max constraints, collapse, and keyboard handles.",
                MultiSplitPanel::new("workspace")
                    .pane(
                        SplitPane::new("nav", Label::new("Nav"))
                            .default_ratio(0.2)
                            .collapsible(true)
                    )
                    .pane(SplitPane::new("editor", Label::new("Editor")).default_ratio(0.5))
                    .pane(
                        SplitPane::new("inspector", Label::new("Inspector"))
                            .default_ratio(0.3)
                            .collapsible(true)
                    ),
            ),
            Self::DockablePanelPage => example!(
                "title · content",
                "Keep the panel title separate from its docked content.",
                DockablePanel::new("tools")
                    .title("Tools")
                    .content(Label::new("Inspector")),
            ),
            Self::SidebarPage => example!(
                "section · active · on_select",
                "The active index counts items across all sections.",
                Sidebar::new("nav", Some(0))
                    .section(SidebarSection::new().item(SidebarItem::new("home", "Home"))),
            ),
            Self::Toolbar => example!(
                "new · child",
                "Append actions in the order they should appear.",
                Toolbar::new("actions")
                    .child(Button::new("Open"))
                    .child(Button::new("Save")),
            ),
            Self::StatusBar => example!(
                "left · right",
                "Place status text and secondary indicators in separate slots.",
                StatusBar::new("status")
                    .left(Label::new("Ready"))
                    .right(Label::new("UTF-8")),
            ),
            Self::TitleBar => example!(
                "title · leading · trailing",
                "Use the outer slots for window actions.",
                TitleBar::new("title").title("Document"),
            ),
            Self::MenuBarPage => example!(
                "menu · item",
                "Bind menus to the registry shared by your commands.",
                MenuBar::new("menu", global_registry())
                    .menu(MenuDef::new("file", "File").item(MenuItemDef::new("Open"))),
            ),
            Self::FileExplorerPage => example!(
                "new · FileEntry::new",
                "Supply the name, path, directory flag and optional metadata.",
                FileExplorer::new(
                    "files",
                    vec![FileEntry::new("src", "src", true, None, None)]
                ),
            ),
            Self::DragDrop => example!(
                "session · ghost_text · child",
                "Share the drag session with compatible drop targets.",
                DragSource::new("item", "Notes".to_string())
                    .session(DragSession::new())
                    .ghost_text()
                    .child(Label::new("Notes")),
            ),
            // Color
            Self::ColorPickerPage => example!(
                "new · show_alpha · on_change",
                "Enable the alpha channel for translucent colors.",
                ColorPicker::new("accent", theme.colors.primary).show_alpha(true),
            ),
            Self::ColorInputPage => example!(
                "new · show_alpha · on_change",
                "Pair a color value with a retained text editor.",
                @ cx => ColorInput::new(theme.colors.primary, cx.new(TextInputState::new)),
            ),
            Self::ColorPalettePage => example!(
                "swatch_size · on_select",
                "Provide colors in display order and handle selection changes.",
                ColorPalette::new(vec![theme.colors.primary, theme.colors.accent])
                    .swatch_size(gpui::px(24.0)),
            ),
            Self::ColorSwatchPage => example!(
                "size · selected",
                "Mark the active color with a selection indicator.",
                ColorSwatch::new(theme.colors.primary).selected(true),
            ),
        }
    }
}
