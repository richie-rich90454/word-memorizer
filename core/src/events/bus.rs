//! Observer-pattern event bus (AGENTS.md §5.2).
//!
//! [`EventBus`] allows any service or plugin to [`EventBus::subscribe`] a
//! handler and [`EventBus::publish`] domain [`Event`]s. Handlers are stored as
//! `Arc<dyn Fn(Event) + Send + Sync>` so a single handler can be invoked from
//! any thread. Publishing clones the handler list under a read lock and
//! invokes each handler outside the lock to avoid re-entrancy deadlocks.
use std::sync::Arc;
use std::sync::RwLock;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use serde::{Serialize, Deserialize};
/// Domain events emitted by the engine and plugins.
///
/// All variants are `Clone + Serialize + Deserialize` so they can be persisted,
/// logged, and forwarded across Tauri IPC. Plugins may emit arbitrary events
/// via [`Event::Custom`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Event{
    /// A card review was completed.
    ReviewCompleted{ profile_id: String, card_id: String, grade_quality: f32, duration_ms: u32 },
    /// A profile reached a new level.
    LevelUp{ profile_id: String, new_level: i64 },
    /// An achievement was unlocked for a profile.
    AchievementUnlocked{ profile_id: String, achievement_id: String },
    /// A deck import job finished.
    DeckImported{ deck_id: String, card_count: usize },
    /// A plugin was loaded by the [`crate::plugin::manager::PluginManager`].
    PluginLoaded{ plugin_id: String },
    /// Plugin-defined event carrying an arbitrary JSON payload.
    Custom{ name: String, payload: serde_json::Value },
}
/// Handler closure invoked for each published [`Event`].
pub type EventHandler=Arc<dyn Fn(Event)+Send+Sync>;
/// Opaque token returned by [`EventBus::subscribe`] used to unsubscribe.
pub type SubscriptionId=usize;
/// Observer-pattern event bus (AGENTS.md §5.2).
///
/// All methods take `&self` and use interior mutability via [`RwLock`], so an
/// `EventBus` can be freely shared (typically wrapped in `Arc<EventBus>` by
/// the DI container and [`crate::plugin::context::PluginContext`]).
pub struct EventBus{
    handlers: Arc<RwLock<Vec<(SubscriptionId, EventHandler)>>>,
    next_id: AtomicUsize,
}
impl EventBus{
    /// Create an empty event bus.
    pub fn new() -> Self{
        EventBus{ handlers: Arc::new(RwLock::new(Vec::new())), next_id: AtomicUsize::new(0) }
    }
    /// Register `handler` and return a [`SubscriptionId`] that can be passed
    /// to [`EventBus::unsubscribe`].
    pub fn subscribe(&self, handler: EventHandler) -> SubscriptionId{
        let id=self.next_id.fetch_add(1, Ordering::Relaxed);
        let mut guard=self.handlers.write().unwrap_or_else(|e| e.into_inner());
        guard.push((id, handler));
        id
    }
    /// Remove the handler identified by `id`. Returns `true` if a handler was
    /// removed, `false` if `id` was not registered.
    pub fn unsubscribe(&self, id: SubscriptionId) -> bool{
        let mut guard=self.handlers.write().unwrap_or_else(|e| e.into_inner());
        let before=guard.len();
        guard.retain(|(sid, _)| *sid!=id);
        guard.len()!=before
    }
    /// Invoke every registered handler with `event`.
    ///
    /// The handler list is cloned under a read lock and invoked outside the
    /// lock so handlers may safely publish new events or mutate subscriptions.
    pub fn publish(&self, event: Event){
        let handlers: Vec<EventHandler>={
            let guard=self.handlers.read().unwrap_or_else(|e| e.into_inner());
            guard.iter().map(|(_, h)| h.clone()).collect()
        };
        for handler in handlers{
            handler(event.clone());
        }
    }
}
impl Default for EventBus{
    fn default() -> Self{
        EventBus::new()
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use std::sync::Mutex;
    fn capturing_handler() -> (EventHandler, Arc<Mutex<Vec<Event>>>){
        let captured=Arc::new(Mutex::new(Vec::new()));
        let captured_clone=captured.clone();
        let handler: EventHandler=Arc::new(move |event|{
            captured_clone.lock().expect("lock").push(event);
        });
        (handler, captured)
    }
    #[test]
    fn subscribed_handler_receives_published_event(){
        let bus=EventBus::new();
        let (handler, captured)=capturing_handler();
        let _id=bus.subscribe(handler);
        bus.publish(Event::LevelUp{ profile_id: "p1".to_string(), new_level: 5 });
        let received=captured.lock().expect("lock");
        assert_eq!(received.len(), 1);
        match &received[0]{
            Event::LevelUp{ profile_id, new_level }=>{
                assert_eq!(profile_id, "p1");
                assert_eq!(*new_level, 5);
            }
            _=>{
                panic!("expected LevelUp event");
            }
        }
    }
    #[test]
    fn unsubscribed_handler_does_not_receive_events(){
        let bus=EventBus::new();
        let (handler, captured)=capturing_handler();
        let id=bus.subscribe(handler);
        let removed=bus.unsubscribe(id);
        assert!(removed);
        bus.publish(Event::PluginLoaded{ plugin_id: "demo".to_string() });
        let received=captured.lock().expect("lock");
        assert!(received.is_empty(), "unsubscribed handler should not receive events");
    }
    #[test]
    fn unsubscribe_returns_false_for_unknown_id(){
        let bus=EventBus::new();
        assert!(!bus.unsubscribe(999));
    }
    #[test]
    fn multiple_handlers_all_receive_same_event(){
        let bus=EventBus::new();
        let (handler_a, captured_a)=capturing_handler();
        let (handler_b, captured_b)=capturing_handler();
        let (handler_c, captured_c)=capturing_handler();
        bus.subscribe(handler_a);
        bus.subscribe(handler_b);
        bus.subscribe(handler_c);
        bus.publish(Event::AchievementUnlocked{ profile_id: "p1".to_string(), achievement_id: "streak_7".to_string() });
        assert_eq!(captured_a.lock().expect("lock").len(), 1);
        assert_eq!(captured_b.lock().expect("lock").len(), 1);
        assert_eq!(captured_c.lock().expect("lock").len(), 1);
    }
}
