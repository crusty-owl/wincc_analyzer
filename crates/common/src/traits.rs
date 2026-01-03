use crate::events::AppEvent;
use tokio::sync::mpsc::UnboundedSender;

/// Reducer trait - transforms state based on events
pub trait Reducer<S> {
	fn reduce(&self, state: &mut S, event: &AppEvent);
}

/// Dispatcher trait - routes events through the system
pub trait Dispatcher {
	fn dispatch(&mut self, event: AppEvent);
}

/// Actor trait - defines the interface all actors must implement
/// Actors are independent units that:
/// - Run in their own execution context (thread or async task)
/// - Communicate with the dispatcher via channels
/// - Process events they're interested in
pub trait Actor {
	/// Returns a sender that the dispatcher can use to send events to this actor.
	/// The actor filters which events it cares about internally.
	fn sender(&self) -> UnboundedSender<AppEvent>;

	/// Gracefully shuts down the actor, waiting for any pending work.
	/// Called automatically on drop, but can be called explicitly for controlled shutdown.
	fn shutdown(&mut self);
}


pub trait HasID {
	type Id: Copy;

	fn id(&self) -> Self::Id;
}