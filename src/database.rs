//! Macrophage
//! Copyright (c) 2026 Joseph Hobbs
//! 
//! Macrophage marker database.

use std::ops::Index;

use pyo3::prelude::*;
use pyo3::types::PyType;

use crate::{
    Cell,
    ExpressionLevel,
    Function,
    Marker,
    MarkerEntry,
    MarkerType,
    Organ,
    Pathway,
    Query,
    Species,
};

#[pyclass]
#[derive(Clone, Debug)]
/// Macrophage marker database.
pub struct Database {
    /// Available cell types.
    cell_types: Vec<Cell>,

    /// Available expression levels.
    expression_levels: Vec<ExpressionLevel>,

    /// Available function tags.
    functions: Vec<Function>,

    /// Available marker types.
    marker_types: Vec<MarkerType>,

    /// Available relevant organs.
    organs: Vec<Organ>,

    /// Available associated pathways.
    pathways: Vec<Pathway>,
    
    /// Available relevant species.
    species: Vec<Species>,

    /// _Unresolved_ database entries.
    /// 
    /// Database entries should be first _resolved_ before presentation
    /// to the user.
    entries: Vec<MarkerEntry>,
}

#[pymethods]
impl Database {
    #[new]
    /// Construct a new, empty database.
    pub fn new() -> Self {
        Self {
            cell_types: Vec::new(),
            expression_levels: Vec::new(),
            functions: Vec::new(),
            marker_types: Vec::new(),
            organs: Vec::new(),
            pathways: Vec::new(),
            species: Vec::new(),
            entries: Vec::new(),
        }
    }

    /// Add a marker to this database.
    /// 
    /// Given a marker, this function registers all metadata and adds the
    /// _unresolved_ marker to the database.  This makes storage and search
    /// more memory-efficient.
    pub fn add(&mut self, marker: Marker) {
        // Macrophage names
        let names = marker.names.clone();

        // Marker type
        let marker_type: Option<usize> = if let Some (m) = marker.markertype {
            // Check if this marker type is already present in the database
            let index = if let Some (i) = self.marker_types.iter().position(|e| *e == m) {
                i
            } else {
                self.marker_types.push(m);
                self.marker_types.len() - 1
            };

            Some (index)
        } else {
            None
        };

        // Cell types and expression levels
        let mut cells: Vec<(usize, usize)> = Vec::new();
        for (cell_type, expression_level) in marker.cells {
            // Check if this cell type is already present in the database
            let cell_index = if let Some (i) = self.cell_types.iter().position(|e| *e == cell_type) {
                i
            } else {
                self.cell_types.push(cell_type);
                self.cell_types.len() - 1
            };

            // Check if this expression level is already present in the database
            let expr_index = if let Some (i) = self.expression_levels.iter().position(|e| *e == expression_level) {
                i
            } else {
                self.expression_levels.push(expression_level);
                self.expression_levels.len() - 1
            };

            cells.push((cell_index, expr_index));
        }

        // Marker description
        let description = marker.description.clone();

        // Functions
        let mut functions: Vec<usize> = Vec::new();
        for function in marker.functions {
            // Check if this function is already present in the database
            let index = if let Some (i) = self.functions.iter().position(|e| *e == function) {
                i
            } else {
                self.functions.push(function);
                self.functions.len() - 1
            };

            functions.push(index);
        }

        // Pathways
        let mut pathways: Vec<usize> = Vec::new();
        for pathway in marker.pathways {
            // Check if this pathway is already present in the database
            let index = if let Some (i) = self.pathways.iter().position(|e| *e == pathway) {
                i
            } else {
                self.pathways.push(pathway);
                self.pathways.len() - 1
            };

            pathways.push(index);
        }
    
        // Organs
        let mut organs: Vec<usize> = Vec::new();
        for organ in marker.organs {
            // Check if this organ is already present in the database
            let index = if let Some (i) = self.organs.iter().position(|e| *e == organ) {
                i
            } else {
                self.organs.push(organ);
                self.organs.len() - 1
            };

            organs.push(index);
        }

        // Species
        let mut species: Vec<usize> = Vec::new();
        for s in marker.species {
            // Check if this species is already present in the database
            let index = if let Some (i) = self.species.iter().position(|e| *e == s) {
                i
            } else {
                self.species.push(s);
                self.species.len() - 1
            };

            species.push(index);
        }

        // References
        let references = marker.references.clone();

        // Unresolved marker
        let entry = MarkerEntry::new(
            names,
            marker_type,
            cells,
            description,
            functions,
            pathways,
            organs,
            species,
            references,
        );

        // Store unresolved marker
        self.entries.push(entry);
    }

    /// Return a string representation of this database.
    /// 
    /// __TODO__ this will be removed later, only for debugging.
    pub fn __str__(&self) -> String {
        format!("{:#?}", self)
    }

    /// Resolve a given entry.
    /// 
    /// __TODO__ this will be removed later, only for debugging.
    pub fn resolve_entry(&self, index: usize) -> Marker {
        self.resolve(index)
    }

    /// Given a query, return a list of resolved entries.
    pub fn __get__(&self, _cls: &Bound<'_, PyType>, query: Query) -> Vec<Marker> {
        self[query].clone()
    }
}

impl Database {
    /// Given an entry's index, resolve the entry at that index.
    pub fn resolve(&self, index: usize) -> Marker {
        // Get unresolved entry
        let entry = &self.entries[index];

        // Construct empty resolved entry
        let mut marker = Marker::new();

        // Resolve name
        marker.names = entry.names.clone();

        // Resolve marker type
        marker.markertype = if let Some (m) = entry.markertype {
            Some (self.marker_types[m].to_owned())
        } else {
            None 
        };

        // Resolve cell types and expression levels
        for (i, j) in &entry.cells {
            marker.cells.push((
                self.cell_types[*i].to_owned(),
                self.expression_levels[*j].to_owned(),
            ))
        }

        // Resolve description
        marker.description = entry.description.clone();

        // Resolve functions
        for i in &entry.functions {
            marker.functions.push(self.functions[*i].to_owned());
        }

        // Resolve pathways
        for i in &entry.pathways {
            marker.pathways.push(self.pathways[*i].to_owned());
        }

        // Resolve organs
        for i in &entry.organs {
            marker.organs.push(self.organs[*i].to_owned());
        }

        // Resolve species
        for i in &entry.species {
            marker.species.push(self.species[*i].to_owned());
        }

        // Resolve references
        marker.references = entry.references.clone();

        marker
    }
}

impl Index<Query> for Database {
    type Output = Vec<Marker>;

    fn index(&self, query: Query) -> &Self::Output {
        todo!()
    }
}
