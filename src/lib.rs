//! Macrophage
//! Copyright (c) 2026 Joseph Hobbs
//! 
//! Database framework for searching and analyzing macrophage markers.

#![deny(missing_docs)]
#![deny(dead_code)]
#![deny(unused_imports)]

mod database;
mod entry;
mod marker;
mod metadata;
mod query;

use pyo3::prelude::*;

pub use database::Database;
pub use entry::MarkerEntry;
pub use marker::Marker;
pub use metadata::{
    Cell,
    ExpressionLevel,
    Function,
    MarkerType,
    Organ,
    Pathway,
    Species,
};
pub use query::Query;

#[pymodule]
/// Macrophage: a database framework for searching and analyzing macrophage markers and stimuli.
/// Powered by the Rust Programming Language.
mod macrophage {
    #[pymodule_export]
    use crate::Database;

    #[pymodule_export]
    use crate::Marker;

    #[pymodule_export]
    use crate::Query;

    #[pymodule_export]
    use crate::properties;
}

#[pymodule]
/// Macrophage properties.
mod properties {
    #[pymodule_export]
    use crate::Cell;
    
    #[pymodule_export]
    use crate::ExpressionLevel;

    #[pymodule_export]
    use crate::Function;

    #[pymodule_export]
    use crate::MarkerType;

    #[pymodule_export]
    use crate::Organ;

    #[pymodule_export]
    use crate::Pathway;

    #[pymodule_export]
    use crate::Species;
}
