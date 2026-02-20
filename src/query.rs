//! Macrophage
//! Copyright (c) 2026 Joseph Hobbs
//! 
//! Database query.

use pyo3::prelude::*;

use crate::{
    Cell,
    Function,
    MarkerType,
    Organ,
    Pathway,
    Species,
};

#[pyclass]
#[derive(Clone, Debug)]
/// Database query.
/// 
/// Queries are constructed by the user and passed to the `Database` object for
/// search and entry resolution.
pub struct Query {
    #[pyo3(get, set)]
    /// Names.
    names: Vec<String>,

    #[pyo3(get, set)]
    /// Associated cell types.
    cells: Vec<Cell>,

    #[pyo3(get, set)]
    /// Marker types.
    markertypes: Vec<MarkerType>,

    #[pyo3(get, set)]
    /// Functions.
    functions: Vec<Function>,

    #[pyo3(get, set)]
    /// Pathways.
    pathways: Vec<Pathway>,

    #[pyo3(get, set)]
    /// Organs.
    organs: Vec<Organ>,

    #[pyo3(get, set)]
    /// Species.
    species: Vec<Species>,
}

#[pymethods]
impl Query {
    #[new]
    /// Construct a new, empty query.
    pub fn new() -> Self {
        Self {
            names: Vec::new(),
            cells: Vec::new(),
            markertypes: Vec::new(),
            functions: Vec::new(),
            pathways: Vec::new(),
            organs: Vec::new(),
            species: Vec::new(),
        }
    }
}
