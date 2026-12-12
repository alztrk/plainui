//! Reactive state: signals, derived signals, batching and
//! view binding on the shared activation/notification path.
//!
//! A [`Signal`] is an `Rc`-shared observable cell. Mutation
//! goes through `set(.., cx)` (GPUI-first: notification needs an
//! `&mut App` so subscribers can `cx.notify()` their views) or
//! `set_if_changed` for `PartialEq` values. [`Signal::derive`]
//! builds push-based computed signals; [`batch`] coalesces a
//! burst of sets into one notification per touched signal.
//! Subscriptions are explicit and droppable ([`Subscription`]),
//! bounded (4096 per signal), and stored on the signal — dropping
//! the last subscriber frees the wiring, and derived signals
//! keep their parent subscription alive for exactly their own
//! lifetime (no leaked forwarding closures).
//!
//! ```rust
//! # use plainui::prelude::*;
//! # fn demo(cx: &mut plainui::gpui::App) {
//! let count = Signal::new(0);
//! let doubled = count.derive(|n| *n * 2);
//! let _sub = count.subscribe(|n, _cx| { /* react */ });
//! count.set(21, cx); // doubled is now 42, subscribers fired once
//! # let _ = doubled;
//! # }
//! ```

use gpui::{App, WeakEntity};
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

/// Hard cap on subscribers per signal (wiring is app-owned, but
/// every registry stays bounded by policy). Subscriptions past
/// the cap are inactive (documented, never panicking).
pub const MAX_SUBSCRIBERS: usize = 4096;

/// Subscriber callback: current value + the app context that
/// triggered the notification (for `cx.notify()` on views).
pub type SignalSubscriber<T> = Rc<dyn Fn(&T, &mut App) + 'static>;

struct SignalInner<T> {
    value: RefCell<T>,
    subscribers: RefCell<Vec<(usize, SignalSubscriber<T>)>>,
    next_id: Cell<usize>,
    keep_alive: RefCell<Vec<Box<dyn std::any::Any>>>,
}

/// An observable value cell. Clone to share (cheap `Rc`).
pub struct Signal<T> {
    inner: Rc<SignalInner<T>>,
}

impl<T> Clone for Signal<T> {
    fn clone(&self) -> Signal<T> {
        Signal {
            inner: self.inner.clone(),
        }
    }
}

impl<T> std::fmt::Debug for Signal<T>
where
    T: std::fmt::Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Signal")
            .field("value", &*self.inner.value.borrow())
            .field("subscribers", &self.inner.subscribers.borrow().len())
            .finish()
    }
}

/// Batched signal notifications queued until the outermost
/// [`batch`] exits.
pub(crate) type BatchPending = Vec<Box<dyn FnOnce(&mut App)>>;

thread_local! {
    static BATCH_DEPTH: Cell<usize> = const { Cell::new(0) };
    static BATCH_PENDING: RefCell<BatchPending> = const { RefCell::new(Vec::new()) };
    static BATCH_KEYS: RefCell<HashSet<usize>> = RefCell::new(HashSet::new());
}

/// Run `f` with signal notifications batched: every signal set
/// inside `f` notifies its subscribers at most once, after `f`
/// returns, with its final value. The closure receives the same
/// `cx` (so sets inside it thread the app context naturally).
/// Nested batches flush only at the outermost exit. Sets inside
/// subscriber callbacks during the flush are delivered
/// immediately (they are outside the batch window).
pub fn batch(cx: &mut App, f: impl FnOnce(&mut App)) {
    BATCH_DEPTH.with(|depth| depth.set(depth.get() + 1));
    f(cx);
    let flush = BATCH_DEPTH.with(|depth| {
        let next = depth.get().saturating_sub(1);
        depth.set(next);
        next == 0
    });
    if flush {
        let pending: BatchPending = BATCH_PENDING.with(|pending| {
            BATCH_KEYS.with(|keys| keys.borrow_mut().clear());
            pending.borrow_mut().drain(..).collect()
        });
        for notify in pending {
            notify(cx);
        }
    }
}

/// Droppable signal subscription. Dropping unregisters.
pub struct Subscription {
    // Type-erased unregister: `Some(id, remover)`.
    inner: Option<(usize, Box<dyn FnOnce() + 'static>)>,
}

impl Subscription {
    fn inactive() -> Subscription {
        Subscription { inner: None }
    }

    /// Whether this subscription is registered.
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.inner.is_some()
    }
}

impl Drop for Subscription {
    fn drop(&mut self) {
        if let Some((_id, remover)) = self.inner.take() {
            remover();
        }
    }
}

impl<T> Signal<T>
where
    T: Clone + 'static,
{
    /// New signal holding `value`.
    #[must_use]
    pub fn new(value: T) -> Signal<T> {
        Signal {
            inner: Rc::new(SignalInner {
                value: RefCell::new(value),
                subscribers: RefCell::new(Vec::new()),
                next_id: Cell::new(1),
                keep_alive: RefCell::new(Vec::new()),
            }),
        }
    }

    /// Current value (cloned).
    #[must_use]
    pub fn get(&self) -> T {
        self.inner.value.borrow().clone()
    }

    /// Read the current value without cloning.
    pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        f(&self.inner.value.borrow())
    }

    /// Number of registered subscribers.
    #[must_use]
    pub fn subscriber_count(&self) -> usize {
        self.inner.subscribers.borrow().len()
    }

    fn notify_now(&self, cx: &mut App) {
        let (value, subscribers) = {
            let value = self.inner.value.borrow().clone();
            let subscribers: Vec<SignalSubscriber<T>> = self
                .inner
                .subscribers
                .borrow()
                .iter()
                .map(|(_, sub)| sub.clone())
                .collect();
            (value, subscribers)
        };
        for subscriber in subscribers {
            subscriber(&value, cx);
        }
    }

    fn notify(&self, cx: &mut App) {
        let depth = BATCH_DEPTH.with(std::cell::Cell::get);
        if depth == 0 {
            self.notify_now(cx);
            return;
        }
        let key = Rc::as_ptr(&self.inner) as usize;
        let fresh = BATCH_KEYS.with(|keys| keys.borrow_mut().insert(key));
        if !fresh {
            return;
        }
        let inner = self.inner.clone();
        BATCH_PENDING.with(|pending| {
            pending.borrow_mut().push(Box::new(move |app: &mut App| {
                let signal = Signal { inner };
                signal.notify_now(app);
            }));
        });
    }

    /// Set a new value and notify subscribers (through `cx`).
    pub fn set(&self, value: T, cx: &mut App) {
        *self.inner.value.borrow_mut() = value;
        self.notify(cx);
    }

    /// Subscribe to changes. The callback receives the new value
    /// and the app context of the triggering `set`. Past
    /// [`MAX_SUBSCRIBERS`] the subscription is inactive.
    pub fn subscribe(&self, subscriber: impl Fn(&T, &mut App) + 'static) -> Subscription {
        if self.inner.subscribers.borrow().len() >= MAX_SUBSCRIBERS {
            return Subscription::inactive();
        }
        let id = self.inner.next_id.get();
        self.inner.next_id.set(id + 1);
        self.inner
            .subscribers
            .borrow_mut()
            .push((id, Rc::new(subscriber)));
        let inner = self.inner.clone();
        Subscription {
            inner: Some((
                id,
                Box::new(move || {
                    inner
                        .subscribers
                        .borrow_mut()
                        .retain(|(existing, _)| *existing != id);
                }),
            )),
        }
    }

    /// Bind a view: `cx.notify()` on the entity whenever this
    /// signal changes. The returned subscription lives as long
    /// as the caller keeps it (typically a view field).
    #[must_use]
    pub fn bind_view<V>(&self, entity: WeakEntity<V>) -> Subscription
    where
        V: 'static,
    {
        self.subscribe(move |_value, app| {
            let _ = entity.update(app, |_view, cx| cx.notify());
        })
    }

    /// Derived (computed) signal: eagerly recomputed from this
    /// signal on every set, notified through the same `cx`.
    /// The derived signal keeps the forwarding subscription
    /// alive for exactly its own lifetime.
    pub fn derive<U>(&self, compute: impl Fn(&T) -> U + 'static) -> Signal<U>
    where
        U: Clone + 'static,
    {
        let initial = compute(&self.inner.value.borrow());
        let derived = Signal::new(initial);
        let forward = {
            let derived = derived.clone();
            self.subscribe(move |value, app| {
                let next = compute(value);
                derived.set(next, app);
            })
        };
        derived
            .inner
            .keep_alive
            .borrow_mut()
            .push(Box::new(forward));
        derived
    }
}

impl<T> Signal<T>
where
    T: Clone + PartialEq + 'static,
{
    /// Set only when the value actually changes; returns whether
    /// it changed (and subscribers were notified).
    pub fn set_if_changed(&self, value: T, cx: &mut App) -> bool {
        if *self.inner.value.borrow() == value {
            return false;
        }
        self.set(value, cx);
        true
    }
}

/// Typed setter handler: writes a new value into a signal (the
/// shape most component change handlers take).
pub type SignalSetterHandler<T> = Rc<dyn Fn(T, &mut gpui::Window, &mut App) + 'static>;

/// Typed setter helper (see [`Signal::set`]): returns a
/// `Fn(T, &mut Window, &mut App)` writing into `signal` — the
/// shape most component change handlers take.
#[must_use]
pub fn setter_for<T>(signal: Signal<T>) -> SignalSetterHandler<T>
where
    T: Clone + 'static,
{
    Rc::new(move |value, _window, app| {
        signal.set(value, app);
    })
}
