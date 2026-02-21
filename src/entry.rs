//! Macrophage
//! Copyright (c) 2026 Joseph Hobbs
//! 
//! Macrophage marker entry type.

#[derive(Clone, Debug)]
/// Unresolved macrophage marker, used as database entry.
/// 
/// The unresolved `MarkerEntry` type is not for use by the user.  Rather,
/// they are the raw data structures stored in the macrophage database.
/// Database entries are first _resolved_ before presentation to the user.
pub struct MarkerEntry {
    /// Marker names (multiple supported).
    pub names: Vec<String>,

    /// Marker type.
    pub markertype: Option<usize>,

    /// Marker cell types.
    pub cells: Vec<usize>,

    /// Marker expression levels (corresponding to cell types).
    pub expressions: Vec<usize>,

    /// Marker description.
    pub description: String,

    /// Marker function tags.
    pub functions: Vec<usize>,

    /// Relevant pathways.
    pub pathways: Vec<usize>,

    /// Associated organs.
    pub organs: Vec<usize>,

    /// Relevant species.
    pub species: Vec<usize>,

    /// References.
    pub references: Vec<String>,
}

impl MarkerEntry {
    /// Construct a new macrophage marker entry.
    pub fn new(
        names: Vec<String>,
        markertype: Option<usize>,
        cells: Vec<usize>,
        expressions: Vec<usize>,
        description: String,
        functions: Vec<usize>,
        pathways: Vec<usize>,
        organs: Vec<usize>,
        species: Vec<usize>,
        references: Vec<String>,
    ) -> Self {
        Self {
            names,
            markertype,
            cells,
            expressions,
            description,
            functions,
            pathways,
            organs,
            species,
            references,
        }
    }
}
