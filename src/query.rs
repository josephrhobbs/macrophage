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
    pub names: Vec<String>,

    #[pyo3(get, set)]
    /// Associated cell types.
    pub cells: Vec<Cell>,

    #[pyo3(get, set)]
    /// Marker types.
    pub markertypes: Vec<MarkerType>,

    #[pyo3(get, set)]
    /// Functions.
    pub functions: Vec<Function>,

    #[pyo3(get, set)]
    /// Pathways.
    pub pathways: Vec<Pathway>,

    #[pyo3(get, set)]
    /// Organs.
    pub organs: Vec<Organ>,

    #[pyo3(get, set)]
    /// Species.
    pub species: Vec<Species>,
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
