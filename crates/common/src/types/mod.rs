mod matrix;
mod entries;
mod data_point;
mod result_cell;


pub use matrix::{Matrix, MatrixError};
pub use entries::{ TrendEntry, DateEntry, ExtensionEntry };
pub use data_point::DataPoint;
pub use result_cell::ResultCell;
