use std::sync::atomic::{AtomicU64, Ordering};

/// Identifies a generation of device enumeration for a [`Host`](crate::Host).
///
/// Each time the host detects a change in device topology (hot-plug, device
/// arrival/removal, default device change), it increments its generation
/// counter.  Enumeration results, device-change events, and streams all carry
/// the generation that was current when they were created, so an application
/// can tell whether a stream or event belongs to the current device landscape
/// or a stale session.
///
/// # Stale-event filtering
///
/// ```no_run
/// use cpal::traits::{HostTrait, StreamTrait};
///
/// let host = cpal::default_host();
/// let stream_gen = host.device_generation();
///
/// // … build and run a stream …
///
/// // Later, after a possible hot-plug:
/// if stream_gen != host.device_generation() {
///     // The stream belongs to an old device session — rebuild it.
/// }
/// ```
///
/// [`Host`]: crate::Host
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DeviceGeneration(u64);

impl DeviceGeneration {
    /// Creates a new `DeviceGeneration` with the given value.
    ///
    /// Valid generations are `1..=u64::MAX`.  Zero is reserved as a sentinel
    /// meaning “no generation tracking” and is used by backends that do not
    /// natively detect device changes.
    pub fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the raw generation value.
    pub fn value(self) -> u64 {
        self.0
    }
}

impl std::fmt::Display for DeviceGeneration {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A shared, atomically-updated generation counter.
///
/// The counter starts at 1 and is bumped every time the host detects a
/// device-topology change.  Cloning the counter shares the same underlying
/// atomic.
#[derive(Clone, Debug)]
pub(crate) struct DeviceGenerationCounter {
    inner: std::sync::Arc<AtomicU64>,
}

impl DeviceGenerationCounter {
    /// Creates a new counter initialised to 1.
    pub(crate) fn new() -> Self {
        Self {
            inner: std::sync::Arc::new(AtomicU64::new(1)),
        }
    }

    /// Returns the current generation.
    pub(crate) fn get(&self) -> DeviceGeneration {
        DeviceGeneration(self.inner.load(Ordering::Acquire))
    }

    /// Bumps the generation and returns the *new* value.
    ///
    /// Wrapping is safe: a u64 wraps after 2⁶⁴ increments — far beyond any
    /// realistic runtime.  Wrapping past zero is harmless because generation
    /// comparison only needs to detect inequality relative to a recorded
    /// snapshot.
    pub(crate) fn bump(&self) -> DeviceGeneration {
        // fetch_add wraps on overflow, which is fine for our use case.
        DeviceGeneration(self.inner.fetch_add(1, Ordering::Release) + 1)
    }
}
