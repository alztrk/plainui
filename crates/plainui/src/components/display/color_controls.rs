//! Colour selection family: [`ColorSwatch`], [`ColorPalette`],
//! [`ColorInput`] and [`ColorPicker`], plus hex/RGB conversion
//! helpers. One `Hsla` value is the single source of truth;
//! `ColorPickerHandle` carries it between renders for
//! uncontrolled use.
//!
//! The picker edits hue with a slider-style track and saturation
//! through a slider, saturation/value through dedicated sliders
//! (see [`ColorPicker`]); hex text is editable through
//! [`ColorInput`]. All conversions go through the helpers here
//! so repeated round-trips do not drift.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, App, AppContext, Bounds, ClickEvent, Context, Div, Entity, Focusable, Hsla,
    InteractiveElement, IntoElement, MouseButton, ParentElement, Pixels, Point, Render, Rgba,
    Stateful, StatefulInteractiveElement, Styled, Window, canvas, div, point, px, size,
};

use crate::components::forms::text_input::TextInputState;
use crate::icons::{Icon, IconKind};
use crate::semantic::SemanticColor;
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};

/// Clamp an Hsla into the valid ranges (hue wraps into 0..1).
#[must_use]
pub fn normalize_color(color: Hsla) -> Hsla {
    Hsla {
        h: color.h.rem_euclid(1.0),
        s: color.s.clamp(0.0, 1.0),
        l: color.l.clamp(0.0, 1.0),
        a: color.a.clamp(0.0, 1.0),
    }
}

/// Format a colour as `#RRGGBB` (or `#RRGGBBAA` when alpha < 1).
#[must_use]
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Rgba channels from Hsla are in 0..=1, scaled by 255
pub fn format_hex_color(color: Hsla) -> String {
    let rgba: Rgba = color.into();
    if rgba.a < 0.999 {
        format!(
            "#{:02X}{:02X}{:02X}{:02X}",
            (rgba.r * 255.0).round() as u32,
            (rgba.g * 255.0).round() as u32,
            (rgba.b * 255.0).round() as u32,
            (rgba.a * 255.0).round() as u32
        )
    } else {
        format!(
            "#{:02X}{:02X}{:02X}",
            (rgba.r * 255.0).round() as u32,
            (rgba.g * 255.0).round() as u32,
            (rgba.b * 255.0).round() as u32
        )
    }
}

/// Parse `#RGB`, `#RRGGBB` or `#RRGGBBAA` (leading `#` optional).
#[must_use]
pub fn parse_hex_color(text: &str) -> Option<Hsla> {
    let digits = text.trim().strip_prefix('#').unwrap_or(text.trim());
    let expand = |pair: &str| u32::from_str_radix(pair, 16).ok();
    let (r, g, b, a) = match digits.len() {
        3 => {
            let mut it = digits.chars();
            let r = it.next()?.to_digit(16)?;
            let g = it.next()?.to_digit(16)?;
            let b = it.next()?.to_digit(16)?;
            (r * 17, g * 17, b * 17, 255)
        }
        6 => (
            expand(&digits[0..2])?,
            expand(&digits[2..4])?,
            expand(&digits[4..6])?,
            255,
        ),
        8 => (
            expand(&digits[0..2])?,
            expand(&digits[2..4])?,
            expand(&digits[4..6])?,
            expand(&digits[6..8])?,
        ),
        _ => return None,
    };
    Some(Hsla::from(gpui::Rgba {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a: a as f32 / 255.0,
    }))
}

/// Colour change handler receiving the new colour.
pub type ColorChangeHandler = Rc<dyn Fn(Hsla, &mut Window, &mut App) + 'static>;

/// Shared uncontrolled colour state for [`ColorPicker`].
#[derive(Clone, Debug)]
pub struct ColorPickerHandle {
    color: Rc<RefCell<Hsla>>,
}

impl ColorPickerHandle {
    /// New handle holding `color`.
    #[must_use]
    pub fn new(color: Hsla) -> ColorPickerHandle {
        ColorPickerHandle {
            color: Rc::new(RefCell::new(normalize_color(color))),
        }
    }

    /// Current colour.
    #[must_use]
    pub fn get(&self) -> Hsla {
        *self.color.borrow()
    }

    /// Set the colour.
    pub fn set(&self, color: Hsla) {
        *self.color.borrow_mut() = normalize_color(color);
    }
}

/// Colour preview square (checkerboard when fully transparent).
pub struct ColorSwatch {
    theme: Option<Theme>,
    color: Hsla,
    size: gpui::Pixels,
    selected: bool,
    disabled: bool,
}

impl std::fmt::Debug for ColorSwatch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ColorSwatch")
            .field("color", &self.color)
            .field("selected", &self.selected)
            .finish_non_exhaustive()
    }
}

impl ColorSwatch {
    /// New swatch showing `color` (default 24px).
    #[must_use]
    pub fn new(color: Hsla) -> ColorSwatch {
        ColorSwatch {
            theme: None,
            color: normalize_color(color),
            // 0 = unset: render falls back to tokens.spacing(6.0)
            // (24px at default density) so themed density flows.
            size: px(0.0),
            selected: false,
            disabled: false,
        }
    }

    /// Swatch edge size in px.
    #[must_use]
    pub fn size(mut self, size: gpui::Pixels) -> ColorSwatch {
        self.size = size.max(px(8.0));
        self
    }

    /// Selected ring (focus-ring colour outline).
    #[must_use]
    pub fn selected(mut self, selected: bool) -> ColorSwatch {
        self.selected = selected;
        self
    }

    /// Disabled presentation (dimmed).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> ColorSwatch {
        self.disabled = disabled;
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> ColorSwatch {
        self.theme = Some(theme);
        self
    }
}

impl IntoElement for ColorSwatch {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let size = if self.size == px(0.0) {
            tokens.spacing(6.0)
        } else {
            self.size
        };
        let mut color = self.color;
        if self.disabled {
            color.a *= 0.45;
        }
        let fill: AnyElement = if self.color.a < 0.02 {
            // Transparent: 2x2 checkerboard of sunken/white.
            let mut rows = div().flex().flex_col().w(size).h(size);
            for row in 0..2 {
                let mut cells = div().flex().flex_row().flex_1();
                for col in 0..2 {
                    let checker = (row + col) % 2 == 0;
                    cells = cells.child(div().flex_1().h_full().bg(if checker {
                        theme.colors.get(SemanticColor::Surface)
                    } else {
                        theme.colors.get(SemanticColor::SurfaceSunken)
                    }));
                }
                rows = rows.child(cells);
            }
            rows.into_any_element()
        } else {
            div().w(size).h(size).bg(color).into_any_element()
        };
        let mut swatch = div()
            .w(size)
            .h(size)
            .rounded_token(tokens, Radius::Sm)
            .border_1()
            .border_theme(
                &theme,
                if self.selected {
                    SemanticColor::FocusRing
                } else {
                    SemanticColor::Border
                },
            )
            .overflow_hidden()
            .child(fill);
        if self.selected {
            swatch = swatch.border_2();
        }
        let mut info = crate::accessibility::AccessibilityInfo::for_role(
            crate::accessibility::SemanticRole::Label,
        );
        info.name = Some(format_hex_color(self.color).into());
        if self.disabled {
            info.disabled = true;
        }
        crate::accessibility::wrap_accessible(swatch.into_any_element(), info, None)
    }
}

/// Grid of selectable colour swatches.
pub struct ColorPalette {
    theme: Option<Theme>,
    colors: Vec<Hsla>,
    selected: Option<Hsla>,
    swatch_size: gpui::Pixels,
    on_select: Option<ColorChangeHandler>,
}

impl Default for ColorPalette {
    fn default() -> Self {
        Self::new(Vec::new())
    }
}

impl ColorPalette {
    /// New palette over `colors`.
    #[must_use]
    pub fn new(colors: Vec<Hsla>) -> ColorPalette {
        ColorPalette {
            theme: None,
            colors,
            selected: None,
            // 0 = unset: render falls back to tokens.spacing(6.0).
            swatch_size: px(0.0),
            on_select: None,
        }
    }

    /// Currently selected colour (ring highlight).
    #[must_use]
    pub fn selected(mut self, color: Hsla) -> ColorPalette {
        self.selected = Some(normalize_color(color));
        self
    }

    /// Swatch size in px.
    #[must_use]
    pub fn swatch_size(mut self, size: gpui::Pixels) -> ColorPalette {
        self.swatch_size = size;
        self
    }

    /// Selection handler.
    #[must_use]
    pub fn on_select(
        mut self,
        handler: impl Fn(Hsla, &mut Window, &mut App) + 'static,
    ) -> ColorPalette {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> ColorPalette {
        self.theme = Some(theme);
        self
    }
}

impl IntoElement for ColorPalette {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let swatch_size = if self.swatch_size == px(0.0) {
            tokens.spacing(6.0)
        } else {
            self.swatch_size
        };
        let mut root = div()
            .flex()
            .flex_row()
            .flex_wrap()
            .gap(tokens.spacing(1.5))
            .max_w(tokens.spacing(80.0));
        let selected = self.selected;
        let on_select = self.on_select.clone();
        for (index, color) in self.colors.iter().enumerate() {
            let color = *color;
            let is_selected = selected.is_some_and(|s| colors_close(s, color));
            let mut cell = div()
                .id(("color-palette-cell", index))
                .cursor(gpui::CursorStyle::PointingHand)
                .child(
                    ColorSwatch::new(color)
                        .size(swatch_size)
                        .selected(is_selected)
                        .theme(theme.clone()),
                );
            if let Some(handler) = &on_select {
                let handler = handler.clone();
                cell = cell.on_click(move |_event: &ClickEvent, window, app| {
                    handler(color, window, app);
                });
            }
            root = root.child(cell);
        }
        root.into_any_element()
    }
}

fn colors_close(a: Hsla, b: Hsla) -> bool {
    (a.h - b.h).abs() < 0.004
        && (a.s - b.s).abs() < 0.004
        && (a.l - b.l).abs() < 0.004
        && (a.a - b.a).abs() < 0.004
}

/// Swatch + editable hex text field. The text field is
/// caller-owned (a `TextInputState` entity, like `Input`); Enter
/// parses the hex and fires `on_change` when valid.
pub struct ColorInput {
    theme: Option<Theme>,
    color: Hsla,
    input: Entity<TextInputState>,
    show_alpha: bool,
    on_change: Option<ColorChangeHandler>,
}

impl ColorInput {
    /// New colour input showing `color` with hex editor `input`.
    #[must_use]
    pub fn new(color: Hsla, input: Entity<TextInputState>) -> ColorInput {
        ColorInput {
            theme: None,
            color: normalize_color(color),
            input,
            show_alpha: false,
            on_change: None,
        }
    }

    /// Include the alpha byte in the hex text (`#RRGGBBAA`).
    #[must_use]
    pub fn show_alpha(mut self, show: bool) -> ColorInput {
        self.show_alpha = show;
        self
    }

    /// Change handler (fires with the parsed colour on a valid
    /// Enter; invalid text is ignored).
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(Hsla, &mut Window, &mut App) + 'static,
    ) -> ColorInput {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> ColorInput {
        self.theme = Some(theme);
        self
    }
}

/// HSLA picker: preview swatch, hex label, and hue /
/// saturation / lightness (and optional alpha) sliders.
/// Controlled (`new`) or uncontrolled (`uncontrolled` with a
/// [`ColorPickerHandle`]); `on_change` fires on every slider
/// movement with the full new colour.
pub struct ColorPicker {
    id: gpui::ElementId,
    theme: Option<Theme>,
    value: Hsla,
    handle: Option<ColorPickerHandle>,
    show_alpha: bool,
    initial: Hsla,
    on_change: Option<ColorChangeHandler>,
}

impl std::fmt::Debug for ColorPicker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ColorPicker")
            .field("color", &format_hex_color(self.value))
            .finish_non_exhaustive()
    }
}

impl ColorPicker {
    /// New controlled picker holding `value`.
    #[must_use]
    pub fn new(id: impl Into<gpui::ElementId>, value: Hsla) -> ColorPicker {
        ColorPicker {
            id: id.into(),
            theme: None,
            initial: normalize_color(value),
            value: normalize_color(value),
            handle: None,
            show_alpha: false,
            on_change: None,
        }
    }

    /// Uncontrolled picker backed by a shared handle.
    #[must_use]
    pub fn uncontrolled(id: impl Into<gpui::ElementId>, handle: ColorPickerHandle) -> ColorPicker {
        ColorPicker {
            id: id.into(),
            theme: None,
            initial: handle.get(),
            value: handle.get(),
            handle: Some(handle),
            show_alpha: false,
            on_change: None,
        }
    }

    /// Show the alpha slider.
    #[must_use]
    pub fn show_alpha(mut self, show: bool) -> ColorPicker {
        self.show_alpha = show;
        self
    }

    /// Change handler.
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(Hsla, &mut Window, &mut App) + 'static,
    ) -> ColorPicker {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> ColorPicker {
        self.theme = Some(theme);
        self
    }
}

impl IntoElement for ColorPicker {
    type Element = AnyElement;

    #[allow(
        clippy::too_many_lines,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )] // picker assembly in one pass; channel casts are 0..=255, grid counts are bounds px / 10px steps
    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let tokens = theme.tokens.clone();
        let current = match &self.handle {
            Some(handle) => handle.get(),
            None => self.value,
        };
        let base_id = self.id.clone();
        let commit = |next: Hsla,
                      handle: Option<&ColorPickerHandle>,
                      handler: Option<&ColorChangeHandler>,
                      window: &mut Window,
                      app: &mut App| {
            let next = normalize_color(next);
            if let Some(handle) = handle {
                handle.set(next);
            }
            if let Some(handler) = handler {
                handler(next, window, app);
            }
        };

        let mut rows = div()
            .flex()
            .flex_col()
            .gap(tokens.spacing(3.0))
            .w(tokens.spacing(70.0));

        let header = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(tokens.spacing(3.0))
            .child(
                ColorSwatch::new(current)
                    .size(tokens.spacing(10.0))
                    .theme(theme.clone()),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(tokens.spacing(0.5))
                    .child(
                        div()
                            .typography_token(
                                &tokens,
                                TextSize::Base,
                                Weight::SemiBold,
                                LineHeight::Snug,
                            )
                            .text_theme(&theme, SemanticColor::Foreground)
                            .child(format_hex_color(current)),
                    )
                    .child(
                        div()
                            .typography_token(
                                &tokens,
                                TextSize::Sm,
                                Weight::Normal,
                                LineHeight::Snug,
                            )
                            .text_theme(&theme, SemanticColor::MutedForeground)
                            .child({
                                let rgba: Rgba = current.into();
                                format!(
                                    "RGB {} {} {} · HSLA {:.0}° {:.0}% {:.0}% {:.0}%",
                                    (rgba.r * 255.0).round() as u32,
                                    (rgba.g * 255.0).round() as u32,
                                    (rgba.b * 255.0).round() as u32,
                                    current.h * 360.0,
                                    current.s * 100.0,
                                    current.l * 100.0,
                                    current.a * 100.0
                                )
                            }),
                    ),
            );
        // Copy / reset actions appended to the header row.
        let header = {
            let handle_copy = self.handle.clone();
            let on_change_copy = self.on_change.clone();
            let initial = self.initial;
            let current_for_copy = current;
            header
                .child(div().flex_1())
                .child(
                    crate::components::actions::button::Button::with_id(
                        (base_id.clone(), "copy"),
                        "Copy",
                    )
                    .size(crate::components::actions::button::ButtonSize::Sm)
                    .variant(crate::components::actions::button::ButtonVariant::Ghost)
                    .theme(theme.clone())
                    .on_click(move |_event, _window, app| {
                        app.write_to_clipboard(gpui::ClipboardItem::new_string(format_hex_color(
                            current_for_copy,
                        )));
                    }),
                )
                .child(
                    crate::components::actions::button::Button::with_id(
                        (base_id.clone(), "reset"),
                        "Reset",
                    )
                    .size(crate::components::actions::button::ButtonSize::Sm)
                    .variant(crate::components::actions::button::ButtonVariant::Ghost)
                    .theme(theme.clone())
                    .on_click(move |_event, window, app| {
                        commit_color(
                            initial,
                            handle_copy.as_ref(),
                            on_change_copy.as_ref(),
                            window,
                            app,
                        );
                    }),
                )
        };
        rows = rows.child(header);

        // Saturation/value field: smooth hue texture (cached per
        // hue/alpha bucket) with a marker at the current (s, v);
        // pointer drag moves the marker (pointer capture, released
        // on mouse-up) and commits repaint the picker immediately.
        {
            let (hue, sat, val) = hsla_to_hsv(current);
            let alpha = current.a;
            let bounds_sink: Rc<RefCell<Option<Bounds<Pixels>>>> = Rc::new(RefCell::new(None));
            let paint_sink = bounds_sink.clone();
            let texture_sink: SvTextureSink = Rc::new(RefCell::new(None));
            let prepaint_texture = texture_sink.clone();
            let paint_texture = texture_sink.clone();
            let checker_a = theme.colors.get(SemanticColor::SurfaceSunken);
            let checker_b = theme.colors.get(SemanticColor::Surface);
            let field = canvas(
                move |bounds: Bounds<Pixels>, _window, _cx| {
                    *paint_sink.borrow_mut() = Some(bounds);
                    *prepaint_texture.borrow_mut() = Some(sv_texture(hue, alpha));
                },
                move |bounds: Bounds<Pixels>, _state, window: &mut Window, _cx| {
                    if alpha < 0.999 {
                        // Transparency checkerboard under the field.
                        let step = 10.0_f32;
                        let cols_c = (f32::from(bounds.size.width) / step).ceil() as u32;
                        let rows_c = (f32::from(bounds.size.height) / step).ceil() as u32;
                        for iy in 0..rows_c {
                            for ix in 0..cols_c {
                                let color = if (ix + iy) % 2 == 0 {
                                    checker_a
                                } else {
                                    checker_b
                                };
                                window.paint_quad(gpui::fill(
                                    Bounds::new(
                                        point(
                                            bounds.left() + px(step * ix as f32),
                                            bounds.top() + px(step * iy as f32),
                                        ),
                                        size(px(step + 1.0), px(step + 1.0)),
                                    ),
                                    color,
                                ));
                            }
                        }
                    }
                    if let Some(texture) = paint_texture.borrow().clone() {
                        let _ = window.paint_image(
                            bounds,
                            bounds,
                            gpui::Corners::default(),
                            texture,
                            0,
                            false,
                        );
                    }
                    // Marker: dark halo, white ring and current-colour core. The
                    // centre is inset so the ring never clips on the field edge
                    // and stays legible over light and dark regions of the field.
                    let inset = px(MARKER_INSET);
                    let usable_w = (bounds.size.width - inset * 2.0).max(px(0.0));
                    let usable_h = (bounds.size.height - inset * 2.0).max(px(0.0));
                    let cxp = point(
                        bounds.left() + inset + usable_w * sat,
                        bounds.top() + inset + usable_h * (1.0 - val),
                    );
                    paint_marker(
                        window,
                        cxp,
                        hsv_to_hsla(hue, sat, val, alpha),
                    );
                },
            )
            .w(tokens.spacing(70.0))
            .h(tokens.spacing(35.0));

            let owner: Rc<str> = format!("color-picker-sv:{base_id:?}").into();
            let handle_down = self.handle.clone();
            let on_change_down = self.on_change.clone();
            let sink_down = bounds_sink.clone();
            let owner_down = owner.clone();
            let current_down = current;
            let apply_at = {
                let handle = handle_down.clone();
                let handler = on_change_down.clone();
                let sink = sink_down.clone();
                let owner_mv = owner_down.clone();
                move |position: Point<Pixels>, window: &mut Window, app: &mut App| {
                    let _ = &owner_mv;
                    if let Some(bounds) = *sink.borrow()
                        && bounds.size.width > px(0.0)
                        && bounds.size.height > px(0.0)
                    {
                        let inset = MARKER_INSET;
                        let usable_w =
                            (f32::from(bounds.size.width) - inset * 2.0).max(1.0);
                        let usable_h =
                            (f32::from(bounds.size.height) - inset * 2.0).max(1.0);
                        let s = ((f32::from(position.x - bounds.left()) - inset) / usable_w)
                            .clamp(0.0, 1.0);
                        let v = 1.0
                            - ((f32::from(position.y - bounds.top()) - inset) / usable_h)
                                .clamp(0.0, 1.0);
                        let next = hsv_to_hsla(hsla_to_hsv(current_down).0, s, v, current_down.a);
                        commit_color(next, handle.as_ref(), handler.as_ref(), window, app);
                    }
                }
            };
            let apply_move = {
                let apply_at_mv = apply_at.clone();
                let owner_mv = owner.clone();
                move |position: Point<Pixels>, window: &mut Window, app: &mut App| {
                    if crate::pointer_capture::is_owner(window, &owner_mv) {
                        apply_at_mv(position, window, app);
                    }
                }
            };
            let owner_up = owner.clone();
            let sv_area = div()
                .id((base_id.clone(), "sv"))
                .rounded_token(&tokens, Radius::Md)
                .border_1()
                .border_theme(&theme, SemanticColor::Border)
                .overflow_hidden()
                .cursor(gpui::CursorStyle::Crosshair)
                .child(field)
                .on_mouse_down(
                    MouseButton::Left,
                    move |event: &gpui::MouseDownEvent, window, app| {
                        if crate::pointer_capture::acquire(
                            window,
                            owner_down.to_string(),
                            |_window, _cx| {},
                        ) {
                            apply_at(event.position, window, app);
                        }
                    },
                )
                .on_mouse_move(move |event: &gpui::MouseMoveEvent, window, app| {
                    apply_move(event.position, window, app);
                })
                .on_mouse_up(
                    MouseButton::Left,
                    move |_event: &gpui::MouseUpEvent, window, _cx| {
                        let _ = crate::pointer_capture::release(window, &owner_up);
                    },
                )
                .on_mouse_up_out(
                    MouseButton::Left,
                    move |_event: &gpui::MouseUpEvent, window, _cx| {
                        let _ = crate::pointer_capture::release(window, &owner);
                    },
                );
            rows = rows.child(sv_area);
        }

        // Gradient track rows (hue spectrum / saturation / lightness /
        // alpha): cached 1px-tall textures stretched over the track,
        // circle marker, pointer-capture drag like the SV field.
        let bar_row = |label: &'static str,
                       id_suffix: &'static str,
                       kind: u8,
                       frac: f32,
                       base_id: gpui::ElementId,
                       theme: Theme,
                       tokens: crate::tokens::Tokens,
                       handle: Option<ColorPickerHandle>,
                       handler: Option<ColorChangeHandler>,
                       current: Hsla,
                       apply: Rc<dyn Fn(Hsla, f32) -> Hsla + 'static>|
         -> AnyElement {
            let bounds_sink: Rc<RefCell<Option<Bounds<Pixels>>>> = Rc::new(RefCell::new(None));
            let prepaint_sink = bounds_sink.clone();
            let texture_sink: SvTextureSink = Rc::new(RefCell::new(None));
            let prepaint_texture = texture_sink.clone();
            let paint_texture = texture_sink.clone();
            let mut checker_a = theme.colors.get(SemanticColor::MutedForeground);
            checker_a.a = 0.22;
            let checker_b = theme.colors.get(SemanticColor::Surface);
            let marker_color = current;
            let alpha_only = kind == BAR_KIND_ALPHA;
            let track = canvas(
                move |bounds: Bounds<Pixels>, _window, _cx| {
                    *prepaint_sink.borrow_mut() = Some(bounds);
                    *prepaint_texture.borrow_mut() = Some(bar_texture(kind, current));
                },
                move |bounds: Bounds<Pixels>, _state, window, _cx| {
                    if alpha_only {
                        let step = 8.0_f32;
                        let cols_c = (f32::from(bounds.size.width) / step).ceil() as u32;
                        let rows_c = (f32::from(bounds.size.height) / step).ceil() as u32;
                        for iy in 0..rows_c {
                            for ix in 0..cols_c {
                                let color = if (ix + iy) % 2 == 0 {
                                    checker_a
                                } else {
                                    checker_b
                                };
                                window.paint_quad(gpui::fill(
                                    Bounds::new(
                                        point(
                                            bounds.left() + px(step * ix as f32),
                                            bounds.top() + px(step * iy as f32),
                                        ),
                                        size(px(step + 1.0), px(step + 1.0)),
                                    ),
                                    color,
                                ));
                            }
                        }
                    }
                    if let Some(texture) = paint_texture.borrow().clone() {
                        let _ = window.paint_image(
                            bounds,
                            bounds,
                            gpui::Corners::default(),
                            texture,
                            0,
                            false,
                        );
                    }

                },
            )
            .w_full()
            .h_full();
            let owner: Rc<str> = format!("color-picker-bar-{id_suffix}:{base_id:?}").into();
            let handle_down = handle.clone();
            let on_change_down = handler.clone();
            let sink_down = bounds_sink.clone();
            let owner_down = owner.clone();
            let apply_at = {
                let apply = apply.clone();
                move |position: Point<Pixels>, window: &mut Window, app: &mut App| {
                    if let Some(bounds) = *sink_down.borrow()
                        && bounds.size.width > px(0.0)
                    {
                        let inset = MARKER_INSET;
                        let usable = (f32::from(bounds.size.width) - inset * 2.0).max(1.0);
                        let frac = ((f32::from(position.x - bounds.left()) - inset) / usable)
                            .clamp(0.0, 1.0);
                        let next = apply(current, frac);
                        commit_color(
                            next,
                            handle_down.as_ref(),
                            on_change_down.as_ref(),
                            window,
                            app,
                        );
                    }
                }
            };
            let apply_move = {
                let apply_at_mv = apply_at.clone();
                let owner_mv = owner.clone();
                move |position: Point<Pixels>, window: &mut Window, app: &mut App| {
                    if crate::pointer_capture::is_owner(window, &owner_mv) {
                        apply_at_mv(position, window, app);
                    }
                }
            };
            let owner_up = owner.clone();
            // Thumb lives on its own layer above the clipped trough so it can
            // overshoot the rounded track without being cut off.
            let thumb = canvas(
                |_, _, _| (),
                move |bounds: Bounds<Pixels>, _state, window, _cx| {
                    let inset = px(MARKER_INSET);
                    let usable = (bounds.size.width - inset * 2.0).max(px(0.0));
                    let cxp = bounds.left() + inset + usable * frac.clamp(0.0, 1.0);
                    let cyp = bounds.top() + bounds.size.height * 0.5;
                    paint_marker(window, point(cxp, cyp), marker_color);
                },
            )
            .absolute()
            .inset_0();
            let bar = div()
                .id((base_id.clone(), id_suffix))
                .relative()
                .flex_1()
                .min_w_0()
                .h(tokens.spacing(6.0))
                .cursor_pointer()
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded_full()
                        .border_1()
                        .border_theme(&theme, SemanticColor::Border)
                        .overflow_hidden()
                        .child(track),
                )
                .child(thumb)
                .on_mouse_down(
                    MouseButton::Left,
                    move |event: &gpui::MouseDownEvent, window, app| {
                        if crate::pointer_capture::acquire(
                            window,
                            owner_down.to_string(),
                            |_window, _cx| {},
                        ) {
                            apply_at(event.position, window, app);
                        }
                    },
                )
                .on_mouse_move(move |event: &gpui::MouseMoveEvent, window, app| {
                    apply_move(event.position, window, app);
                })
                .on_mouse_up(MouseButton::Left, move |_event, window, _cx| {
                    let _ = crate::pointer_capture::release(window, &owner_up);
                })
                .on_mouse_up_out(MouseButton::Left, move |_event, window, _cx| {
                    let _ = crate::pointer_capture::release(window, &owner);
                });
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(tokens.spacing(2.0))
                .child(
                    div()
                        .flex_none()
                        .w(tokens.spacing(20.0))
                        .typography_token(&tokens, TextSize::Sm, Weight::Medium, LineHeight::Snug)
                        .text_theme(&theme, SemanticColor::MutedForeground)
                        .child(label),
                )
                .child(bar)
                .into_any_element()
        };

        rows = rows.child(bar_row(
            "Hue",
            "hue",
            BAR_KIND_HUE,
            current.h,
            base_id.clone(),
            theme.clone(),
            tokens.clone(),
            self.handle.clone(),
            self.on_change.clone(),
            current,
            Rc::new(|base: Hsla, frac: f32| Hsla {
                h: frac.clamp(0.0, 1.0),
                ..base
            }),
        ));
        rows = rows.child(bar_row(
            "Saturation",
            "saturation",
            BAR_KIND_SATURATION,
            current.s,
            base_id.clone(),
            theme.clone(),
            tokens.clone(),
            self.handle.clone(),
            self.on_change.clone(),
            current,
            Rc::new(|base: Hsla, frac: f32| Hsla {
                s: frac.clamp(0.0, 1.0),
                ..base
            }),
        ));
        rows = rows.child(bar_row(
            "Lightness",
            "lightness",
            BAR_KIND_LIGHTNESS,
            current.l,
            base_id.clone(),
            theme.clone(),
            tokens.clone(),
            self.handle.clone(),
            self.on_change.clone(),
            current,
            Rc::new(|base: Hsla, frac: f32| Hsla {
                l: frac.clamp(0.0, 1.0),
                ..base
            }),
        ));
        if self.show_alpha {
            rows = rows.child(bar_row(
                "Alpha",
                "alpha",
                BAR_KIND_ALPHA,
                current.a,
                base_id.clone(),
                theme.clone(),
                tokens.clone(),
                self.handle.clone(),
                self.on_change.clone(),
                current,
                Rc::new(|base: Hsla, frac: f32| Hsla {
                    a: frac.clamp(0.0, 1.0),
                    ..base
                }),
            ));
        }

        let _ = commit;
        rows.into_any_element()
    }
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // channels are 0..=1 scaled by 255, like format_hex_color
fn byte_channel(value: f32) -> u32 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u32
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // fractions are 0..=1 scaled by 100
fn percent_value(value: f32) -> u32 {
    (value.clamp(0.0, 1.0) * 100.0).round() as u32
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // hue is normalized 0..1, scaled to degrees
fn hue_degrees(hue: f32) -> u32 {
    ((hue.rem_euclid(1.0) * 360.0).round() as u32) % 360
}

/// Dropdown color picker: a swatch trigger (current color + hex)
/// opening a popover with the full [`ColorPicker`] plus manual
/// HEX / RGB / HSLA entry fields. Entity-backed so the selected
/// color is readable (and settable) from outside at any time via
/// [`ColorPickerDropdownState::color`] / `set_color`, or kept in
/// sync through an optional shared [`ColorPickerHandle`].
pub struct ColorPickerDropdownState {
    color: Hsla,
    handle: Option<ColorPickerHandle>,
    theme: Option<Theme>,
    show_alpha: bool,
    on_change: Option<ColorChangeHandler>,
    hex_input: Entity<TextInputState>,
    rgb_inputs: [Entity<TextInputState>; 3],
    hsl_inputs: [Entity<TextInputState>; 4],
}

impl ColorPickerDropdownState {
    /// New dropdown holding `color` internally.
    #[must_use]
    pub fn new(cx: &mut Context<Self>, color: Hsla) -> Self {
        Self::build(cx, color, None)
    }

    /// New dropdown backed by a shared handle (the handle is the
    /// source of truth; external `handle.set` is reflected here).
    #[must_use]
    pub fn uncontrolled(cx: &mut Context<Self>, handle: ColorPickerHandle) -> Self {
        let color = handle.get();
        Self::build(cx, color, Some(handle))
    }

    fn build(cx: &mut Context<Self>, color: Hsla, handle: Option<ColorPickerHandle>) -> Self {
        let color = normalize_color(color);
        let weak = cx.weak_entity();
        let rgba: Rgba = color.into();
        let channel = |v: f32| byte_channel(v).to_string();
        let hex_input = {
            let weak = weak.clone();
            cx.new(|cx| {
                TextInputState::new(cx)
                    .placeholder("#RRGGBB")
                    .initial_value(format_hex_color(color))
                    .on_submit(move |value, window, app| {
                        let parsed = parse_hex_color(value);
                        let _ = weak.update(app, |this, cx| {
                            if let Some(parsed) = parsed {
                                this.commit_user_edit(parsed, window, cx);
                            } else {
                                let entity = this.hex_input.clone();
                                Self::revert_field(
                                    &entity,
                                    format_hex_color(this.color),
                                    window,
                                    cx,
                                );
                            }
                        });
                    })
            })
        };
        let mut make_rgb = |index: usize, value: f32| {
            let weak = weak.clone();
            cx.new(move |cx| {
                TextInputState::new(cx)
                    .placeholder(["R", "G", "B"][index])
                    .initial_value(channel(value))
                    .on_submit(move |_, window, app| {
                        let _ = weak.update(app, |this, cx| this.commit_rgb(window, cx));
                    })
            })
        };
        let rgb_inputs = [
            make_rgb(0, rgba.r),
            make_rgb(1, rgba.g),
            make_rgb(2, rgba.b),
        ];
        let hsl_values = [
            format!("{}", hue_degrees(color.h)),
            format!("{}%", percent_value(color.s)),
            format!("{}%", percent_value(color.l)),
            format!("{}%", percent_value(color.a)),
        ];
        let mut make_hsl = |index: usize, value: String| {
            let weak = weak.clone();
            cx.new(move |cx| {
                TextInputState::new(cx)
                    .placeholder(["0-360", "0%", "0%", "0%"][index])
                    .initial_value(value)
                    .on_submit(move |_, window, app| {
                        let _ = weak.update(app, |this, cx| this.commit_hsl(window, cx));
                    })
            })
        };
        let hsl_inputs = [
            make_hsl(0, hsl_values[0].clone()),
            make_hsl(1, hsl_values[1].clone()),
            make_hsl(2, hsl_values[2].clone()),
            make_hsl(3, hsl_values[3].clone()),
        ];
        Self {
            color,
            handle,
            theme: None,
            show_alpha: true,
            on_change: None,
            hex_input,
            rgb_inputs,
            hsl_inputs,
        }
    }

    /// Show the alpha slider/field (default `true` for the dropdown).
    #[must_use]
    pub fn show_alpha(mut self, show: bool) -> Self {
        self.show_alpha = show;
        self
    }

    /// Change handler fired on user edits (picker drags/sliders and
    /// manual field commits), not on programmatic `set_color`.
    #[must_use]
    pub fn on_change(mut self, handler: impl Fn(Hsla, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Self {
        self.theme = Some(theme);
        self
    }

    /// Currently selected color (handle-backed when a handle is set,
    /// so external handle writes are reflected immediately).
    #[must_use]
    pub fn color(&self) -> Hsla {
        self.handle
            .as_ref()
            .map_or(self.color, ColorPickerHandle::get)
    }

    /// Replace the selected color programmatically (updates the
    /// handle when backed by one; does not fire `on_change`, like
    /// `TextInputState::set_value`).
    pub fn set_color(&mut self, color: Hsla, cx: &mut Context<Self>) {
        self.color = normalize_color(color);
        if let Some(handle) = &self.handle {
            handle.set(self.color);
        }
        cx.notify();
    }

    fn commit_user_edit(&mut self, color: Hsla, window: &mut Window, cx: &mut Context<Self>) {
        self.color = normalize_color(color);
        if let Some(handle) = &self.handle {
            handle.set(self.color);
        }
        if let Some(handler) = &self.on_change {
            handler(self.color, window, cx);
        }
        cx.notify();
    }

    fn revert_field(
        entity: &Entity<TextInputState>,
        text: String,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        entity.update(cx, |state, inner_cx| {
            if state.set_value(text) {
                inner_cx.notify();
            }
        });
    }

    fn commit_rgb(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut channels = [0.0_f32; 3];
        for (index, entity) in self.rgb_inputs.iter().enumerate() {
            let text = entity.read(cx).value().trim();
            let Ok(value) = text.parse::<f32>() else {
                let entity = entity.clone();
                // Revert the offending field to the live color's channel.
                let rgba: Rgba = self.color.into();
                let live = [rgba.r, rgba.g, rgba.b][index];
                Self::revert_field(&entity, format!("{}", byte_channel(live)), window, cx);
                return;
            };
            channels[index] = value.clamp(0.0, 255.0) / 255.0;
        }
        let color = Hsla::from(Rgba {
            r: channels[0],
            g: channels[1],
            b: channels[2],
            a: self.color.a,
        });
        self.commit_user_edit(color, window, cx);
    }

    fn commit_hsl(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let texts: Vec<String> = self
            .hsl_inputs
            .iter()
            .map(|entity| entity.read(cx).value().trim().to_string())
            .collect();
        let parse = |text: &str| text.trim_end_matches('%').trim().parse::<f32>().ok();
        let Some(hue) = parse(&texts[0]) else {
            self.revert_hsl(0, window, cx);
            return;
        };
        let Some(saturation) = parse(&texts[1]) else {
            self.revert_hsl(1, window, cx);
            return;
        };
        let Some(lightness) = parse(&texts[2]) else {
            self.revert_hsl(2, window, cx);
            return;
        };
        let alpha = if self.show_alpha {
            let Some(alpha) = parse(&texts[3]) else {
                self.revert_hsl(3, window, cx);
                return;
            };
            alpha / 100.0
        } else {
            self.color.a
        };
        let color = Hsla {
            h: hue / 360.0,
            s: saturation / 100.0,
            l: lightness / 100.0,
            a: alpha,
        };
        self.commit_user_edit(color, window, cx);
    }

    fn revert_hsl(&self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let text = match index {
            0 => format!("{}", hue_degrees(self.color.h)),
            1 => format!("{}%", percent_value(self.color.s)),
            2 => format!("{}%", percent_value(self.color.l)),
            _ => format!("{}%", percent_value(self.color.a)),
        };
        let entity = self.hsl_inputs[index].clone();
        Self::revert_field(&entity, text, window, cx);
    }

    fn sync_inputs(&self, window: &Window, cx: &mut Context<Self>) {
        let rgba: Rgba = self.color.into();
        let fields: [(Entity<TextInputState>, String); 8] = [
            (self.hex_input.clone(), format_hex_color(self.color)),
            (
                self.rgb_inputs[0].clone(),
                format!("{}", byte_channel(rgba.r)),
            ),
            (
                self.rgb_inputs[1].clone(),
                format!("{}", byte_channel(rgba.g)),
            ),
            (
                self.rgb_inputs[2].clone(),
                format!("{}", byte_channel(rgba.b)),
            ),
            (
                self.hsl_inputs[0].clone(),
                format!("{}", hue_degrees(self.color.h)),
            ),
            (
                self.hsl_inputs[1].clone(),
                format!("{}%", percent_value(self.color.s)),
            ),
            (
                self.hsl_inputs[2].clone(),
                format!("{}%", percent_value(self.color.l)),
            ),
            (
                self.hsl_inputs[3].clone(),
                format!("{}%", percent_value(self.color.a)),
            ),
        ];
        for (entity, text) in fields {
            let focused = entity.read(cx).focus_handle(cx).is_focused(window);
            if !focused && entity.read(cx).value() != text {
                entity.update(cx, |state, inner_cx| {
                    if state.set_value(text) {
                        inner_cx.notify();
                    }
                });
            }
        }
    }
}

impl ColorPickerDropdownState {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // cell counts from positive bounds
    fn dropdown_trigger(&self, theme: &Theme, cx: &mut Context<Self>) -> Stateful<Div> {
        let tokens = &theme.tokens;
        let current = self.color;
        let checker_a = theme.colors.get(SemanticColor::SurfaceSunken);
        let checker_b = theme.colors.get(SemanticColor::Surface);
        div()
            .id(("color-picker-dropdown-trigger", cx.entity_id()))
            .flex()
            .flex_none()
            .items_center()
            .gap(tokens.spacing(2.5))
            .w(tokens.spacing(56.0))
            .px(tokens.spacing(2.5))
            .py(tokens.spacing(2.0))
            .rounded_token(tokens, Radius::Md)
            .border_1()
            .border_theme(theme, SemanticColor::Border)
            .bg(theme.colors.get(SemanticColor::Surface))
            .cursor_pointer()
            .child(
                div()
                    .relative()
                    .flex_none()
                    .w(tokens.spacing(6.0))
                    .h(tokens.spacing(6.0))
                    .rounded_token(tokens, Radius::Sm)
                    .border_1()
                    .border_theme(theme, SemanticColor::Border)
                    .overflow_hidden()
                    .child(
                        canvas(
                            |_bounds: Bounds<Pixels>, _window: &mut Window, _cx: &mut App| {},
                            move |bounds, _state, window, _cx| {
                                let step = 6.0_f32;
                                let cols_c = (f32::from(bounds.size.width) / step).ceil() as u32;
                                let rows_c = (f32::from(bounds.size.height) / step).ceil() as u32;
                                for iy in 0..rows_c {
                                    for ix in 0..cols_c {
                                        let color = if (ix + iy) % 2 == 0 {
                                            checker_a
                                        } else {
                                            checker_b
                                        };
                                        window.paint_quad(gpui::fill(
                                            Bounds::new(
                                                point(
                                                    bounds.left() + px(step * ix as f32),
                                                    bounds.top() + px(step * iy as f32),
                                                ),
                                                size(px(step + 1.0), px(step + 1.0)),
                                            ),
                                            color,
                                        ));
                                    }
                                }
                                window.paint_quad(gpui::fill(bounds, current));
                            },
                        )
                        .absolute()
                        .inset_0(),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_left()
                    .truncate()
                    .typography_token(tokens, TextSize::Sm, Weight::Medium, LineHeight::Snug)
                    .text_theme(theme, SemanticColor::Foreground)
                    .child(format_hex_color(current)),
            )
            .child(
                Icon::new(IconKind::ChevronDown)
                    .size(f32::from(tokens.icon_size(crate::tokens::IconSize::Sm)))
                    .semantic_color(SemanticColor::MutedForeground),
            )
    }

    fn manual_fields(&self, theme: &Theme) -> Div {
        let tokens = &theme.tokens;
        let field_label = |text: &'static str| {
            div()
                .flex_none()
                .w(tokens.spacing(10.0))
                .typography_token(tokens, TextSize::Sm, Weight::Medium, LineHeight::Snug)
                .text_theme(theme, SemanticColor::MutedForeground)
                .child(text)
        };
        let manual = div()
            .flex()
            .flex_col()
            .gap(tokens.spacing(2.0))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(tokens.spacing(2.0))
                    .child(field_label("Hex"))
                    .child(div().flex_1().min_w_0().child(self.hex_input.clone())),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(tokens.spacing(2.0))
                    .child(field_label("RGB"))
                    .child(div().flex_1().min_w_0().child(self.rgb_inputs[0].clone()))
                    .child(div().flex_1().min_w_0().child(self.rgb_inputs[1].clone()))
                    .child(div().flex_1().min_w_0().child(self.rgb_inputs[2].clone())),
            );
        let mut hsl_row = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(tokens.spacing(2.0))
            .child(field_label(if self.show_alpha { "HSLA" } else { "HSL" }))
            .child(div().flex_1().min_w_0().child(self.hsl_inputs[0].clone()))
            .child(div().flex_1().min_w_0().child(self.hsl_inputs[1].clone()))
            .child(div().flex_1().min_w_0().child(self.hsl_inputs[2].clone()));
        if self.show_alpha {
            hsl_row = hsl_row.child(div().flex_1().min_w_0().child(self.hsl_inputs[3].clone()));
        }
        manual.child(hsl_row)
    }
}

impl Render for ColorPickerDropdownState {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(handle) = &self.handle {
            self.color = handle.get();
        }
        self.sync_inputs(window, cx);
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let current = self.color;
        let weak = cx.entity().downgrade();
        let picker = ColorPicker::new(("color-picker-dropdown-picker", cx.entity_id()), current)
            .theme(theme.clone())
            .show_alpha(self.show_alpha)
            .on_change(move |next, window, app| {
                let _ = weak.update(app, |this, cx| this.commit_user_edit(next, window, cx));
            });
        let content = div()
            .flex()
            .flex_col()
            .gap(tokens.spacing(3.0))
            .w(tokens.spacing(80.0))
            .child(picker)
            .child(self.manual_fields(&theme));
        crate::components::overlay_components::Popover::new()
            .trigger(self.dropdown_trigger(&theme, cx))
            .content(content)
    }
}

/// Marker geometry shared by the SV field and the colour bars: the centre is
/// inset by half the halo so a thumb parked at either end never clips.
const MARKER_INSET: f32 = 10.0;

/// Paints the two-tone picker marker at `centre`.
fn paint_marker(window: &mut Window, centre: gpui::Point<Pixels>, core: Hsla) {
    let circle = |radius: f32, color: Hsla| {
        gpui::fill(
            Bounds::new(
                point(centre.x - px(radius), centre.y - px(radius)),
                size(px(radius * 2.0), px(radius * 2.0)),
            ),
            color,
        )
        .corner_radii(px(radius))
    };
    let dark = Hsla {
        h: 0.0,
        s: 0.0,
        l: 0.0,
        a: 0.45,
    };
    let light = Hsla {
        h: 0.0,
        s: 0.0,
        l: 1.0,
        a: 1.0,
    };
    window.paint_quad(circle(10.0, dark));
    window.paint_quad(circle(8.0, light));
    window.paint_quad(circle(5.0, core));
}

/// Hsla -> (hue, saturation, value), all 0..=1 (hue wraps).
fn hsla_to_hsv(color: Hsla) -> (f32, f32, f32) {
    let rgba: Rgba = color.into();
    let max = rgba.r.max(rgba.g).max(rgba.b);
    let min = rgba.r.min(rgba.g).min(rgba.b);
    let delta = max - min;
    let hue = if delta <= f32::EPSILON {
        0.0
    } else if (max - rgba.r).abs() <= f32::EPSILON {
        ((rgba.g - rgba.b) / delta).rem_euclid(6.0) / 6.0
    } else if (max - rgba.g).abs() <= f32::EPSILON {
        ((rgba.b - rgba.r) / delta + 2.0) / 6.0
    } else {
        ((rgba.r - rgba.g) / delta + 4.0) / 6.0
    };
    let saturation = if max <= f32::EPSILON {
        0.0
    } else {
        delta / max
    };
    (
        hue.rem_euclid(1.0),
        saturation.clamp(0.0, 1.0),
        max.clamp(0.0, 1.0),
    )
}

/// (hue, saturation, value, alpha) -> Hsla (all inputs 0..=1).
fn hsv_to_hsla(hue: f32, saturation: f32, value: f32, alpha: f32) -> Hsla {
    let sector = hue.rem_euclid(1.0) * 6.0;
    let chroma = value * saturation;
    let triangle = chroma * (1.0 - (sector % 2.0 - 1.0).abs());
    let base = value - chroma;
    let (red, green, blue) = if sector < 1.0 {
        (chroma, triangle, 0.0)
    } else if sector < 2.0 {
        (triangle, chroma, 0.0)
    } else if sector < 3.0 {
        (0.0, chroma, triangle)
    } else if sector < 4.0 {
        (0.0, triangle, chroma)
    } else if sector < 5.0 {
        (triangle, 0.0, chroma)
    } else {
        (chroma, 0.0, triangle)
    };
    Hsla::from(Rgba {
        r: red + base,
        g: green + base,
        b: blue + base,
        a: alpha.clamp(0.0, 1.0),
    })
}

/// SV-field texture resolution (display points at default density;
/// the GPU bilinear-samples it to the actual field bounds).
const SV_TEXTURE_W: u32 = 280;
const SV_TEXTURE_H: u32 = 140;
/// Bounded texture cache entries (hue degree × alpha byte keys).
const SV_TEXTURE_CACHE_MAX: usize = 32;

type SvTextureKey = (u16, u8);
type SvTextureCache = Vec<(SvTextureKey, Arc<gpui::RenderImage>)>;
type SvTextureSink = Rc<RefCell<Option<Arc<gpui::RenderImage>>>>;

thread_local! {
    static SV_TEXTURES: RefCell<SvTextureCache> = const { RefCell::new(Vec::new()) };
}

/// Smooth saturation/value plane for one hue/alpha bucket, cached
/// (FIFO eviction). Regeneration is one 280x140 HSV sweep; bucket
/// keys quantize hue to degrees and alpha to bytes, which is far
/// below visual discrimination on a 280px field.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // channels are 0..=1 scaled by 255, like format_hex_color
#[allow(clippy::cast_precision_loss)] // bucket indices only
fn sv_texture(hue: f32, alpha: f32) -> Arc<gpui::RenderImage> {
    let hue_bucket = (hue.rem_euclid(1.0) * 360.0).round() as u16 % 360;
    let alpha_bucket = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
    let key = (hue_bucket, alpha_bucket);
    SV_TEXTURES.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some((_, texture)) = cache.iter().find(|(k, _)| *k == key) {
            return texture.clone();
        }
        let hue = f32::from(hue_bucket) / 360.0;
        let alpha = f32::from(alpha_bucket) / 255.0;
        let mut image = image::RgbaImage::new(SV_TEXTURE_W, SV_TEXTURE_H);
        for y in 0..SV_TEXTURE_H {
            let v = 1.0 - (y as f32 + 0.5) / SV_TEXTURE_H as f32;
            for x in 0..SV_TEXTURE_W {
                let s = (x as f32 + 0.5) / SV_TEXTURE_W as f32;
                let rgba: Rgba = hsv_to_hsla(hue, s, v, alpha).into();
                image.put_pixel(
                    x,
                    y,
                    image::Rgba([
                        (rgba.r * 255.0).round() as u8,
                        (rgba.g * 255.0).round() as u8,
                        (rgba.b * 255.0).round() as u8,
                        (rgba.a * 255.0).round() as u8,
                    ]),
                );
            }
        }
        let texture = Arc::new(gpui::RenderImage::new(vec![image::Frame::new(image)]));
        cache.push((key, texture.clone()));
        if cache.len() > SV_TEXTURE_CACHE_MAX {
            cache.remove(0);
        }
        texture
    })
}

const BAR_KIND_HUE: u8 = 0;
const BAR_KIND_SATURATION: u8 = 1;
const BAR_KIND_LIGHTNESS: u8 = 2;
const BAR_KIND_ALPHA: u8 = 3;

type BarTextureKey = (u8, u16, u16, u16);
type BarTextureCache = Vec<(BarTextureKey, Arc<gpui::RenderImage>)>;

thread_local! {
    static BAR_TEXTURES: RefCell<BarTextureCache> = const { RefCell::new(Vec::new()) };
}

/// 1px-tall gradient strip for a picker track row, cached by
/// (kind, hue bucket, channel bucket, alpha bucket); the GPU
/// stretches it over the track bounds when painting.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // channels are 0..=1 scaled by 255, like format_hex_color
#[allow(clippy::cast_precision_loss)] // bucket indices only
fn bar_texture(kind: u8, current: Hsla) -> Arc<gpui::RenderImage> {
    let hue_bucket = (current.h.rem_euclid(1.0) * 360.0).round() as u16 % 360;
    let hue = f32::from(hue_bucket) / 360.0;
    let sat_bucket = (current.s.clamp(0.0, 1.0) * 255.0).round() as u16;
    let light_bucket = (current.l.clamp(0.0, 1.0) * 255.0).round() as u16;
    let alpha_bucket = (current.a.clamp(0.0, 1.0) * 255.0).round() as u8;
    let key = match kind {
        BAR_KIND_HUE => (kind, 0, 0, 255),
        BAR_KIND_SATURATION => (kind, hue_bucket, light_bucket, u16::from(alpha_bucket)),
        BAR_KIND_LIGHTNESS => (kind, hue_bucket, sat_bucket, u16::from(alpha_bucket)),
        _ => (kind, hue_bucket, sat_bucket, light_bucket),
    };
    BAR_TEXTURES.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some((_, texture)) = cache.iter().find(|(k, _)| *k == key) {
            return texture.clone();
        }
        let width = if kind == BAR_KIND_HUE { 360 } else { 256 };
        let sat = f32::from(sat_bucket) / 255.0;
        let light = f32::from(light_bucket) / 255.0;
        let alpha = f32::from(alpha_bucket) / 255.0;
        let mut image = image::RgbaImage::new(width, 1);
        for x in 0..width {
            let t = (x as f32 + 0.5) / width as f32;
            let color = match kind {
                BAR_KIND_HUE => Hsla {
                    h: t,
                    s: 1.0,
                    l: 0.5,
                    a: 1.0,
                },
                BAR_KIND_SATURATION => Hsla {
                    h: hue,
                    s: t,
                    l: light,
                    a: alpha,
                },
                BAR_KIND_LIGHTNESS => Hsla {
                    h: hue,
                    s: sat,
                    l: t,
                    a: alpha,
                },
                _ => Hsla { a: t, ..current },
            };
            let rgba: Rgba = color.into();
            image.put_pixel(
                x,
                0,
                image::Rgba([
                    (rgba.r * 255.0).round() as u8,
                    (rgba.g * 255.0).round() as u8,
                    (rgba.b * 255.0).round() as u8,
                    (rgba.a * 255.0).round() as u8,
                ]),
            );
        }
        let texture = Arc::new(gpui::RenderImage::new(vec![image::Frame::new(image)]));
        cache.push((key, texture.clone()));
        if cache.len() > 64 {
            cache.remove(0);
        }
        texture
    })
}

fn commit_color(
    next: Hsla,
    handle: Option<&ColorPickerHandle>,
    handler: Option<&ColorChangeHandler>,
    window: &mut Window,
    app: &mut App,
) {
    let next = normalize_color(next);
    if let Some(handle) = handle {
        handle.set(next);
    }
    if let Some(handler) = handler {
        handler(next, window, app);
    }
    // The picker is a stateless element: uncontrolled consumers rely
    // on this repaint to re-read the handle (marker, hex readout,
    // sliders), e.g. continuously while dragging the SV field.
    crate::motion::request_frame_coalesced(window);
}

impl IntoElement for ColorInput {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let tokens = theme.tokens.clone();
        let swatch = ColorSwatch::new(self.color)
            .size(tokens.control_height(crate::tokens::ControlSize::Md))
            .theme(theme.clone());
        let input = self.input.clone();
        let on_change = self.on_change.clone();
        let mut row = div()
            .id("color-input-root")
            .flex()
            .flex_row()
            .items_center()
            .gap(tokens.spacing(2.0))
            .child(swatch)
            .child(div().flex_1().child(self.input.clone()));
        if let Some(handler) = &on_change {
            let handler = handler.clone();
            row = row.on_key_down(move |event, window, app| {
                if event.keystroke.key == "enter" {
                    let text = input.read(app).value().to_string();
                    if let Some(color) = parse_hex_color(&text) {
                        handler(color, window, app);
                    }
                }
            });
        }
        row.into_any_element()
    }
}
