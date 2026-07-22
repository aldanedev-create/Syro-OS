//! Locale-change event definitions.

use syro_locale::LocaleSettings;

/// Event emitted after the active locale settings change.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LocaleChangeEvent {
    /// The new locale settings.
    pub settings: LocaleSettings,
}

/// A recipient for locale-change notifications.
pub trait LocaleSubscriber: Send {
    /// Handle a locale-change event.
    fn locale_changed(&mut self, event: &LocaleChangeEvent);
}

/// In-process bus used until the Syro system IPC layer is available.
#[derive(Default)]
pub struct InProcessLocaleBus {
    subscribers: Vec<Box<dyn LocaleSubscriber>>,
}

impl InProcessLocaleBus {
    /// Register a subscriber.
    pub fn subscribe(&mut self, subscriber: Box<dyn LocaleSubscriber>) {
        self.subscribers.push(subscriber);
    }

    /// Publish a locale-change event to all registered subscribers.
    pub fn publish(&mut self, event: &LocaleChangeEvent) {
        for subscriber in &mut self.subscribers {
            subscriber.locale_changed(event);
        }
    }

    /// Return the number of registered subscribers.
    pub fn subscriber_count(&self) -> usize {
        self.subscribers.len()
    }
}
