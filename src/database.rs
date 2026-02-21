//! Macrophage
//! Copyright (c) 2026 Joseph Hobbs
//! 
//! Macrophage marker database.

use std::{
    collections::HashSet,
    hash::Hash,
};

use pyo3::prelude::*;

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

/// Check if two vectors of a given type share any elements (helper function).
pub fn check_common<T: Clone + Eq + Hash>(vec1: &Vec<T>, vec2: &Vec<T>) -> bool {
    let h1: HashSet<T> = vec1.iter().map(|e| e.clone()).collect();
    let h2: HashSet<T> = vec2.iter().map(|e| e.clone()).collect();

    h1.intersection(&h2)
        .into_iter()
        .map(|e| e.clone())
        .collect::<HashSet<T>>()
        .len() != 0
}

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
        let mut cells: Vec<usize> = Vec::new();
        let mut expressions: Vec<usize> = Vec::new();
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

            cells.push(cell_index);
            expressions.push(expr_index);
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
            expressions,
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

    /// Given a query, return a list of resolved entries.
    pub fn __getitem__(&self, query: Query) -> Vec<Marker> {
        // Query names
        let names = query.names.clone();
    
        // Query cells
        let mut cells = Vec::new();
        for cell in query.cells {
            let index = if let Some (i) = self.cell_types.iter().position(|e| *e == cell) {
                i
            } else {
                continue;
            };

            cells.push(index);
        }

        // Query marker types
        let mut markertypes = Vec::new();
        for markertype in query.markertypes {
            let index = if let Some (i) = self.marker_types.iter().position(|e| *e == markertype) {
                i
            } else {
                continue;
            };

            markertypes.push(index);
        }

        // Query functions
        let mut functions = Vec::new();
        for function in query.functions {
            let index = if let Some (i) = self.functions.iter().position(|e| *e == function) {
                i
            } else {
                continue;
            };

            functions.push(index);
        }

        // Query pathways
        let mut pathways = Vec::new();
        for pathway in query.pathways {
            let index = if let Some (i) = self.pathways.iter().position(|e| *e == pathway) {
                i
            } else {
                continue;
            };

            pathways.push(index);
        }

        // Query organs
        let mut organs = Vec::new();
        for organ in query.organs {
            let index = if let Some (i) = self.organs.iter().position(|e| *e == organ) {
                i
            } else {
                continue;
            };

            organs.push(index);
        }

        // Query species
        let mut species = Vec::new();
        for s in query.species {
            let index = if let Some (i) = self.species.iter().position(|e| *e == s) {
                i
            } else {
                continue;
            };

            species.push(index);
        }

        // Resolve each entry
        let mut resolved = Vec::new();
        for (i, entry) in self.entries.iter().enumerate() {
            let check_names = check_common(
                &entry.names,
                &names,
            );
            let check_cells = check_common(
                &entry.cells,
                &cells,
            );
            let check_markertypes = if let Some (m) = entry.markertype {
                markertypes.contains(&m)
            } else {
                false
            };
            let check_functions = check_common(
                &entry.functions,
                &functions,
            );
            let check_pathways = check_common(
                &entry.pathways,
                &pathways,
            );
            let check_organs = check_common(
                &entry.organs,
                &organs,
            );
            let check_species = check_common(
                &entry.species,
                &species,
            );

            if check_names || check_cells || check_markertypes || check_functions || check_pathways || check_organs || check_species {
                resolved.push(self.resolve(i));
            }
        }

        // Return resolved entries, if present
        if resolved.len() > 0 {
            resolved
        } else {
            Vec::new()
        }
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
        for (i, j) in (&entry.cells).into_iter().zip(&entry.expressions) {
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
