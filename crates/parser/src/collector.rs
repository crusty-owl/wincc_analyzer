//! Collector module - handles the accumulation and dispatching of parsed data.
//!
//! The collector acts as a bridge between the raw byte parser and the rest of the
//! application. It receives data points and headers, buffers them, and sends them
//! to the dispatcher in batches.

use std::mem;

use tokio::sync::mpsc::UnboundedSender;
use uuid::Uuid;
use tracing::info;

use common::types::DataPoint;
use common::events::{AppEvent, ParserEvent};

use crate::error::ParserError;

/// Trait for collecting parsed CSV data.
///
/// Implementors receive parsed data from the byte parser and decide
/// what to do with it (buffer, send over channel, store directly, etc.).
/// This abstraction allows the parser to remain agnostic of how data is stored or transmitted.
pub trait Collector {
    /// Called when a header column is discovered.
    fn on_header(&mut self, name: String) -> Result<(), ParserError>;

    /// Called when all headers have been discovered and are ready to be processed.
    fn flush_headers(&mut self) -> Result<(), ParserError>;

    /// Called for each parsed data point.
    fn on_data_point(&mut self, point: DataPoint) -> Result<(), ParserError>;

    /// Called periodically to report parsing progress (0.0 to 1.0).
    fn on_progress(&mut self, progress: f64) -> Result<(), ParserError>;

    /// Flush any buffered data to its destination.
    fn flush(&mut self) -> Result<(), ParserError>;

    /// Signal that parsing is complete and perform final cleanup or flushing.
    fn finalize(&mut self) -> Result<(), ParserError>;
}

/// A collector that sends parsed data through a Tokio mpsc channel.
///
/// It buffers data points until a `batch_size` is reached to reduce channel
/// communication overhead and improve performance.
pub struct ChannelCollector {
    /// Unique identifier for the parsing session
    id: Uuid,
    /// Channel sender to transmit events to the dispatcher
    tx: UnboundedSender<AppEvent>,
    /// Buffer for data points before they are sent in a batch
    buf_data_points: Vec<DataPoint>,
    /// Buffer for header names
    buf_headers: Vec<String>,
    /// Number of items to buffer before sending a batch
    batch_size: usize,
}

impl ChannelCollector {
    /// Creates a new `ChannelCollector`.
    ///
    /// # Arguments
    /// * `id` - Unique identifier for this parsing operation
    /// * `tx` - Sender channel to the app dispatcher
    /// * `batch_size` - Number of data points to buffer before sending
    pub fn new(id: Uuid, tx: UnboundedSender<AppEvent>, batch_size: usize) -> Self {
        Self {
            id,
            tx,
            buf_data_points: Vec::with_capacity(batch_size),
            buf_headers: Vec::new(),
            batch_size,
        }
    }

    /// Internal helper to send events over the channel.
    fn send(&self, event: AppEvent) -> Result<(), ParserError> {
        self.tx.send(event)?;
        Ok(())
    }
}

impl Collector for ChannelCollector {
    fn on_header(&mut self, name: String) -> Result<(), ParserError> {
        self.buf_headers.push(name);
        Ok(())
    }

    fn flush_headers(&mut self) -> Result<(), ParserError> {
        let headers = mem::take(&mut self.buf_headers);
        self.send(AppEvent::from(ParserEvent::HeaderBatch { id: self.id, headers}))
    }
    fn on_data_point(&mut self, point: DataPoint) -> Result<(), ParserError> {

        self.buf_data_points.push(point);
        if self.buf_data_points.len() >= self.batch_size {
            self.flush()?;
        }
        Ok(())
    }

    fn on_progress(&mut self, progress: f64) -> Result<(), ParserError> {
        self.send(AppEvent::from(ParserEvent::ProgressUpdate { id: self.id, progress }))?;
        Ok(())
    }

    fn flush(&mut self) -> Result<(), ParserError> {
        if !self.buf_data_points.is_empty() {
            let batch = mem::take(&mut self.buf_data_points);
            self.buf_data_points.reserve(self.batch_size);
            self.send(AppEvent::from(ParserEvent::DataPointBatch { id: self.id, data_points: batch }))?;
        }
        Ok(())
    }

    fn finalize(&mut self) -> Result<(), ParserError> {
        info!("Parsing done, finalizing collector");
        self.flush()?;
        self.send(AppEvent::from(ParserEvent::Complete { id: self.id }))?;
        Ok(())
    }
}