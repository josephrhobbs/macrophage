//! Macrophage
//! Copyright (c) 2026 Joseph Hobbs
//! 
//! Resolved macrophage marker type.

use pyo3::prelude::*;

use crate::{
    Cell,
    ExpressionLevel,
    Function,
    MarkerType,
    Organ,
    Pathway,
    Species,
};

#[pyclass(eq)]
#[derive(Clone, PartialOrd, Ord, PartialEq, Eq, Debug)]
/// Resolved macrophage marker.
/// 
/// Resolved macrophage markers are presented to the user.  They are not used as database
/// entries as they take up significant memory.  To construct database entries in Rust, use
/// the `MarkerEntry` structure.  The `MarkerEntry` structure is not available to the Python
/// interface.
pub struct Marker {
    #[pyo3(get, set)]
    /// Marker names (multiple supported).
    pub names: Vec<String>,

    #[pyo3(get, set)]
    /// Marker type.
    pub markertype: Option<MarkerType>,

    #[pyo3(get, set)]
    /// Marker cell types and corresponding expression levels.
    pub cells: Vec<(Cell, ExpressionLevel)>,

    #[pyo3(get, set)]
    /// Marker description.
    pub description: String,

    #[pyo3(get, set)]
    /// Marker function tags.
    pub functions: Vec<Function>,

    #[pyo3(get, set)]
    /// Relevant pathways.
    pub pathways: Vec<Pathway>,

    #[pyo3(get, set)]
    /// Associated organs.
    pub organs: Vec<Organ>,

    #[pyo3(get, set)]
    /// Relevant species.
    pub species: Vec<Species>,

    #[pyo3(get, set)]
    /// References.
    pub references: Vec<String>,
}

#[pymethods]
impl Marker {
    #[new]
    /// Construct a new marker.
    pub fn new() -> Self {
        Self {
            names: Vec::new(),
            markertype: None,
            cells: Vec::new(),
            description: String::new(),
            functions: Vec::new(),
            pathways: Vec::new(),
            organs: Vec::new(),
            species: Vec::new(),
            references: Vec::new(),
        }
    }
}
