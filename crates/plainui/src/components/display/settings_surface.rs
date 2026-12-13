//! Settings surfaces: [`SettingRow`], [`SectionCard`] and
//! [`SettingGroup`] for desktop preference pages.
//!
//! The three builders compose like [`Card`](crate::components::Card)
//! and [`Field`](crate::components::Field):
//!
//! - [`SettingRow`] is one preference line: an optional leading icon
//!   (or custom leading element), a title, optional description and
//!   status badge, a trailing control slot (switch, slider, select,
//!   segmented control, number input, button or any element), an
//!   optional always-visible footer and an optional expandable detail
//!   area with a keyboard-reachable disclosure button.
//! - [`SectionCard`] is a bordered surface holding rows (and arbitrary
//!   children) with token-sized dividers between them, an optional
//!   header (title, description, trailing action) and footer.
//! - [`SettingGroup`] is a titled stack of section cards for one page
//!   area (heading outside the surface, token gap between cards).
//!
//! Every length comes from the active [`Theme`]'s tokens through
//! [`SettingsMetrics`], so rows follow [`Density`] and spacing-unit
//! changes; colours come from semantic roles (`Surface`, `Border`,
//! `Divider`, `SurfaceForeground`, `MutedForeground`,
//! `DisabledForeground`). A per-surface density override is available
//! on every builder (`.density(..)`) and propagates from a group to
//! its cards and from a card to its rows unless they carry their own
//! theme.
//!
//! Keyboard focus: rows and cards add no tab stops of their own. Only
//! the trailing control and the disclosure button are focusable, so
//! Tab order follows the visual order of interactive elements.
//!
//! Disabled rows mute their text and leading slot, report the
//! disabled state to assistive technology and block the disclosure
//! toggle. The trailing control keeps its own disabled handling (pass
//! `.disabled(true)` to it as well), matching [`Field`](crate::components::Field).

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, IntoElement, ParentElement, Pixels, SharedString, Styled, Window,
    div,
};

use crate::accessibility::{AccessibilityConfig, AccessibilityInfo, SemanticRole};
use crate::components::button::{ButtonSize, ButtonVariant, IconButton};
use crate::components::collapsible::CollapsibleHandle;
use crate::icons::{Icon, IconKind};
use crate::semantic::SemanticColor;
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{
    BorderWidth, ControlSize, Density, IconSize, LineHeight, OpacityRole, Radius, ShadowLevel,
    TextSize, Tokens, Weight,
};

/// Expanded-state change handler for [`SettingRow`] detail areas.
type ExpandHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// Token-derived lengths shared by the settings surfaces.
///
/// Every value is computed from [`Tokens`] (spacing unit, control
/// heights, icon sizes, border widths), so it scales with
/// [`Density`] like the rest of PlainUI. Use
/// [`SettingsMetrics::from_theme`] to read the values a surface will
/// use, e.g. to align custom content with row text.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SettingsMetrics {
    /// Minimum row height (`control_height(Md) + spacing(3)`).
    pub row_min_height: Pixels,
    /// Horizontal row padding (`spacing(4)`).
    pub row_padding_x: Pixels,
    /// Vertical row padding (`spacing(3)`).
    pub row_padding_y: Pixels,
    /// Gap between the leading slot, text column and control slot
    /// (`spacing(3)`).
    pub column_gap: Pixels,
    /// Gap between title line and description (`spacing(0.5)`).
    pub text_gap: Pixels,
    /// Gap between items inside the title line and the control slot
    /// (`spacing(2)`).
    pub control_gap: Pixels,
    /// Square leading slot size (`control_height(Sm)`).
    pub leading_slot: Pixels,
    /// Leading icon size (`icon_size(Md)`).
    pub icon_size: Pixels,
    /// Gap between cards inside a [`SettingGroup`] (`spacing(3)`).
    pub group_gap: Pixels,
    /// Gap between a heading title and its description
    /// (`spacing(1)`).
    pub heading_gap: Pixels,
    /// Divider thickness (`border_width(Thin)`, never
    /// density-scaled).
    pub divider_width: Pixels,
}

impl SettingsMetrics {
    /// Metrics for a token set (density already applied by the
    /// token accessors).
    #[must_use]
    pub fn from_tokens(tokens: &Tokens) -> SettingsMetrics {
        SettingsMetrics {
            row_min_height: tokens.control_height(ControlSize::Md) + tokens.spacing(3.0),
            row_padding_x: tokens.spacing(4.0),
            row_padding_y: tokens.spacing(3.0),
            column_gap: tokens.spacing(3.0),
            text_gap: tokens.spacing(0.5),
            control_gap: tokens.spacing(2.0),
            leading_slot: tokens.control_height(ControlSize::Sm),
            icon_size: tokens.icon_size(IconSize::Md),
            group_gap: tokens.spacing(3.0),
            heading_gap: tokens.spacing(1.0),
            divider_width: tokens.border_width(BorderWidth::Thin),
        }
    }

    /// Metrics for a theme's tokens.
    #[must_use]
    pub fn from_theme(theme: &Theme) -> SettingsMetrics {
        SettingsMetrics::from_tokens(&theme.tokens)
    }

    /// Start inset of footer/detail content so it lines up with the
    /// row's title text (row padding, plus the leading slot and
    /// column gap when the row has a leading element).
    #[must_use]
    pub fn content_inset(&self, has_leading: bool) -> Pixels {
        if has_leading {
            self.row_padding_x + self.leading_slot + self.column_gap
        } else {
            self.row_padding_x
        }
    }
}

/// Resolve the effective theme for a surface: explicit or ambient
/// theme, then an optional density override.
fn surface_theme(theme: Option<Theme>, density: Option<Density>) -> Theme {
    let theme = resolve_theme(theme);
    match density {
        Some(density) => theme.scoped_density(density),
        None => theme,
    }
}

/// Decorative token divider, inset by the row padding on both sides.
fn divider(theme: &Theme, metrics: &SettingsMetrics) -> AnyElement {
    div()
        .flex_none()
        .mx(metrics.row_padding_x)
        .h(metrics.divider_width)
        .bg(theme.colors.get(SemanticColor::Divider))
        .into_any_element()
}

/// Title + description heading shared by cards and groups.
fn heading(
    theme: &Theme,
    metrics: &SettingsMetrics,
    title: Option<&SharedString>,
    description: Option<&SharedString>,
    title_size: TextSize,
    disabled: bool,
) -> Option<AnyElement> {
    if title.is_none() && description.is_none() {
        return None;
    }
    let tokens = &theme.tokens;
    let (title_role, description_role) = if disabled {
        (
            SemanticColor::DisabledForeground,
            SemanticColor::DisabledForeground,
        )
    } else {
        (
            SemanticColor::SurfaceForeground,
            SemanticColor::MutedForeground,
        )
    };
    let mut column = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(metrics.heading_gap);
    if let Some(title) = title {
        column = column.child(
            div()
                .typography_token(tokens, title_size, Weight::SemiBold, LineHeight::Snug)
                .text_theme(theme, title_role)
                .child(title.clone()),
        );
    }
    if let Some(description) = description {
        column = column.child(
            div()
                .typography_token(tokens, TextSize::Sm, Weight::Normal, LineHeight::Normal)
                .text_theme(theme, description_role)
                .child(description.clone()),
        );
    }
    Some(column.into_any_element())
}

/// One preference line: leading icon, title/description/badge text
/// column, trailing control slot, optional footer and optional
/// expandable detail area.
///
/// ```ignore
/// SettingRow::new("autohide", "Hide automatically")
///     .description("Show the bar when the pointer reaches the edge.")
///     .icon(Icon::new(IconKind::Eye))
///     .control(Switch::new("autohide-switch", true))
/// ```
pub struct SettingRow {
    id: ElementId,
    theme: Option<Theme>,
    density: Option<Density>,
    title: SharedString,
    description: Option<SharedString>,
    icon: Option<Icon>,
    leading: Option<AnyElement>,
    badge: Option<AnyElement>,
    control: Option<AnyElement>,
    footer: Option<AnyElement>,
    detail: Option<AnyElement>,
    expanded: bool,
    expanded_handle: Option<CollapsibleHandle>,
    on_expanded_change: Option<ExpandHandler>,
    disclosure_label: Option<SharedString>,
    disabled: bool,
    accessibility: AccessibilityInfo,
}

impl std::fmt::Debug for SettingRow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SettingRow")
            .field("id", &self.id)
            .field("title", &self.title)
            .field("disabled", &self.disabled)
            .field("expandable", &self.is_expandable())
            .field("expanded", &self.is_expanded())
            .finish_non_exhaustive()
    }
}

impl SettingRow {
    /// New row. `id` keys the disclosure button (keep it unique and
    /// stable within the window); `title` is the visible label and
    /// the default accessible name.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> SettingRow {
        SettingRow {
            id: id.into(),
            theme: None,
            density: None,
            title: title.into(),
            description: None,
            icon: None,
            leading: None,
            badge: None,
            control: None,
            footer: None,
            detail: None,
            expanded: false,
            expanded_handle: None,
            on_expanded_change: None,
            disclosure_label: None,
            disabled: false,
            accessibility: AccessibilityInfo::for_role(SemanticRole::Group),
        }
    }

    /// Theme for colours/tokens (defaults to the ambient theme, or
    /// the enclosing [`SectionCard`]'s theme).
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> SettingRow {
        self.theme = Some(theme);
        self
    }

    /// Density override for this row only.
    #[must_use]
    pub fn density(mut self, density: Density) -> SettingRow {
        self.density = Some(density);
        self
    }

    /// Supporting text under the title (also the default accessible
    /// description).
    #[must_use]
    pub fn description(mut self, description: impl Into<SharedString>) -> SettingRow {
        self.description = Some(description.into());
        self
    }

    /// Leading icon, sized and coloured by the row (token icon size,
    /// muted when disabled). Replaces a custom [`leading`](Self::leading)
    /// element.
    #[must_use]
    pub fn icon(mut self, icon: Icon) -> SettingRow {
        self.icon = Some(icon);
        self.leading = None;
        self
    }

    /// Custom leading element (avatar, coloured glyph, preview tile)
    /// centred in the token-sized leading slot. Replaces an
    /// [`icon`](Self::icon).
    #[must_use]
    pub fn leading(mut self, leading: impl IntoElement) -> SettingRow {
        self.leading = Some(leading.into_any_element());
        self.icon = None;
        self
    }

    /// Status element shown after the title, typically a
    /// [`Badge`](crate::components::Badge).
    #[must_use]
    pub fn badge(mut self, badge: impl IntoElement) -> SettingRow {
        self.badge = Some(badge.into_any_element());
        self
    }

    /// Trailing control (switch, slider, select, segmented control,
    /// number input, button or any element). The slot does not
    /// stretch: give width-hungry controls such as sliders an
    /// explicit width.
    #[must_use]
    pub fn control(mut self, control: impl IntoElement) -> SettingRow {
        self.control = Some(control.into_any_element());
        self
    }

    /// Always-visible content under the row, aligned with the title
    /// (helper notes, inline warnings, secondary controls).
    #[must_use]
    pub fn footer(mut self, footer: impl IntoElement) -> SettingRow {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// Expandable detail content. Adds a disclosure button to the
    /// control slot; the content is shown while the row is expanded
    /// (see [`expanded`](Self::expanded) and
    /// [`expanded_handle`](Self::expanded_handle)).
    #[must_use]
    pub fn detail(mut self, detail: impl IntoElement) -> SettingRow {
        self.detail = Some(detail.into_any_element());
        self
    }

    /// Controlled expanded state (ignored when an
    /// [`expanded_handle`](Self::expanded_handle) is set).
    #[must_use]
    pub fn expanded(mut self, expanded: bool) -> SettingRow {
        self.expanded = expanded;
        self
    }

    /// Uncontrolled expanded state backed by a shared
    /// [`CollapsibleHandle`]; the disclosure button writes through
    /// it (and still fires [`on_expanded_change`](Self::on_expanded_change)).
    #[must_use]
    pub fn expanded_handle(mut self, handle: CollapsibleHandle) -> SettingRow {
        self.expanded_handle = Some(handle);
        self
    }

    /// Called with the requested expanded state when the disclosure
    /// button is activated.
    #[must_use]
    pub fn on_expanded_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> SettingRow {
        self.on_expanded_change = Some(Rc::new(handler));
        self
    }

    /// Accessible name of the disclosure button (defaults to
    /// `"<title> details"`).
    #[must_use]
    pub fn disclosure_label(mut self, label: impl Into<SharedString>) -> SettingRow {
        self.disclosure_label = Some(label.into());
        self
    }

    /// Disabled presentation and semantics (muted text and leading
    /// slot, disabled state for assistive technology, disclosure
    /// toggle blocked). Pass `.disabled(true)` to the control too.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> SettingRow {
        self.disabled = disabled;
        self
    }

    /// Accessible name override (defaults to the title).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<SharedString>) -> SettingRow {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description override (defaults to the
    /// description).
    #[must_use]
    pub fn accessible_description(mut self, description: impl Into<SharedString>) -> SettingRow {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(mut self, config: AccessibilityConfig) -> SettingRow {
        self.accessibility.merge_config(&config);
        self
    }

    /// Whether the row is disabled.
    #[must_use]
    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Whether the row has expandable detail content.
    #[must_use]
    pub fn is_expandable(&self) -> bool {
        self.detail.is_some()
    }

    /// Effective expanded state (handle when set, else the
    /// controlled value; always `false` without detail content).
    #[must_use]
    pub fn is_expanded(&self) -> bool {
        self.is_expandable()
            && self
                .expanded_handle
                .as_ref()
                .map_or(self.expanded, CollapsibleHandle::is_open)
    }

    /// Whether the disclosure button accepts activation.
    fn can_toggle(&self) -> bool {
        self.is_expandable() && !self.disabled
    }

    fn has_leading(&self) -> bool {
        self.icon.is_some() || self.leading.is_some()
    }

    /// Row semantics: group named by the title, described by the
    /// description, with the disabled state applied.
    fn resolved_accessibility(&self) -> AccessibilityInfo {
        let mut info = self.accessibility.clone();
        if info.name.is_none() {
            info.name = Some(self.title.clone());
        }
        if info.description.is_none() {
            info.description.clone_from(&self.description);
        }
        info.disabled |= self.disabled;
        info
    }

    /// Accessible name of the disclosure button.
    fn resolved_disclosure_label(&self) -> SharedString {
        self.disclosure_label
            .clone()
            .unwrap_or_else(|| format!("{} details", self.title).into())
    }

    /// Disclosure button semantics (expanded state).
    fn disclosure_accessibility(&self) -> AccessibilityConfig {
        AccessibilityConfig::new().expanded(Some(self.is_expanded()))
    }

    fn disclosure_button(&self, theme: &Theme) -> IconButton {
        let open = self.is_expanded();
        let handle = self.expanded_handle.clone();
        let on_change = self.on_expanded_change.clone();
        IconButton::new(
            (self.id.clone(), "disclosure"),
            Icon::new(if open {
                IconKind::ChevronUp
            } else {
                IconKind::ChevronDown
            }),
        )
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::Sm)
        .disabled(!self.can_toggle())
        .accessible_label(self.resolved_disclosure_label())
        .accessibility(self.disclosure_accessibility())
        .theme(theme.clone())
        .on_click(move |_event, window, cx| {
            let next = !open;
            if let Some(handle) = &handle {
                handle.set_open(next);
            }
            if let Some(handler) = &on_change {
                handler(next, window, cx);
            }
        })
    }
}

impl IntoElement for SettingRow {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // leading/text/control assembly + disclosure wiring in one pass
    fn into_element(mut self) -> AnyElement {
        let theme = surface_theme(self.theme.clone(), self.density);
        let tokens = &theme.tokens;
        let metrics = SettingsMetrics::from_theme(&theme);
        let info = self.resolved_accessibility();
        let open = self.is_expanded();
        let has_leading = self.has_leading();
        let disclosure = self.is_expandable().then(|| self.disclosure_button(&theme));
        let (title_role, description_role, icon_role) = if self.disabled {
            (
                SemanticColor::DisabledForeground,
                SemanticColor::DisabledForeground,
                SemanticColor::DisabledForeground,
            )
        } else {
            (
                SemanticColor::SurfaceForeground,
                SemanticColor::MutedForeground,
                SemanticColor::SurfaceForeground,
            )
        };

        let mut main = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(metrics.column_gap)
            .min_h(metrics.row_min_height)
            .px(metrics.row_padding_x)
            .py(metrics.row_padding_y);

        if has_leading {
            let mut slot = div()
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .size(metrics.leading_slot);
            if let Some(icon) = self.icon {
                slot = slot.child(icon.size_px(metrics.icon_size).semantic_color(icon_role));
            } else if let Some(leading) = self.leading.take() {
                slot = slot.child(leading);
                if self.disabled {
                    slot = slot.opacity(tokens.opacity(OpacityRole::Disabled));
                }
            }
            main = main.child(slot);
        }

        let mut title_line = div()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(metrics.control_gap)
            .child(
                div()
                    .typography_token(tokens, TextSize::Base, Weight::Medium, LineHeight::Snug)
                    .text_theme(&theme, title_role)
                    .child(self.title.clone()),
            );
        if let Some(badge) = self.badge.take() {
            title_line = title_line.child(badge);
        }
        let mut text = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(metrics.text_gap)
            .child(title_line);
        if let Some(description) = &self.description {
            text = text.child(
                div()
                    .typography_token(tokens, TextSize::Sm, Weight::Normal, LineHeight::Normal)
                    .text_theme(&theme, description_role)
                    .child(description.clone()),
            );
        }
        main = main.child(text);

        let control = self.control.take();
        if control.is_some() || disclosure.is_some() {
            main = main.child(
                div()
                    .flex_none()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(metrics.control_gap)
                    .children(control)
                    .children(disclosure),
            );
        }

        let inset = metrics.content_inset(has_leading);
        let sub_area = |content: AnyElement| {
            div()
                .flex()
                .flex_col()
                .pl(inset)
                .pr(metrics.row_padding_x)
                .pb(metrics.row_padding_y)
                .child(content)
        };
        let mut row = div().flex().flex_col().child(main);
        if let Some(footer) = self.footer.take() {
            row = row.child(sub_area(footer));
        }
        if open && let Some(detail) = self.detail.take() {
            row = row.child(sub_area(detail));
        }
        crate::accessibility::wrap_accessible(row.into_any_element(), info, None)
    }
}

/// One item inside a [`SectionCard`].
enum SectionItem {
    Row(Box<SettingRow>),
    Element(AnyElement),
}

/// Bordered settings surface holding [`SettingRow`]s (and arbitrary
/// children) with token dividers between items, an optional header
/// and an optional footer.
///
/// ```ignore
/// SectionCard::new()
///     .title("Behaviour")
///     .row(SettingRow::new("start", "Start with Windows").control(Switch::new("s", true)))
///     .row(SettingRow::new("hide", "Hide automatically").control(Switch::new("h", false)))
/// ```
pub struct SectionCard {
    theme: Option<Theme>,
    density: Option<Density>,
    title: Option<SharedString>,
    description: Option<SharedString>,
    header_action: Option<AnyElement>,
    items: Vec<SectionItem>,
    footer: Option<AnyElement>,
    dividers: bool,
    elevated: bool,
    disabled: bool,
    accessibility: AccessibilityInfo,
}

impl std::fmt::Debug for SectionCard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SectionCard")
            .field("title", &self.title)
            .field("items", &self.items.len())
            .field("dividers", &self.dividers)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl Default for SectionCard {
    fn default() -> SectionCard {
        SectionCard::new()
    }
}

impl SectionCard {
    /// New empty card (dividers on, flat bordered surface).
    #[must_use]
    pub fn new() -> SectionCard {
        SectionCard {
            theme: None,
            density: None,
            title: None,
            description: None,
            header_action: None,
            items: Vec::new(),
            footer: None,
            dividers: true,
            elevated: false,
            disabled: false,
            accessibility: AccessibilityInfo::for_role(SemanticRole::Group),
        }
    }

    /// Theme for colours/tokens (also handed to rows without their
    /// own theme).
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> SectionCard {
        self.theme = Some(theme);
        self
    }

    /// Density override for the card and its rows.
    #[must_use]
    pub fn density(mut self, density: Density) -> SectionCard {
        self.density = Some(density);
        self
    }

    /// Header title (also the default accessible name).
    #[must_use]
    pub fn title(mut self, title: impl Into<SharedString>) -> SectionCard {
        self.title = Some(title.into());
        self
    }

    /// Header description under the title.
    #[must_use]
    pub fn description(mut self, description: impl Into<SharedString>) -> SectionCard {
        self.description = Some(description.into());
        self
    }

    /// Trailing header element (e.g. a "Reset" button).
    #[must_use]
    pub fn header_action(mut self, action: impl IntoElement) -> SectionCard {
        self.header_action = Some(action.into_any_element());
        self
    }

    /// Append a setting row.
    #[must_use]
    pub fn row(mut self, row: SettingRow) -> SectionCard {
        self.items.push(SectionItem::Row(Box::new(row)));
        self
    }

    /// Append several setting rows.
    #[must_use]
    pub fn rows(mut self, rows: impl IntoIterator<Item = SettingRow>) -> SectionCard {
        self.items
            .extend(rows.into_iter().map(|row| SectionItem::Row(Box::new(row))));
        self
    }

    /// Append an arbitrary child; it takes part in divider placement
    /// like a row but supplies its own padding.
    #[must_use]
    pub fn child(mut self, child: impl IntoElement) -> SectionCard {
        self.items
            .push(SectionItem::Element(child.into_any_element()));
        self
    }

    /// Footer pinned at the card bottom (padded like a row).
    #[must_use]
    pub fn footer(mut self, footer: impl IntoElement) -> SectionCard {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// Draw dividers between header, items and footer (default on).
    #[must_use]
    pub fn dividers(mut self, dividers: bool) -> SectionCard {
        self.dividers = dividers;
        self
    }

    /// Small elevation shadow (defaults to a flat bordered surface).
    #[must_use]
    pub fn elevated(mut self, elevated: bool) -> SectionCard {
        self.elevated = elevated;
        self
    }

    /// Disable the whole card: mutes the header and disables every
    /// [`SettingRow`] added with [`row`](Self::row). Controls keep
    /// their own disabled handling.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> SectionCard {
        self.disabled = disabled;
        self
    }

    /// Accessible name override (defaults to the title).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<SharedString>) -> SectionCard {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(mut self, config: AccessibilityConfig) -> SectionCard {
        self.accessibility.merge_config(&config);
        self
    }

    /// Number of items (rows and children).
    #[must_use]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Whether the card has no items.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    fn has_header(&self) -> bool {
        self.title.is_some() || self.description.is_some() || self.header_action.is_some()
    }

    /// Divider-before flags, one per item: a divider separates every
    /// item from the previous one and the first item from the header.
    fn item_dividers(&self) -> Vec<bool> {
        let has_header = self.has_header();
        (0..self.items.len())
            .map(|index| self.dividers && (index > 0 || has_header))
            .collect()
    }

    /// Whether a divider precedes the footer.
    fn footer_divider(&self) -> bool {
        self.dividers && self.footer.is_some() && (!self.items.is_empty() || self.has_header())
    }

    /// Hand the card's theme and disabled state down to a row.
    fn prepare_row(&self, mut row: SettingRow, theme: &Theme) -> SettingRow {
        if row.theme.is_none() {
            row.theme = Some(theme.clone());
        }
        row.disabled |= self.disabled;
        row
    }

    fn resolved_accessibility(&self) -> AccessibilityInfo {
        let mut info = self.accessibility.clone();
        if info.name.is_none() {
            info.name.clone_from(&self.title);
        }
        if info.description.is_none() {
            info.description.clone_from(&self.description);
        }
        info.disabled |= self.disabled;
        info
    }
}

impl IntoElement for SectionCard {
    type Element = AnyElement;

    fn into_element(mut self) -> AnyElement {
        let theme = surface_theme(self.theme.clone(), self.density);
        let tokens = &theme.tokens;
        let metrics = SettingsMetrics::from_theme(&theme);
        let info = self.resolved_accessibility();
        let dividers = self.item_dividers();
        let footer_divider = self.footer_divider();

        let mut card = div()
            .flex()
            .flex_col()
            .overflow_hidden()
            .rounded_token(tokens, Radius::Lg)
            .border_1()
            .border_color(theme.colors.get(SemanticColor::Border))
            .bg(theme.colors.get(SemanticColor::Surface));
        if self.elevated {
            card = card.shadow_theme(&theme, ShadowLevel::Sm);
        }

        if self.has_header() {
            let mut header = div()
                .flex()
                .flex_row()
                .items_center()
                .gap(metrics.column_gap)
                .px(metrics.row_padding_x)
                .py(metrics.row_padding_y);
            let text = heading(
                &theme,
                &metrics,
                self.title.as_ref(),
                self.description.as_ref(),
                TextSize::Md,
                self.disabled,
            );
            header = header.children(text);
            if let Some(action) = self.header_action.take() {
                header = header.child(div().flex_none().ml_auto().child(action));
            }
            card = card.child(header);
        }

        let items = std::mem::take(&mut self.items);
        for (item, divider_before) in items.into_iter().zip(dividers) {
            if divider_before {
                card = card.child(divider(&theme, &metrics));
            }
            card = match item {
                SectionItem::Row(row) => card.child(self.prepare_row(*row, &theme)),
                SectionItem::Element(element) => card.child(element),
            };
        }

        if let Some(footer) = self.footer.take() {
            if footer_divider {
                card = card.child(divider(&theme, &metrics));
            }
            card = card.child(
                div()
                    .px(metrics.row_padding_x)
                    .py(metrics.row_padding_y)
                    .child(footer),
            );
        }
        crate::accessibility::wrap_accessible(card.into_any_element(), info, None)
    }
}

/// One item inside a [`SettingGroup`].
enum GroupItem {
    Section(Box<SectionCard>),
    Element(AnyElement),
}

/// Titled stack of [`SectionCard`]s for one area of a settings page
/// (heading outside the surfaces, token gap between cards).
///
/// ```ignore
/// SettingGroup::new()
///     .title("Appearance")
///     .description("Colours, transparency and size.")
///     .section(SectionCard::new().row(SettingRow::new("theme", "Theme")))
/// ```
pub struct SettingGroup {
    theme: Option<Theme>,
    density: Option<Density>,
    title: Option<SharedString>,
    description: Option<SharedString>,
    header_action: Option<AnyElement>,
    items: Vec<GroupItem>,
    disabled: bool,
    accessibility: AccessibilityInfo,
}

impl std::fmt::Debug for SettingGroup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SettingGroup")
            .field("title", &self.title)
            .field("items", &self.items.len())
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl Default for SettingGroup {
    fn default() -> SettingGroup {
        SettingGroup::new()
    }
}

impl SettingGroup {
    /// New empty group.
    #[must_use]
    pub fn new() -> SettingGroup {
        SettingGroup {
            theme: None,
            density: None,
            title: None,
            description: None,
            header_action: None,
            items: Vec::new(),
            disabled: false,
            accessibility: AccessibilityInfo::for_role(SemanticRole::Group),
        }
    }

    /// Theme for colours/tokens (also handed to cards without their
    /// own theme).
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> SettingGroup {
        self.theme = Some(theme);
        self
    }

    /// Density override for the group, its cards and their rows.
    #[must_use]
    pub fn density(mut self, density: Density) -> SettingGroup {
        self.density = Some(density);
        self
    }

    /// Group heading (also the default accessible name).
    #[must_use]
    pub fn title(mut self, title: impl Into<SharedString>) -> SettingGroup {
        self.title = Some(title.into());
        self
    }

    /// Text under the group heading.
    #[must_use]
    pub fn description(mut self, description: impl Into<SharedString>) -> SettingGroup {
        self.description = Some(description.into());
        self
    }

    /// Trailing heading element (e.g. a "Restore defaults" button).
    #[must_use]
    pub fn header_action(mut self, action: impl IntoElement) -> SettingGroup {
        self.header_action = Some(action.into_any_element());
        self
    }

    /// Append a section card.
    #[must_use]
    pub fn section(mut self, section: SectionCard) -> SettingGroup {
        self.items.push(GroupItem::Section(Box::new(section)));
        self
    }

    /// Append an arbitrary child (notes, callouts, custom surfaces).
    #[must_use]
    pub fn child(mut self, child: impl IntoElement) -> SettingGroup {
        self.items
            .push(GroupItem::Element(child.into_any_element()));
        self
    }

    /// Disable every card added with [`section`](Self::section) and
    /// mute the heading.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> SettingGroup {
        self.disabled = disabled;
        self
    }

    /// Accessible name override (defaults to the title).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<SharedString>) -> SettingGroup {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(mut self, config: AccessibilityConfig) -> SettingGroup {
        self.accessibility.merge_config(&config);
        self
    }

    /// Hand the group's theme and disabled state down to a card.
    fn prepare_section(&self, mut section: SectionCard, theme: &Theme) -> SectionCard {
        if section.theme.is_none() {
            section.theme = Some(theme.clone());
        }
        section.disabled |= self.disabled;
        section
    }

    fn resolved_accessibility(&self) -> AccessibilityInfo {
        let mut info = self.accessibility.clone();
        if info.name.is_none() {
            info.name.clone_from(&self.title);
        }
        if info.description.is_none() {
            info.description.clone_from(&self.description);
        }
        info.disabled |= self.disabled;
        info
    }
}

impl IntoElement for SettingGroup {
    type Element = AnyElement;

    fn into_element(mut self) -> AnyElement {
        let theme = surface_theme(self.theme.clone(), self.density);
        let metrics = SettingsMetrics::from_theme(&theme);
        let info = self.resolved_accessibility();
        let mut column = div().flex().flex_col().gap(metrics.group_gap);
        let text = heading(
            &theme,
            &metrics,
            self.title.as_ref(),
            self.description.as_ref(),
            TextSize::Lg,
            self.disabled,
        );
        let action = self.header_action.take();
        if text.is_some() || action.is_some() {
            column = column.child(
                div()
                    .flex()
                    .flex_row()
                    .items_end()
                    .gap(metrics.column_gap)
                    .children(text)
                    .children(action.map(|action| div().flex_none().ml_auto().child(action))),
            );
        }
        let items = std::mem::take(&mut self.items);
        for item in items {
            column = match item {
                GroupItem::Section(section) => column.child(self.prepare_section(*section, &theme)),
                GroupItem::Element(element) => column.child(element),
            };
        }
        crate::accessibility::wrap_accessible(column.into_any_element(), info, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::px;

    fn theme_with(density: Density) -> Theme {
        Theme::dark().with_density(density)
    }

    #[test]
    fn metrics_follow_tokens() {
        let theme = theme_with(Density::Comfortable);
        let tokens = &theme.tokens;
        let metrics = SettingsMetrics::from_theme(&theme);
        assert_eq!(metrics.row_padding_x, tokens.spacing(4.0));
        assert_eq!(metrics.row_padding_y, tokens.spacing(3.0));
        assert_eq!(metrics.column_gap, tokens.spacing(3.0));
        assert_eq!(metrics.text_gap, tokens.spacing(0.5));
        assert_eq!(metrics.control_gap, tokens.spacing(2.0));
        assert_eq!(
            metrics.row_min_height,
            tokens.control_height(ControlSize::Md) + tokens.spacing(3.0)
        );
        assert_eq!(metrics.leading_slot, tokens.control_height(ControlSize::Sm));
        assert_eq!(metrics.icon_size, tokens.icon_size(IconSize::Md));
        assert_eq!(
            metrics.divider_width,
            tokens.border_width(BorderWidth::Thin)
        );
    }

    #[test]
    fn metrics_scale_with_density_except_divider() {
        let compact = SettingsMetrics::from_theme(&theme_with(Density::Compact));
        let comfortable = SettingsMetrics::from_theme(&theme_with(Density::Comfortable));
        let spacious = SettingsMetrics::from_theme(&theme_with(Density::Spacious));
        assert!(compact.row_min_height < comfortable.row_min_height);
        assert!(comfortable.row_min_height < spacious.row_min_height);
        assert!(compact.row_padding_x < comfortable.row_padding_x);
        assert!(compact.leading_slot < comfortable.leading_slot);
        assert!(compact.icon_size < comfortable.icon_size);
        assert_eq!(compact.divider_width, comfortable.divider_width);
        assert_eq!(spacious.divider_width, comfortable.divider_width);
    }

    #[test]
    fn metrics_follow_spacing_unit() {
        let mut theme = theme_with(Density::Comfortable);
        let base = SettingsMetrics::from_theme(&theme);
        theme.tokens.spacing_unit *= 2.0;
        let doubled = SettingsMetrics::from_theme(&theme);
        assert_eq!(doubled.row_padding_x, base.row_padding_x * 2.0);
        assert_eq!(doubled.column_gap, base.column_gap * 2.0);
    }

    #[test]
    fn content_inset_aligns_with_title() {
        let metrics = SettingsMetrics::from_theme(&theme_with(Density::Comfortable));
        assert_eq!(metrics.content_inset(false), metrics.row_padding_x);
        assert_eq!(
            metrics.content_inset(true),
            metrics.row_padding_x + metrics.leading_slot + metrics.column_gap
        );
        assert!(metrics.content_inset(true) > px(0.0));
    }

    #[test]
    fn surface_theme_applies_density_override() {
        let theme = surface_theme(
            Some(theme_with(Density::Comfortable)),
            Some(Density::Compact),
        );
        assert_eq!(theme.tokens.density, Density::Compact);
        let untouched = surface_theme(Some(theme_with(Density::Spacious)), None);
        assert_eq!(untouched.tokens.density, Density::Spacious);
    }

    #[test]
    fn row_accessibility_defaults_to_title_and_description() {
        let row = SettingRow::new("row", "Start with Windows").description("Launch at sign-in.");
        let info = row.resolved_accessibility();
        assert_eq!(info.role, SemanticRole::Group);
        assert_eq!(info.name.as_deref(), Some("Start with Windows"));
        assert_eq!(info.description.as_deref(), Some("Launch at sign-in."));
        assert!(!info.disabled);
        assert_eq!(info.expanded, None);
    }

    #[test]
    fn row_accessibility_overrides_win() {
        let row = SettingRow::new("row", "Opacity")
            .description("Visible text")
            .accessible_label("Bar opacity")
            .accessible_description("Percentage of the bar background")
            .disabled(true);
        let info = row.resolved_accessibility();
        assert_eq!(info.name.as_deref(), Some("Bar opacity"));
        assert_eq!(
            info.description.as_deref(),
            Some("Percentage of the bar background")
        );
        assert!(info.disabled);
    }

    #[test]
    fn row_without_detail_is_never_expanded() {
        let row = SettingRow::new("row", "Plain").expanded(true);
        assert!(!row.is_expandable());
        assert!(!row.is_expanded());
        assert!(!row.can_toggle());
    }

    #[test]
    fn controlled_expansion() {
        let collapsed = SettingRow::new("row", "Advanced").detail(div());
        assert!(collapsed.is_expandable());
        assert!(!collapsed.is_expanded());
        assert!(collapsed.can_toggle());
        assert_eq!(collapsed.disclosure_accessibility().expanded, Some(false));

        let open = SettingRow::new("row", "Advanced")
            .detail(div())
            .expanded(true);
        assert!(open.is_expanded());
        assert_eq!(open.disclosure_accessibility().expanded, Some(true));
    }

    #[test]
    fn handle_overrides_controlled_expansion() {
        let handle = CollapsibleHandle::new(true);
        let row = SettingRow::new("row", "Advanced")
            .detail(div())
            .expanded(false)
            .expanded_handle(handle.clone());
        assert!(row.is_expanded());
        handle.set_open(false);
        assert!(!row.is_expanded());
    }

    #[test]
    fn disabled_row_blocks_disclosure() {
        let row = SettingRow::new("row", "Advanced")
            .detail(div())
            .expanded(true)
            .disabled(true);
        assert!(row.is_disabled());
        assert!(row.is_expanded());
        assert!(!row.can_toggle());
    }

    #[test]
    fn handle_without_detail_is_not_expandable() {
        let row = SettingRow::new("row", "Advanced").expanded_handle(CollapsibleHandle::new(true));
        assert!(!row.is_expandable());
        assert!(!row.is_expanded());
        assert!(!row.can_toggle());
    }

    #[test]
    fn disclosure_label_defaults_and_overrides() {
        let row = SettingRow::new("row", "Taskbar").detail(div());
        assert_eq!(row.resolved_disclosure_label().as_ref(), "Taskbar details");
        let row = row.disclosure_label("More taskbar options");
        assert_eq!(
            row.resolved_disclosure_label().as_ref(),
            "More taskbar options"
        );
    }

    #[test]
    fn icon_and_leading_are_exclusive() {
        let row = SettingRow::new("row", "A")
            .leading(div())
            .icon(Icon::new(IconKind::Bell));
        assert!(row.icon.is_some());
        assert!(row.leading.is_none());
        assert!(row.has_leading());
        let row = row.leading(div());
        assert!(row.icon.is_none());
        assert!(row.has_leading());
        assert!(!SettingRow::new("row", "B").has_leading());
    }

    #[test]
    fn dividers_between_rows_without_header() {
        let card = SectionCard::new()
            .row(SettingRow::new("a", "A"))
            .row(SettingRow::new("b", "B"))
            .row(SettingRow::new("c", "C"));
        assert_eq!(card.len(), 3);
        assert_eq!(card.item_dividers(), vec![false, true, true]);
        assert!(!card.footer_divider());
    }

    #[test]
    fn header_adds_leading_divider() {
        let card = SectionCard::new()
            .title("Behaviour")
            .row(SettingRow::new("a", "A"))
            .row(SettingRow::new("b", "B"));
        assert_eq!(card.item_dividers(), vec![true, true]);
    }

    #[test]
    fn dividers_can_be_disabled() {
        let card = SectionCard::new()
            .title("Behaviour")
            .row(SettingRow::new("a", "A"))
            .row(SettingRow::new("b", "B"))
            .footer(div())
            .dividers(false);
        assert_eq!(card.item_dividers(), vec![false, false]);
        assert!(!card.footer_divider());
    }

    #[test]
    fn card_rows_batch_and_arbitrary_children() {
        let card = SectionCard::new()
            .rows([SettingRow::new("a", "A"), SettingRow::new("b", "B")])
            .child(div());
        assert_eq!(card.len(), 3);
        // Arbitrary children take part in divider placement like rows.
        assert_eq!(card.item_dividers(), vec![false, true, true]);
    }

    #[test]
    fn footer_divider_needs_preceding_content() {
        let lone = SectionCard::new().footer(div());
        assert!(!lone.footer_divider());
        let with_rows = SectionCard::new()
            .row(SettingRow::new("a", "A"))
            .footer(div());
        assert!(with_rows.footer_divider());
        let with_header = SectionCard::new().title("T").footer(div());
        assert!(with_header.footer_divider());
    }

    #[test]
    fn empty_card_has_no_dividers() {
        let card = SectionCard::new().title("Empty");
        assert!(card.is_empty());
        assert_eq!(card.item_dividers(), [] as [bool; 0]);
    }

    #[test]
    fn card_hands_theme_and_disabled_to_rows() {
        let compact = theme_with(Density::Compact);
        let card = SectionCard::new().disabled(true);
        let row = card.prepare_row(SettingRow::new("a", "A"), &compact);
        assert!(row.is_disabled());
        assert_eq!(
            row.theme.as_ref().map(|theme| theme.tokens.density),
            Some(Density::Compact)
        );

        let own = theme_with(Density::Spacious);
        let enabled_card = SectionCard::new();
        let row = enabled_card.prepare_row(SettingRow::new("b", "B").theme(own), &compact);
        assert!(!row.is_disabled());
        assert_eq!(
            row.theme.as_ref().map(|theme| theme.tokens.density),
            Some(Density::Spacious)
        );
    }

    #[test]
    fn card_accessibility() {
        let card = SectionCard::new()
            .title("Behaviour")
            .description("How the bar reacts.")
            .disabled(true);
        let info = card.resolved_accessibility();
        assert_eq!(info.role, SemanticRole::Group);
        assert_eq!(info.name.as_deref(), Some("Behaviour"));
        assert_eq!(info.description.as_deref(), Some("How the bar reacts."));
        assert!(info.disabled);
        let labelled = SectionCard::new()
            .title("Visible")
            .accessible_label("Hidden name");
        assert_eq!(
            labelled.resolved_accessibility().name.as_deref(),
            Some("Hidden name")
        );
    }

    #[test]
    fn group_hands_theme_and_disabled_to_sections() {
        let compact = theme_with(Density::Compact);
        let group = SettingGroup::new().title("Appearance").disabled(true);
        let section = group.prepare_section(SectionCard::new(), &compact);
        assert!(section.disabled);
        assert_eq!(
            section.theme.as_ref().map(|theme| theme.tokens.density),
            Some(Density::Compact)
        );
        let info = group.resolved_accessibility();
        assert_eq!(info.name.as_deref(), Some("Appearance"));
        assert!(info.disabled);
    }

    #[test]
    fn group_accessibility_label_override() {
        let group = SettingGroup::new()
            .title("Visible")
            .description("Visible description")
            .accessible_label("Hidden name");
        let info = group.resolved_accessibility();
        assert_eq!(info.role, SemanticRole::Group);
        assert_eq!(info.name.as_deref(), Some("Hidden name"));
        assert_eq!(info.description.as_deref(), Some("Visible description"));
        assert!(!info.disabled);
    }
}
