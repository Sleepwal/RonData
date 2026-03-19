pub mod error;
pub mod event;

pub use error::{DbError, Result};
pub use event::{DbCommand, DbResult};
