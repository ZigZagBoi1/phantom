//! Phantom core: the data model and the on-disk store every other crate shares.

pub mod model;
pub mod settings;
pub mod store;

pub use model::*;
pub use settings::*;
pub use store::Store;
