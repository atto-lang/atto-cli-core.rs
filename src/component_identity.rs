//! Source-observed component identity only; not release admission or resolution.
//! The launcher remains the authority for pinned catalog entries.
pub const LAUNCHER_BASELINE: &str = "d0b687afb793dad0aebe69ed79eddb0df5551f3f";
pub const COMPONENTS: &[(&str, &str)] = &[
    ("build", "atto-build"),
    ("compiler", "attoc"),
    ("coverage", "atto-coverage"),
    ("debug", "atto-debug"),
    ("debugger", "atto-debugger"),
    ("format", "atto-format"),
    ("gen", "atto-gen"),
    ("index", "atto-index"),
    ("replay", "atto-replay"),
    ("run", "atto-run"),
    ("runtime", "oreslang-compiler"),
    ("test", "atto-test"),
    ("wasm-compiler", "attoc"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionError {
    Empty,
    Unknown,
    Duplicate,
}

pub fn executable(id: &str) -> Option<&'static str> {
    COMPONENTS.binary_search_by_key(&id, |entry| entry.0)
        .ok().map(|index| COMPONENTS[index].1)
}

/// Preserve caller order, rejecting the entire selection on any error.
/// Equal executable names do not imply equal component IDs.
pub fn selection<'a>(ids: &[&'a str]) -> Result<Vec<(&'a str, &'static str)>, SelectionError> {
    if ids.is_empty() {
        return Err(SelectionError::Empty);
    }
    let mut result = Vec::new();
    for &id in ids {
        let bin = executable(id).ok_or(SelectionError::Unknown)?;
        if result.iter().any(|(existing, _)| *existing == id) {
            return Err(SelectionError::Duplicate);
        }
        result.push((id, bin));
    }
    Ok(result)
}
