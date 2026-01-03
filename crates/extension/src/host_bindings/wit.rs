//! WASM extensions host runtime and bindings.
//!
//! This module is responsible for:
//! - Hosting WASM extensions compiled via WIT
//! - Managing WASI state for each extension instance
//! - Translating WIT-generated types into host-domain types
//! - Normalizing extension results into UI-consumable events
//!
//! The module supports versioned extensions. The latest supported
//! version is re-exported as [`latest`] for convenience.

pub mod v0_1_0;

/// Alias to the latest supported extension ABI version.
///
/// This allows the rest of the codebase to remain version-agnostic
/// while still enabling backward-compatible extension upgrades.
pub(crate) use v0_1_0 as latest;

use std::fmt::{Display, Formatter};

use wasmtime::component::{Component, HasData, Linker};
use wasmtime::{ Store };
use tokio::sync::mpsc::{ UnboundedSender, UnboundedReceiver };
use uuid::Uuid;
use wasmtime_wasi::{WasiCtxView, WasiCtx, WasiView, ResourceTable};
use common::events::{AppEvent, ExtensionEvent};

use common::queries::prelude::*;
use common::types::{Matrix, ResultCell};
use crate::host_bindings::wit;
use crate::error::ExtensionError;
use crate::host_bindings::wit::latest::{FloatModifier, QueryError, TimeModifier};
use latest::ExtensionResult;

/// Runtime state owned by a single extension instance.
///
/// This struct is stored inside the Wasmtime [`Store`] and is made
/// accessible to guest code via the WASI view.
///
/// Responsibilities:
/// - Tracks extension identity
/// - Provides async communication channels for queries and results
/// - Owns WASI context and resource table
pub struct ExtensionState {
	/// Unique identifier for the extension instance
	pub id: Uuid,

	/// Channel used by the extension to send queries to the host
	pub request: UnboundedSender<Query>,

	/// Channel used by the host to return query results to the extension
	pub response: UnboundedReceiver<QueryResult>,

	/// WASI context (filesystem, env, clocks, etc.)
	pub(crate) ctx: WasiCtx,

	/// WASI resource table required for component model execution
	pub(crate) table: ResourceTable,
}

impl ExtensionState {
	/// Sends a query originating from the extension into the host system.
	///
	/// The query is assigned the extension's ID as its sender and is
	/// forwarded over an async channel.
	///
	/// # Errors
	/// Returns [`QueryError::SendError`] if the host receiver has been dropped.
	fn send_request<Q>(&mut self, query: Q) -> Result<Uuid, QueryError>
	where
		Q: IntoQuery,
	{
		let q = query.into_query(self.id);
		let request_id = q.id();

		self.request
			.send(q)
			.map_err(|_| QueryError::SendError)?;

		Ok(request_id)
	}
}

/// Provides WASI access for guest code running inside the component.
///
/// This implementation exposes the WASI context and resource table
/// required by Wasmtime’s component model.
impl WasiView for ExtensionState {
	fn ctx(&mut self) -> WasiCtxView<'_> {
		WasiCtxView {
			ctx: &mut self.ctx,
			table: &mut self.table,
		}
	}
}


/// Marker type used to associate [`ExtensionState`] with the component instance.
///
/// This enables Wasmtime to borrow the extension state mutably
/// when guest functions are invoked.
pub struct ExtensionData;

impl HasData for ExtensionData {
	type Data<'a> = &'a mut ExtensionState;
}

/// Version-dispatching wrapper around supported extension ABIs.
///
/// This enum allows the host to support multiple extension versions
/// while exposing a unified API to the rest of the application.
pub enum Extension {
	V0_1_0(v0_1_0::Extension),
}

impl Extension {
	/// Instantiates an extension component.
	///
	/// The extension version is auto-detected and wrapped in the
	/// appropriate enum variant.
	pub async fn instantiate(
		store: &mut Store<ExtensionState>,
		component: &Component,
		linker: &Linker<ExtensionState>,
	) -> Result<Self,ExtensionError> {
		let instance = v0_1_0::Extension::instantiate_async(store, component, linker).await?;

		Ok(Extension::V0_1_0(instance))
	}

	pub async fn initialize(&self, store: &mut Store<ExtensionState>) -> Result<(), ExtensionError> {
		match self {
			Extension::V0_1_0(instance) => { instance.call_init_extension(store).await?; }
		}

		Ok(())
	}

	pub async fn run(&self, store: &mut Store<ExtensionState>) -> Result<ExtensionResult, ExtensionError> {
		match self {
			Extension::V0_1_0(instance) => instance.call_run(store).await?.map_err(ExtensionError::from),
		}
	}

}

/// Configures the Wasmtime linker with host bindings required by extensions.
///
/// This function must be called before instantiating any extension.
pub fn configure_linker(linker: &mut Linker<ExtensionState>) -> Result<(), ExtensionError> {
	/// Identity accessor used by the component model to retrieve state.
	fn f(state: &mut ExtensionState) -> &mut ExtensionState { state }

	v0_1_0::Extension::add_to_linker::<ExtensionState, ExtensionData>(linker, f)?;

	Ok(())
}

impl latest::queries::FloatModifier {
	/// Converts WIT float modifiers into host-domain query modifiers.
	pub fn into_modifier(self) -> QueryModifier {
		match self {
			FloatModifier::Setpoint => QueryModifier::Setpoint,
			FloatModifier::Threshold => QueryModifier::Threshold,
			FloatModifier::Tolerance => QueryModifier::Tolerance,
			FloatModifier::PositiveTolerance => QueryModifier::PositiveTolerance,
			FloatModifier::NegativeTolerance => QueryModifier::NegativeTolerance,
		}
	}
}

impl latest::queries::TimeModifier {
/// Converts WIT time modifiers into host-domain query modifiers.
	pub fn into_modifier(self) -> QueryModifier {
		match self {
			TimeModifier::Start => QueryModifier::StartTime,
			TimeModifier::Stop => QueryModifier::StopTime,
		}
	}
}

/// Converts a WIT-defined table cell into a host UI result cell.
///
/// This translation decouples the WASM ABI from UI rendering logic.
impl latest::types::Cell {
	pub fn into_result_cell(self) -> ResultCell {
		match self {
			latest::Cell::None => ResultCell::None,
			latest::Cell::Text(s) => ResultCell::Text(s),
			latest::Cell::Trend(t) => ResultCell::Trend(t),
			latest::Cell::Number(n) => ResultCell::Number(n),
			latest::Cell::Date(d) => ResultCell::Date(d),
			latest::Cell::Duration(d) => ResultCell::Duration(d),
			latest::Cell::Timestamps(ts) => ResultCell::Timestamp(ts),
		}
	}
}

/// Host-side utilities for handling extension execution results.
impl latest::types::ExtensionResult {
	/// Converts an extension result into an application event.
	///
	/// This is the primary boundary where extension output enters
	/// the application state machine.
	pub fn into_result(self, id: Uuid) -> ExtensionEvent {
		ExtensionEvent::Result { id, column_labels: self.column_labels.clone(), row_labels: self.row_labels.clone(), data: self.into_matrix() }
	}

	/// Converts extension table data into a contiguous, row-major matrix.
	///
	/// # Panics
	/// Panics if the extension returns non-rectangular table data.
	/// This is considered a contract violation by the extension.
	pub fn into_matrix(self) -> Matrix<ResultCell> {
		// Convert Vec<Vec<Cell>> into Vec<Vec<ResultCell>>
		let rows: Vec<Vec<ResultCell>> = self.data
			.into_iter()
			.map(|row|{
				row.into_iter()
					.map(|cell| cell.into_result_cell())
					.collect()
			})
			.collect();
		// Construct a Matrix, enforcing rectangular shape
		Matrix::from_rows(rows)
			.expect("extension returned non-rectangular table data")
	}
}

