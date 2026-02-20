//! Macrophage
//! Copyright (c) 2026 Joseph Hobbs
//! 
//! Database query.

use pyo3::prelude::*;

#[pyclass]
#[derive(Clone, Debug)]
/// Database query.
/// 
/// Queries are constructed by the user and passed to the `Database` object for
/// search and entry resolution.
pub struct Query {

}
