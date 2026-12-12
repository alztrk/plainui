//! Routing: pattern matching over paths + a history router on
//! a reactive [`Signal`].
//!
//! Patterns are `/`-separated segments: literals must match
//! exactly, `:param` captures one segment, and a trailing `*`
//! captures the remaining path (possibly empty). Query strings
//! (`?a=1&b=2`) parse into ordered pairs; `%XX` escapes decode
//! in segments and query values (`+` decodes to space in query
//! values only, per form encoding).
//!
//! [`Router`] owns a back/forward history stack and publishes
//! the current path as a `Signal<String>` — views bind with
//! `Signal::bind_view`, and persistence reuses the same signal
//! (see `crate::persistence::persist_router`).

use crate::reactive::Signal;
use gpui::App;
use std::cell::RefCell;
use std::rc::Rc;

/// Errors returned by router navigation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RouteError {
    /// A registered guard rejected the transition.
    GuardRejected {
        /// Path navigated from.
        from: String,
        /// Path navigated to.
        to: String,
    },
}

impl core::fmt::Display for RouteError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            RouteError::GuardRejected { from, to } => {
                write!(f, "navigation from {from:?} to {to:?} rejected by a guard")
            }
        }
    }
}

impl std::error::Error for RouteError {}

/// Result of matching a pattern against a path.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RouteMatch {
    /// Captured `:param` segments, in order.
    pub params: Vec<(String, String)>,
    /// Query pairs, in order (duplicates preserved).
    pub query: Vec<(String, String)>,
}

impl RouteMatch {
    /// First value captured for `name`, when present.
    #[must_use]
    pub fn param(&self, name: &str) -> Option<&str> {
        self.params
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    /// First query value for `key`, when present.
    #[must_use]
    pub fn query_value(&self, key: &str) -> Option<&str> {
        self.query
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, value)| value.as_str())
    }
}

fn percent_decode(input: &str, plus_as_space: bool) -> String {
    let bytes = input.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'%' if index + 2 < bytes.len() => {
                let hex = |byte: u8| -> Option<u8> {
                    match byte {
                        b'0'..=b'9' => Some(byte - b'0'),
                        b'a'..=b'f' => Some(byte - b'a' + 10),
                        b'A'..=b'F' => Some(byte - b'A' + 10),
                        _ => None,
                    }
                };
                if let (Some(high), Some(low)) = (hex(bytes[index + 1]), hex(bytes[index + 2])) {
                    out.push((high << 4) | low);
                    index += 3;
                } else {
                    out.push(bytes[index]);
                    index += 1;
                }
            }
            b'+' if plus_as_space => {
                out.push(b' ');
                index += 1;
            }
            byte => {
                out.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn split_path(path: &str) -> Vec<&str> {
    path.split('/')
        .filter(|segment| !segment.is_empty())
        .collect()
}

/// Match `pattern` against `path` (query stripped from the path
/// for segment matching, then parsed into the result).
#[must_use]
pub fn match_route(pattern: &str, path: &str) -> Option<RouteMatch> {
    let (path_part, query_part) = match path.split_once('?') {
        Some((before, after)) => (before, Some(after)),
        None => (path, None),
    };
    let pattern_segments = split_path(pattern);
    let path_segments = split_path(path_part);
    let mut params = Vec::new();
    let mut pattern_index = 0;
    let mut path_index = 0;
    while pattern_index < pattern_segments.len() {
        let segment = pattern_segments[pattern_index];
        if segment == "*" {
            // Trailing wildcard captures the rest (possibly empty).
            params.push((
                "*".to_string(),
                path_segments[path_index..]
                    .iter()
                    .map(|s| percent_decode(s, false))
                    .collect::<Vec<_>>()
                    .join("/"),
            ));
            path_index = path_segments.len();
            break;
        }
        if path_index >= path_segments.len() {
            return None;
        }
        let actual = percent_decode(path_segments[path_index], false);
        if let Some(name) = segment.strip_prefix(':') {
            if name.is_empty() {
                return None;
            }
            params.push((name.to_string(), actual));
        } else if percent_decode(segment, false) != actual {
            return None;
        }
        pattern_index += 1;
        path_index += 1;
    }
    if path_index != path_segments.len() {
        return None;
    }
    let mut query = Vec::new();
    if let Some(query_part) = query_part {
        for pair in query_part.split('&') {
            if pair.is_empty() {
                continue;
            }
            match pair.split_once('=') {
                Some((key, value)) => {
                    query.push((percent_decode(key, true), percent_decode(value, true)));
                }
                None => query.push((percent_decode(pair, true), String::new())),
            }
        }
    }
    Some(RouteMatch { params, query })
}

/// Navigation guard: `(from, to) -> allowed`.
pub type RouteGuard = Rc<dyn Fn(&str, &str) -> bool + 'static>;

struct RouterState {
    stack: Vec<String>,
    index: usize,
    guards: Vec<RouteGuard>,
}

/// History router publishing the current path as a signal.
#[derive(Clone)]
pub struct Router {
    state: Rc<RefCell<RouterState>>,
    current: Signal<String>,
}

impl std::fmt::Debug for Router {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let state = self.state.borrow();
        f.debug_struct("Router")
            .field("current", &state.stack.get(state.index))
            .field("entries", &state.stack.len())
            .finish()
    }
}

impl Router {
    /// New router at `initial` (empty becomes `"/"`).
    #[must_use]
    pub fn new(initial: impl Into<String>) -> Router {
        let initial = initial.into();
        let initial = if initial.is_empty() {
            "/".to_string()
        } else {
            initial
        };
        Router {
            state: Rc::new(RefCell::new(RouterState {
                stack: vec![initial.clone()],
                index: 0,
                guards: Vec::new(),
            })),
            current: Signal::new(initial),
        }
    }

    /// Current path signal (bind views/persistence to this).
    #[must_use]
    pub fn current_signal(&self) -> Signal<String> {
        self.current.clone()
    }

    /// Current path.
    #[must_use]
    pub fn current(&self) -> String {
        self.current.get()
    }

    /// Register a navigation guard (all guards must allow).
    pub fn add_guard(&self, guard: impl Fn(&str, &str) -> bool + 'static) {
        self.state.borrow_mut().guards.push(Rc::new(guard));
    }

    fn allowed(&self, to: &str) -> bool {
        let state = self.state.borrow();
        let from = state.stack.get(state.index).cloned().unwrap_or_default();
        state.guards.iter().all(|guard| guard(&from, to))
    }

    /// Navigate to `path` (pushes history, truncating forward).
    /// # Errors
    ///
    /// Returns [`RouteError::GuardRejected`] if a registered guard rejects
    /// the transition to `path`.
    pub fn navigate(&self, path: &str, cx: &mut App) -> Result<(), RouteError> {
        let path = if path.is_empty() { "/" } else { path };
        if !self.allowed(path) {
            return Err(RouteError::GuardRejected {
                from: self.current(),
                to: path.to_string(),
            });
        }
        {
            let mut state = self.state.borrow_mut();
            let keep = state.index + 1;
            state.stack.truncate(keep);
            state.stack.push(path.to_string());
            state.index += 1;
        }
        self.current.set(path.to_string(), cx);
        Ok(())
    }

    /// Replace the current history entry (no push).
    /// # Errors
    ///
    /// Returns [`RouteError::GuardRejected`] if a registered guard rejects
    /// replacing the current entry with `path`.
    pub fn replace(&self, path: &str, cx: &mut App) -> Result<(), RouteError> {
        let path = if path.is_empty() { "/" } else { path };
        if !self.allowed(path) {
            return Err(RouteError::GuardRejected {
                from: self.current(),
                to: path.to_string(),
            });
        }
        {
            let mut state = self.state.borrow_mut();
            let index = state.index;
            if let Some(slot) = state.stack.get_mut(index) {
                *slot = path.to_string();
            }
        }
        self.current.set(path.to_string(), cx);
        Ok(())
    }

    /// Go back one entry. Returns whether it moved (guards apply,
    /// as with `navigate`/`replace`).
    pub fn back(&self, cx: &mut App) -> bool {
        let target = {
            let state = self.state.borrow();
            if state.index == 0 {
                return false;
            }
            state.stack[state.index - 1].clone()
        };
        if !self.allowed(&target) {
            return false;
        }
        self.state.borrow_mut().index -= 1;
        self.current.set(target, cx);
        true
    }

    /// Go forward one entry. Returns whether it moved (guards apply).
    pub fn forward(&self, cx: &mut App) -> bool {
        let target = {
            let state = self.state.borrow();
            if state.index + 1 >= state.stack.len() {
                return false;
            }
            state.stack[state.index + 1].clone()
        };
        if !self.allowed(&target) {
            return false;
        }
        self.state.borrow_mut().index += 1;
        self.current.set(target, cx);
        true
    }

    /// Whether `back` can move.
    #[must_use]
    pub fn can_back(&self) -> bool {
        self.state.borrow().index > 0
    }

    /// Whether `forward` can move.
    #[must_use]
    pub fn can_forward(&self) -> bool {
        let state = self.state.borrow();
        state.index + 1 < state.stack.len()
    }

    /// Full history stack (oldest first; current at `index()`).
    #[must_use]
    pub fn entries(&self) -> Vec<String> {
        self.state.borrow().stack.clone()
    }

    /// Current history index.
    #[must_use]
    pub fn index(&self) -> usize {
        self.state.borrow().index
    }

    /// Match the current path against `pattern`.
    #[must_use]
    pub fn match_current(&self, pattern: &str) -> Option<RouteMatch> {
        match_route(pattern, &self.current())
    }
}
