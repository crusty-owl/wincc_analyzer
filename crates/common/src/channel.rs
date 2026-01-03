use tokio::sync::mpsc::{self,UnboundedSender, UnboundedReceiver};

/// ChannelHandle: a wrapper around tokio's unbounded mpsc channel.
///
/// Simplifies passing around both ends of a channel and provides
/// a cleaner API for sending and receiving events.
pub struct ChannelHandle<E> {
	/// Sender half of the channel
	pub tx: UnboundedSender<E>,
	/// Receiver half of the channel
	pub rx: UnboundedReceiver<E>,
}

impl<E> ChannelHandle<E> {
	/// Creates a new unbounded channel and returns its handle.
	pub fn new() -> Self {
		let (tx, rx) = mpsc::unbounded_channel();
		Self { tx, rx }
	}

	/// Returns a clone of the sender.
	pub fn sender(&self) -> UnboundedSender<E> {
		self.tx.clone()
	}

	/// Sends an event through the channel.
	pub fn send(&self, event: E) -> Result<(), mpsc::error::SendError<E>>{ self.tx.send(event) }

	/// Asynchronously receives the next event from the channel.
	pub async fn next(&mut self) -> Option<E> {
		self.rx.recv().await
	}

	/// Synchronously receives the next event from the channel (blocks the thread).
	pub fn next_blocking(&mut self) -> Option<E> {
		self.rx.blocking_recv()
	}

}
