//! Macrophage
//! Copyright (c) 2026 Joseph Hobbs
//! 
//! Macrophage marker metadata.

use pyo3::prelude::*;

#[pyclass(eq)]
#[derive(Clone, PartialOrd, Ord, PartialEq, Eq, Hash, Debug)]
/// Cell type.
pub struct Cell {
    #[pyo3(get, set)]
    name: String,
}

#[pymethods]
impl Cell {
    #[new]
    /// Construct a new cell type.
    pub fn new(name: String) -> Self {
        Self {
            name,
        }
    }
}

#[pyclass(eq)]
#[derive(Clone, PartialOrd, Ord, PartialEq, Eq, Hash, Debug)]
/// Expression level.
pub enum ExpressionLevel {
    /// Very low.
    VeryLow,

    /// Low.
    Low,

    /// Moderate.
    Moderate,

    /// High.
    High,

    /// Very high.
    VeryHigh,
}

#[pyclass(eq)]
#[derive(Clone, PartialOrd, Ord, PartialEq, Eq, Hash, Debug)]
/// Function tag.
pub struct Function {
    #[pyo3(get, set)]
    name: String,
}

#[pymethods]
impl Function {
    #[new]
    /// Construct a new function tag.
    pub fn new(name: String) -> Self {
        Self {
            name,
        }
    }
}

#[pyclass(eq)]
#[derive(Clone, PartialOrd, Ord, PartialEq, Eq, Hash, Debug)]
/// Marker type.
pub enum MarkerType {
    /// Surface marker.
    Surface,

    /// Intracellular marker.
    Intracellular,

    /// Secreted marker.
    Secreted,

    /// Activation stimulus.
    ActivationStimulus,
}

#[pyclass(eq)]
#[derive(Clone, PartialOrd, Ord, PartialEq, Eq, Hash, Debug)]
/// Relevant organ.
pub struct Organ {
    #[pyo3(get, set)]
    name: String,
}

#[pymethods]
impl Organ {
    #[new]
    /// Construct a new organ.
    pub fn new(name: String) -> Self {
        Self {
            name,
        }
    }
}

#[pyclass(eq)]
#[derive(Clone, PartialOrd, Ord, PartialEq, Eq, Hash, Debug)]
/// Associated pathway.
pub struct Pathway {
    #[pyo3(get, set)]
    name: String,
}

#[pymethods]
impl Pathway {
    #[new]
    /// Construct a new pathway.
    pub fn new(name: String) -> Self {
        Self {
            name,
        }
    }
}

#[pyclass(eq)]
#[derive(Clone, PartialOrd, Ord, PartialEq, Eq, Hash, Debug)]
/// Relevant species.
pub struct Species {
    #[pyo3(get, set)]
    name: String,
}

#[pymethods]
impl Species {
    #[new]
    /// Construct a new species.
    pub fn new(name: String) -> Self {
        Self {
            name,
        }
    }
}
