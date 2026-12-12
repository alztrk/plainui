//! Command & Interaction Engine: a named-command registry on
//! top of GPUI actions/keybindings and the Semantic Action
//! Engine.
//!
//! Commands are registered once (`register`, upsert semantics)
//! with metadata (id/title/category/keybinding/enabled) and a
//! handler. Dispatch is one code path for every input kind —
//! menu/button clicks ([`command_button`](crate::command::command_button)), keyboard (each
//! keybinding binds the single payload action
//! [`InvokePlainUiCommand`](crate::command::InvokePlainUiCommand); `bind_keys` wires them), programmatic
//! `dispatch(..)`, and semantic invocation on command buttons.
//! Enablement is runtime state (`set_enabled` overrides the
//! registered default); disabled or unknown commands return
//! typed [`CommandError`](crate::command::CommandError)s, never panics. TOML `[commands.<id>]`
//! overrides (title/enabled/keybinding) apply at registration
//! against the active config.
//!
//! ```rust
//! # use plainui::command::{Command, CommandRegistry};
//! # use plainui::gpui::{App, Window};
//! # fn demo(window: &mut Window, cx: &mut App) -> Result<(), plainui::command::CommandError> {
//! let registry = CommandRegistry::new();
//! registry.register(
//!     Command::new("demo.increment", "Increment")
//!         .category("Demo")
//!         .keybinding("ctrl-plus"),
//!     |_window, _cx| { /* ... */ },
//! );
//! registry.bind_keys(cx); // returns skipped invalid specs
//! registry.dispatch("demo.increment", window, cx)?;
//! # Ok(())
//! # }
//! ```

use gpui::{AnyElement, App, AppContext, ElementId, IntoElement, KeyBinding, Window};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Errors returned by command registration/dispatch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandError {
    /// No command with this id is registered.
    UnknownCommand(String),
    /// The command exists but is disabled.
    Disabled(String),
    /// The handler itself returned an error.
    HandlerFailed(&'static str, String),
}

impl core::fmt::Display for CommandError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            CommandError::UnknownCommand(id) => write!(f, "unknown command {id:?}"),
            CommandError::Disabled(id) => write!(f, "command {id:?} is disabled"),
            CommandError::HandlerFailed(id, message) => {
                write!(f, "command {id:?} failed: {message}")
            }
        }
    }
}

impl std::error::Error for CommandError {}

/// Command handler (fallible form).
pub type CommandHandler = Rc<dyn Fn(&mut Window, &mut App) -> Result<(), CommandError> + 'static>;

/// Command metadata (static data; handlers live in the registry).
#[derive(Clone, Debug, PartialEq)]
pub struct Command {
    /// Stable id (`"namespace.action"` by convention).
    pub id: &'static str,
    /// Human-readable title (menus/palettes).
    pub title: String,
    /// Grouping category (palettes/menus).
    pub category: &'static str,
    /// Keystroke spec (`"ctrl-shift-p"`, chords space-separated).
    pub keybinding: Option<&'static str>,
    /// Keymap context predicate for the binding, when scoped.
    pub key_context: Option<&'static str>,
    /// Default enabled state (runtime overrides live in the registry).
    pub enabled: bool,
}

impl Command {
    /// New command with `id` and `title` (enabled, no keybinding).
    #[must_use]
    pub fn new(id: &'static str, title: impl Into<String>) -> Command {
        Command {
            id,
            title: title.into(),
            category: "",
            keybinding: None,
            key_context: None,
            enabled: true,
        }
    }

    /// Palette/menu category.
    #[must_use]
    pub const fn category(mut self, category: &'static str) -> Command {
        self.category = category;
        self
    }

    /// Keystroke spec bound by `CommandRegistry::bind_keys`.
    #[must_use]
    pub const fn keybinding(mut self, keybinding: &'static str) -> Command {
        self.keybinding = Some(keybinding);
        self
    }

    /// Keymap context predicate scoping the keybinding.
    #[must_use]
    pub const fn key_context(mut self, context: &'static str) -> Command {
        self.key_context = Some(context);
        self
    }

    /// Default enabled state.
    #[must_use]
    pub const fn enabled(mut self, enabled: bool) -> Command {
        self.enabled = enabled;
        self
    }
}

/// TOML/config metadata override for a registered command id
/// (`[commands.<id>]`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommandOverride {
    /// Replacement title.
    pub title: Option<String>,
    /// Replacement enabled default.
    pub enabled: Option<bool>,
    /// Replacement keybinding spec.
    pub keybinding: Option<String>,
}

struct CommandEntry {
    command: Command,
    handler: CommandHandler,
    enabled_override: Option<bool>,
}

/// Named command registry.
///
/// A registry is a cheap `Rc` share: clone it to wire the same
/// registry into menus, buttons and keybindings. The global
/// convenience instance behind the free functions
/// ([`register_command`]/[`dispatch_command`]/[`global_registry`])
/// is created lazily per thread (GPUI apps are single-threaded
/// on the UI thread); scoped registries are preferred in tests
/// and multi-window apps that need isolation.
#[derive(Clone, Default)]
pub struct CommandRegistry {
    inner: Rc<RefCell<HashMap<&'static str, CommandEntry>>>,
}

impl std::fmt::Debug for CommandRegistry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CommandRegistry")
            .field("commands", &self.inner.borrow().len())
            .finish()
    }
}

impl CommandRegistry {
    /// New empty registry.
    #[must_use]
    pub fn new() -> CommandRegistry {
        CommandRegistry::default()
    }

    /// Register (or replace) a command with an infallible handler.
    /// Active-config `[commands.<id>]` overrides apply first.
    pub fn register(&self, command: Command, handler: impl Fn(&mut Window, &mut App) + 'static) {
        self.register_fallible(command, move |window, cx| {
            handler(window, cx);
            Ok(())
        });
    }

    /// Register (or replace) a command with a fallible handler.
    pub fn register_fallible(
        &self,
        command: Command,
        handler: impl Fn(&mut Window, &mut App) -> Result<(), CommandError> + 'static,
    ) {
        let command = Self::apply_config_override(command);
        self.inner.borrow_mut().insert(
            command.id,
            CommandEntry {
                command,
                handler: Rc::new(handler),
                enabled_override: None,
            },
        );
    }

    fn apply_config_override(mut command: Command) -> Command {
        if let Some(overrides) = crate::config::current().command_named(command.id) {
            if let Some(title) = overrides.title {
                command.title = title;
            }
            if let Some(enabled) = overrides.enabled {
                command.enabled = enabled;
            }
            // TOML keybindings are owned strings; the command
            // metadata keeps &'static specs, so TOML keybindings
            // are applied at bind time from the stored override
            // (see `effective_keybinding`).
            if overrides.keybinding.is_some() {
                let _ = &overrides.keybinding;
            }
        }
        command
    }

    /// Effective keybinding spec for `id` (TOML override wins).
    fn effective_keybinding(entry: &CommandEntry) -> Option<String> {
        if let Some(overrides) = crate::config::current().command_named(entry.command.id)
            && let Some(keybinding) = overrides.keybinding
        {
            return Some(keybinding);
        }
        entry.command.keybinding.map(ToString::to_string)
    }

    /// Apply every `[commands.*]` override from `config` to the
    /// registered commands. Unknown ids are returned (in sorted
    /// order) so callers can surface configuration mistakes.
    #[must_use]
    pub fn apply_overrides(&self, config: &crate::config::PlainUIConfig) -> Vec<String> {
        let mut unknown = Vec::new();
        let mut entries = self.inner.borrow_mut();
        for (id, overrides) in &config.commands {
            match entries.get_mut(id.as_str()) {
                Some(entry) => {
                    if let Some(title) = &overrides.title {
                        entry.command.title.clone_from(title);
                    }
                    if let Some(enabled) = overrides.enabled {
                        entry.command.enabled = enabled;
                    }
                }
                None => unknown.push(id.clone()),
            }
        }
        unknown.sort();
        unknown
    }

    /// Unregister a command. Returns whether it existed.
    #[must_use]
    pub fn unregister(&self, id: &str) -> bool {
        self.inner.borrow_mut().remove(id).is_some()
    }

    /// Metadata for `id`, when registered.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<Command> {
        self.inner
            .borrow()
            .get(id)
            .map(|entry| entry.command.clone())
    }

    /// Whether `id` is registered.
    #[must_use]
    pub fn contains(&self, id: &str) -> bool {
        self.inner.borrow().contains_key(id)
    }

    /// Number of registered commands.
    #[must_use]
    pub fn len(&self) -> usize {
        self.inner.borrow().len()
    }

    /// Whether the registry is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.inner.borrow().is_empty()
    }

    /// Effective enablement (runtime override wins over the
    /// registered default). Unknown ids report `false`.
    #[must_use]
    pub fn is_enabled(&self, id: &str) -> bool {
        match self.inner.borrow().get(id) {
            Some(entry) => entry.enabled_override.unwrap_or(entry.command.enabled),
            None => false,
        }
    }

    /// Effective keybinding spec for `id` (TOML override wins),
    /// when registered and bound.
    #[must_use]
    pub fn keybinding_of(&self, id: &str) -> Option<String> {
        let entries = self.inner.borrow();
        entries.get(id).and_then(Self::effective_keybinding)
    }

    /// Runtime enablement override. Returns whether the command exists.
    #[must_use]
    pub fn set_enabled(&self, id: &str, enabled: bool) -> bool {
        match self.inner.borrow_mut().get_mut(id) {
            Some(entry) => {
                entry.enabled_override = Some(enabled);
                true
            }
            None => false,
        }
    }

    /// All commands, sorted by (category, title, id).
    #[must_use]
    pub fn list(&self) -> Vec<Command> {
        let mut commands: Vec<Command> = self
            .inner
            .borrow()
            .values()
            .map(|entry| entry.command.clone())
            .collect();
        commands.sort_by(|a, b| {
            a.category
                .cmp(b.category)
                .then_with(|| a.title.cmp(&b.title))
                .then_with(|| a.id.cmp(b.id))
        });
        commands
    }

    /// Dispatch a command by id through the one handler path.
    /// # Errors
    ///
    /// Returns [`CommandError::UnknownCommand`] when no command is registered
    /// under `id`, [`CommandError::Disabled`] when the command is disabled, or
    /// the handler's own error.
    pub fn dispatch(
        &self,
        id: &str,
        window: &mut Window,
        cx: &mut App,
    ) -> Result<(), CommandError> {
        let (handler, enabled) = {
            let entries = self.inner.borrow();
            match entries.get(id) {
                Some(entry) => (
                    entry.handler.clone(),
                    entry.enabled_override.unwrap_or(entry.command.enabled),
                ),
                None => return Err(CommandError::UnknownCommand(id.to_string())),
            }
        };
        if !enabled {
            return Err(CommandError::Disabled(id.to_string()));
        }
        handler(window, cx)
    }

    /// Bind every command keybinding into the GPUI keymap as
    /// [`InvokePlainUiCommand`](crate::command::InvokePlainUiCommand) payloads. Invalid keystroke
    /// specs or key-context predicates are skipped and returned (sorted)
    /// instead of panicking. Call once after registration: GPUI has
    /// no keybinding-removal API, so re-registering a changed
    /// keybinding needs a re-bind (later bindings win in
    /// practice; document your call order).
    pub fn bind_keys(&self, cx: &mut App) -> Vec<String> {
        let mut skipped = Vec::new();
        let mut bindings: Vec<KeyBinding> = Vec::new();
        let entries: Vec<(&'static str, Option<String>, Option<&'static str>)> = self
            .inner
            .borrow()
            .values()
            .map(|entry| {
                (
                    entry.command.id,
                    Self::effective_keybinding(entry),
                    entry.command.key_context,
                )
            })
            .collect();
        for (id, keybinding, context) in entries {
            let Some(spec) = keybinding else { continue };
            if !valid_keystroke_spec(&spec, cx) {
                skipped.push(format!("{id}: invalid keybinding {spec:?}"));
                continue;
            }
            // 0.3.0: dynamic keybinding specs load through
            // `KeyBinding::load` (resolves `secondary-` against the
            // host OS); `KeyBinding::new` requires `&'static str`.
            let context_predicate = match context {
                Some(context) => match gpui::KeyBindingContextPredicate::parse(context) {
                    Ok(predicate) => Some(Rc::new(predicate)),
                    Err(err) => {
                        skipped.push(format!("{id}: invalid key context {context:?}: {err}"));
                        continue;
                    }
                },
                None => None,
            };
            match KeyBinding::load(
                &spec,
                Box::new(InvokePlainUiCommand { id: id.to_string() }),
                context_predicate,
                false,
                None,
                cx,
            ) {
                Ok(binding) => bindings.push(binding),
                Err(err) => {
                    skipped.push(format!("{id}: invalid keybinding {spec:?}: {err}"));
                }
            }
        }
        if !bindings.is_empty() {
            cx.bind_keys(bindings);
        }
        skipped.sort();
        skipped
    }

    /// Fuzzy palette query over registered commands: subsequence
    /// match (case-insensitive) against title, then id, then
    /// category; ranked prefix > word-boundary > subsequence.
    /// Empty query lists everything (sorted like [`Self::list`]).
    #[must_use]
    pub fn query(&self, text: &str) -> Vec<Command> {
        let needle = text.trim().to_lowercase();
        let mut scored: Vec<(u32, Command)> = Vec::new();
        for command in self.list() {
            let haystacks = [
                command.title.to_lowercase(),
                command.id.to_lowercase(),
                command.category.to_lowercase(),
            ];
            let mut best = u32::MAX;
            for haystack in &haystacks {
                if needle.is_empty() {
                    best = 0;
                    break;
                }
                if haystack.starts_with(&needle) {
                    best = 0;
                } else if haystack
                    .split(|c: char| !c.is_alphanumeric())
                    .any(|word| word.starts_with(&needle))
                {
                    best = best.min(1);
                } else if is_subsequence(&needle, haystack) {
                    best = best.min(2);
                }
            }
            if best != u32::MAX {
                scored.push((best, command));
            }
        }
        scored.sort_by(|a, b| {
            a.0.cmp(&b.0)
                .then_with(|| a.1.title.cmp(&b.1.title))
                .then_with(|| a.1.id.cmp(b.1.id))
        });
        scored.into_iter().map(|(_, command)| command).collect()
    }
}

fn is_subsequence(needle: &str, haystack: &str) -> bool {
    let mut chars = haystack.chars();
    for wanted in needle.chars() {
        match chars.by_ref().find(|c| *c == wanted) {
            Some(_) => {}
            None => return false,
        }
    }
    true
}

fn valid_keystroke_spec(spec: &str, cx: &App) -> bool {
    !spec.trim().is_empty()
        && spec
            .split_whitespace()
            .all(|token| gpui::Keystroke::parse_with_os(token, cx.platform_info().os).is_ok())
}

thread_local! {
    static GLOBAL_REGISTRY: RefCell<Option<CommandRegistry>> = const { RefCell::new(None) };
}

/// The lazily-created global registry behind the free functions.
#[must_use]
pub fn global_registry() -> CommandRegistry {
    GLOBAL_REGISTRY.with(|registry| {
        let mut slot = registry.borrow_mut();
        if slot.is_none() {
            *slot = Some(CommandRegistry::new());
        }
        match slot.as_ref() {
            Some(existing) => existing.clone(),
            None => CommandRegistry::new(),
        }
    })
}

/// Register a command in the global registry (upsert).
pub fn register_command(command: Command, handler: impl Fn(&mut Window, &mut App) + 'static) {
    global_registry().register(command, handler);
}

/// Dispatch a command in the global registry.
/// # Errors
///
/// Returns the same errors as [`CommandRegistry::dispatch`]: an unknown
/// or disabled command id, or the handler's own error.
pub fn dispatch_command(id: &str, window: &mut Window, cx: &mut App) -> Result<(), CommandError> {
    global_registry().dispatch(id, window, cx)
}

/// GPUI payload action carrying a command id. One action type
/// serves every dynamic command: keybindings bind payloads via
/// `CommandRegistry::bind_keys`, and element/app listeners
/// receive `InvokePlainUiCommand` wherever they attach
/// `.on_action::<InvokePlainUiCommand>(..)`. JSON construction
/// is disabled (`no_json`): ids are not a keymap-file format.
#[derive(Clone, Debug, Default, PartialEq, gpui::Action)]
#[action(namespace = plainui_command, no_json)]
pub struct InvokePlainUiCommand {
    /// Command id (`"namespace.action"`).
    pub id: String,
}

/// Install the global app-level listener forwarding
/// [`InvokePlainUiCommand`](crate::command::InvokePlainUiCommand) actions to the global registry
/// (dispatching in the active window). Call once at app init.
pub fn install_global_listener(cx: &mut App) {
    cx.on_action(|action: &InvokePlainUiCommand, app: &mut App| {
        if let Some(handle) = app.active_window() {
            let id = action.id.clone();
            let _ = app.update_window(handle, |_view, window, app| {
                let _ = dispatch_command(&id, window, app);
            });
        }
    });
}

/// A button that dispatches `id` from `registry` on click
/// (semantic `Invoke` runs the same path). Unknown or disabled
/// commands render disabled; the keybinding spec (when any)
/// shows in the tooltip. `element_id` must be unique among
/// siblings (one button per element id).
pub fn command_button(
    registry: &CommandRegistry,
    id: &'static str,
    element_id: impl Into<ElementId>,
) -> AnyElement {
    let command = registry.get(id);
    let (label, enabled, hint) = match &command {
        Some(command) => (
            command.title.clone(),
            registry.is_enabled(id),
            registry
                .inner
                .borrow()
                .get(id)
                .and_then(CommandRegistry::effective_keybinding),
        ),
        None => (id.to_string(), false, None),
    };
    let on_click_registry = registry.clone();
    let mut button = crate::components::button::Button::with_id(element_id, label.clone())
        .disabled(!enabled)
        .on_click(move |_event, window, cx| {
            let _ = on_click_registry.dispatch(id, window, cx);
        });
    if let Some(hint) = hint {
        button = button.tooltip(format!("{label} ({hint})"));
    }
    let mut info = crate::accessibility::AccessibilityInfo::for_role(
        crate::accessibility::SemanticRole::Button,
    );
    info.name = Some(label.into());
    info.disabled = !enabled;
    let semantic_registry = registry.clone();
    let handler: crate::semantic_actions::SemanticActionHandler =
        Rc::new(move |action, _bounds, window, cx| {
            use crate::semantic_actions::SemanticAction;
            match action {
                SemanticAction::Invoke | SemanticAction::Custom(_) => {
                    match semantic_registry.dispatch(id, window, cx) {
                        Ok(()) => Ok(()),
                        Err(CommandError::Disabled(_)) => {
                            Err(crate::semantic_actions::ActionError::Disabled)
                        }
                        Err(CommandError::UnknownCommand(_)) => {
                            Err(crate::semantic_actions::ActionError::NotRegistered)
                        }
                        Err(CommandError::HandlerFailed(..)) => {
                            Err(crate::semantic_actions::ActionError::Unsupported)
                        }
                    }
                }
                _ => Err(crate::semantic_actions::ActionError::Unsupported),
            }
        });
    crate::accessibility::wrap_accessible_with_actions(
        button.into_any_element(),
        info,
        None,
        handler,
    )
}
