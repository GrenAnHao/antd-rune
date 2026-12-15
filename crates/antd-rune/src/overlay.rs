//! Ordered overlay stacking (`popups` -> `modals` -> `notifications` -> `messages`),
//! shared [`OverlayCollector`] / [`OverlaySink`], and subtree capture slices for `UiCtx::memo`.

use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

use rune::El;

/// Four Ant Design overlay z-index tiers in ascending paint and hit-test order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OverlayTier {
    Popup,
    Modal,
    Notification,
    Message,
}

/// Collects out-of-flow overlays in 4 Ant Design z-index tiers so popups, modals,
/// notifications, and global messages always composite cleanly above the main layout.
#[derive(Clone, Default)]
pub struct OverlayLayer {
    pub popups: Vec<El>,
    pub modals: Vec<El>,
    pub notifications: Vec<El>,
    pub messages: Vec<El>,
}

/// Captured 4-tier overlay slice produced by a memoized subtree (`UiCtx::memo`).
pub type OverlaySlice = OverlayLayer;

impl fmt::Debug for OverlayLayer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OverlayLayer")
            .field("popups", &self.popups.len())
            .field("modals", &self.modals.len())
            .field("notifications", &self.notifications.len())
            .field("messages", &self.messages.len())
            .finish()
    }
}

impl OverlayLayer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push_popup(&mut self, el: El) {
        self.popups.push(el);
    }

    pub fn push_modal(&mut self, el: El) {
        self.modals.push(el);
    }

    pub fn push_notification(&mut self, el: El) {
        self.notifications.push(el);
    }

    pub fn push_message(&mut self, el: El) {
        self.messages.push(el);
    }

    /// Appends `el` into the given [`OverlayTier`].
    pub fn push(&mut self, tier: OverlayTier, el: El) {
        match tier {
            OverlayTier::Popup => self.push_popup(el),
            OverlayTier::Modal => self.push_modal(el),
            OverlayTier::Notification => self.push_notification(el),
            OverlayTier::Message => self.push_message(el),
        }
    }

    /// Total number of overlay elements across all 4 tiers.
    pub fn len(&self) -> usize {
        self.popups.len() + self.modals.len() + self.notifications.len() + self.messages.len()
    }

    /// Returns `true` if no overlay elements have been collected in any tier.
    pub fn is_empty(&self) -> bool {
        self.popups.is_empty()
            && self.modals.is_empty()
            && self.notifications.is_empty()
            && self.messages.is_empty()
    }

    /// Removes all collected overlays while retaining capacity.
    pub fn clear(&mut self) {
        self.popups.clear();
        self.modals.clear();
        self.notifications.clear();
        self.messages.clear();
    }

    /// Moves all 4 tiers from `other` into `self`, preserving per-tier order.
    pub fn extend(&mut self, other: OverlayLayer) {
        self.popups.extend(other.popups);
        self.modals.extend(other.modals);
        self.notifications.extend(other.notifications);
        self.messages.extend(other.messages);
    }

    /// Clones and appends all 4 tiers from `slice` into `self`, preserving per-tier order.
    pub fn append_slice(&mut self, slice: &OverlaySlice) {
        self.popups.extend(slice.popups.iter().cloned());
        self.modals.extend(slice.modals.iter().cloned());
        self.notifications.extend(slice.notifications.iter().cloned());
        self.messages.extend(slice.messages.iter().cloned());
    }

    /// Flattens all 4 overlay tiers in paint & hit order (`popups -> modals -> notifications -> messages`).
    pub fn into_elements(self) -> Vec<El> {
        let mut out = Vec::with_capacity(self.len());
        out.extend(self.popups);
        out.extend(self.modals);
        out.extend(self.notifications);
        out.extend(self.messages);
        out
    }
}

#[derive(Clone, Default, Debug)]
pub(crate) struct CaptureFrame {
    pub(crate) memo_path: String,
    pub(crate) slice: OverlaySlice,
    pub(crate) nested_keys: Vec<(Rc<str>, String)>,
}

/// Frame-scoped 4-tier overlay collector with a nested capture stack for `UiCtx::memo`.
///
/// When no capture frame is active, emissions go into the root [`OverlayLayer`]. When one
/// or more `cx.memo` closures are active, emissions route into the innermost capture frame so
/// that subtree's emitted [`OverlaySlice`] can be cached in `WidgetStore` and replayed on
/// subsequent memo cache hits without losing overlays.
#[derive(Clone, Default, Debug)]
pub struct OverlayCollector {
    root: OverlayLayer,
    capture_stack: Vec<CaptureFrame>,
}

impl OverlayCollector {
    /// Creates an empty [`OverlayCollector`].
    pub fn new() -> Self {
        Self::default()
    }

    fn active_mut(&mut self) -> &mut OverlayLayer {
        self.capture_stack
            .last_mut()
            .map_or(&mut self.root, |frame| &mut frame.slice)
    }

    pub fn push_popup(&mut self, el: El) {
        self.active_mut().push_popup(el);
    }

    pub fn push_modal(&mut self, el: El) {
        self.active_mut().push_modal(el);
    }

    pub fn push_notification(&mut self, el: El) {
        self.active_mut().push_notification(el);
    }

    pub fn push_message(&mut self, el: El) {
        self.active_mut().push_message(el);
    }

    /// Appends `el` into `tier` of the active capture slice or root layer.
    pub fn push(&mut self, tier: OverlayTier, el: El) {
        self.active_mut().push(tier, el);
    }

    /// Clones and appends an [`OverlaySlice`] into the active capture slice or root layer.
    pub fn push_slice(&mut self, slice: &OverlaySlice) {
        self.active_mut().append_slice(slice);
    }

    /// Moves an [`OverlayLayer`] into the active capture slice or root layer.
    pub fn extend_layer(&mut self, layer: OverlayLayer) {
        self.active_mut().extend(layer);
    }

    /// Pushes a new capture frame onto the stack (used by `UiCtx::memo`).
    pub fn begin_capture(&mut self) {
        self.begin_capture_with_path(String::new());
    }

    pub(crate) fn begin_capture_with_path(&mut self, memo_path: String) {
        self.capture_stack.push(CaptureFrame {
            memo_path,
            slice: OverlaySlice::default(),
            nested_keys: Vec::new(),
        });
    }

    /// Pops the innermost capture frame and returns its captured [`OverlaySlice`].
    pub fn end_capture(&mut self) -> Option<OverlaySlice> {
        self.capture_stack.pop().map(|frame| frame.slice)
    }

    pub(crate) fn end_capture_frame(&mut self) -> Option<CaptureFrame> {
        self.capture_stack.pop()
    }

    pub(crate) fn child_memo_store_key(&self, local_id: &str) -> String {
        match self.capture_stack.last() {
            Some(parent) if !parent.memo_path.is_empty() => {
                format!("{}/{}", parent.memo_path, local_id)
            }
            _ => local_id.to_owned(),
        }
    }

    pub(crate) fn record_nested_memo_key(&mut self, scope: Rc<str>, store_key: String) {
        if let Some(parent) = self.capture_stack.last_mut() {
            if !parent
                .nested_keys
                .iter()
                .any(|(s, k)| s.as_ref() == scope.as_ref() && k == &store_key)
            {
                parent.nested_keys.push((scope, store_key));
            }
        }
    }

    /// Current nesting depth of active memo capture frames.
    pub fn capture_depth(&self) -> usize {
        self.capture_stack.len()
    }

    /// Read-only view of the root [`OverlayLayer`].
    pub fn root(&self) -> &OverlayLayer {
        &self.root
    }

    /// Mutable access to the root [`OverlayLayer`].
    pub fn root_mut(&mut self) -> &mut OverlayLayer {
        &mut self.root
    }

    /// Total number of root overlays currently queued.
    pub fn len(&self) -> usize {
        self.root.len()
    }

    /// Returns `true` when no root overlays are queued.
    pub fn is_empty(&self) -> bool {
        self.root.is_empty()
    }

    /// Clears all root overlays and any dangling capture frames.
    pub fn clear(&mut self) {
        self.root.clear();
        self.capture_stack.clear();
    }

    /// Clones the root [`OverlayLayer`] without draining it.
    pub fn snapshot_layer(&self) -> OverlayLayer {
        self.root.clone()
    }

    /// Drains and returns the root [`OverlayLayer`], leaving `self` empty.
    pub fn drain_layer(&mut self) -> OverlayLayer {
        std::mem::take(&mut self.root)
    }

    /// Drains all 4 tiers in z-order (`popups -> modals -> notifications -> messages`).
    pub fn drain_elements(&mut self) -> Vec<El> {
        self.drain_layer().into_elements()
    }
}

/// Shareable interior-mutable handle to an [`OverlayCollector`].
#[derive(Clone, Default, Debug)]
pub struct OverlaySink {
    inner: Rc<RefCell<OverlayCollector>>,
}

impl OverlaySink {
    /// Creates a new empty [`OverlaySink`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Wraps an existing `Rc<RefCell<OverlayCollector>>`.
    pub fn from_rc(inner: Rc<RefCell<OverlayCollector>>) -> Self {
        Self { inner }
    }

    /// Returns a reference to the underlying `Rc<RefCell<OverlayCollector>>`.
    pub fn as_rc(&self) -> &Rc<RefCell<OverlayCollector>> {
        &self.inner
    }

    /// Unwraps into the underlying `Rc<RefCell<OverlayCollector>>`.
    pub fn into_rc(self) -> Rc<RefCell<OverlayCollector>> {
        self.inner
    }

    pub fn push_popup(&self, el: El) {
        self.inner.borrow_mut().push_popup(el);
    }

    pub fn push_modal(&self, el: El) {
        self.inner.borrow_mut().push_modal(el);
    }

    pub fn push_notification(&self, el: El) {
        self.inner.borrow_mut().push_notification(el);
    }

    pub fn push_message(&self, el: El) {
        self.inner.borrow_mut().push_message(el);
    }

    pub fn push(&self, tier: OverlayTier, el: El) {
        self.inner.borrow_mut().push(tier, el);
    }

    pub fn push_slice(&self, slice: &OverlaySlice) {
        self.inner.borrow_mut().push_slice(slice);
    }

    pub fn extend_layer(&self, layer: OverlayLayer) {
        self.inner.borrow_mut().extend_layer(layer);
    }

    pub fn len(&self) -> usize {
        self.inner.borrow().len()
    }

    pub fn is_empty(&self) -> bool {
        self.inner.borrow().is_empty()
    }

    pub fn clear(&self) {
        self.inner.borrow_mut().clear();
    }

    pub fn snapshot_layer(&self) -> OverlayLayer {
        self.inner.borrow().snapshot_layer()
    }

    pub fn drain_layer(&self) -> OverlayLayer {
        self.inner.borrow_mut().drain_layer()
    }

    pub fn drain_elements(&self) -> Vec<El> {
        self.inner.borrow_mut().drain_elements()
    }
}

impl From<Rc<RefCell<OverlayCollector>>> for OverlaySink {
    fn from(inner: Rc<RefCell<OverlayCollector>>) -> Self {
        Self::from_rc(inner)
    }
}

impl From<OverlaySink> for Rc<RefCell<OverlayCollector>> {
    fn from(sink: OverlaySink) -> Self {
        sink.into_rc()
    }
}
