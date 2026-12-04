#![forbid(unsafe_code)]

pub mod algorithm;
pub mod diff_utils;
pub mod patch;
pub mod text;
pub mod unified_diff_utils;
pub mod unifieddiff;

// Clean re-exports for root library usage
pub use algorithm::change::Change;
pub use algorithm::diff_algorithm::DiffAlgorithm;
pub use algorithm::diff_algorithm_factory::{
    DiffAlgorithmFactory, HistogramDiffFactory, MyersDiffFactory, MyersLinearDiffFactory,
};
pub use algorithm::diff_algorithm_listener::{DiffAlgorithmListener, NoOpListener};
pub use algorithm::histogram::HistogramDiff;
pub use algorithm::myers::myers::MyersDiff;
pub use algorithm::myers::myers_linear::MyersDiffWithLinearSpace;

pub use diff_utils::DiffUtils;

pub use patch::chunk::Chunk;
pub use patch::delta::Delta;
pub use patch::delta_type::DeltaType;
pub use patch::error::PatchError;
pub use patch::patch::Patch;
pub use patch::verify_chunk::VerifyChunk;

// Re-exports for text generation & row diffing
pub use text::diff_row::{DiffRow, Tag};
pub use text::diff_row_generator::DiffRowGenerator;
pub use text::string_utils::StringUtils;

// Re-export UnifiedDiffUtils at crate root
pub use unified_diff_utils::UnifiedDiffUtils;
pub use patch::patch_failed_exception::PatchFailedException;

// ---------------------------------------------------------------------------
// High-Level Ergonomic Convenience Functions (Drop-in API)
// ---------------------------------------------------------------------------

/// Computes the diff between two slices using the default Myers diff engine.
///
/// This is a zero-boilerplate drop-in function equivalent to `DiffUtils::diff(original, revised, None)`.
///
/// # Example
/// ```rust
/// use java_diff_utils_rs::diff;
///
/// let patch = diff(&["apple", "banana"], &["apple", "orange"]);
/// assert_eq!(patch.deltas().len(), 1);
/// ```
#[inline]
pub fn diff<T>(original: &[T], revised: &[T]) -> Patch<T>
where
    T: PartialEq + Clone + 'static,
{
    DiffUtils::diff(original, revised, None)
}

/// Computes the diff between two slices with progress tracking listener.
#[inline]
pub fn diff_with_listener<T>(
    original: &[T],
    revised: &[T],
    progress: &mut dyn DiffAlgorithmListener,
) -> Patch<T>
where
    T: PartialEq + Clone + 'static,
{
    DiffUtils::diff(original, revised, Some(progress))
}

/// Computes the line-by-line diff between two multiline strings.
///
/// # Example
/// ```rust
/// use java_diff_utils_rs::diff_lines;
///
/// let patch = diff_lines("line1\nline2", "line1\nline_edited");
/// assert_eq!(patch.deltas().len(), 1);
/// ```
#[inline]
pub fn diff_lines(source_text: &str, target_text: &str) -> Patch<String> {
    DiffUtils::diff_text(source_text, target_text, None)
}

/// Computes the inline character-by-character diff between two strings.
///
/// # Example
/// ```rust
/// use java_diff_utils_rs::diff_inline;
///
/// let patch = diff_inline("cat", "hat");
/// assert_eq!(patch.deltas().len(), 1);
/// ```
#[inline]
pub fn diff_inline(original: &str, revised: &str) -> Patch<String> {
    DiffUtils::diff_inline(original, revised)
}

/// Applies a patch to a target sequence.
///
/// # Example
/// ```rust
/// use java_diff_utils_rs::{diff, patch};
///
/// let orig = vec!["hello", "world"];
/// let rev = vec!["hello", "rust"];
/// let p = diff(&orig, &rev);
/// let result = patch(&orig, &p).unwrap();
/// assert_eq!(result, rev);
/// ```
#[inline]
pub fn patch<T>(original: &[T], patch_obj: &Patch<T>) -> Result<Vec<T>, PatchFailedException>
where
    T: PartialEq + Clone,
{
    DiffUtils::patch(original, patch_obj)
}

/// Reverses/restores a patch from a revised sequence.
#[inline]
pub fn unpatch<T>(revised: &[T], patch_obj: &Patch<T>) -> Result<Vec<T>, PatchFailedException>
where
    T: PartialEq + Clone,
{
    DiffUtils::unpatch(revised, patch_obj)
}

/// Generates unified diff output string lines from a given patch.
#[inline]
pub fn unified_diff(
    original_file_name: Option<&str>,
    revised_file_name: Option<&str>,
    original_lines: &[String],
    patch_obj: &Patch<String>,
    context_size: usize,
) -> Vec<String> {
    UnifiedDiffUtils::generate_unified_diff(
        original_file_name,
        revised_file_name,
        original_lines,
        patch_obj,
        context_size,
    )
}

/// Computes a full unified diff string directly from two text strings.
///
/// Returns a standard git/patch format string (or empty if files are identical).
///
/// # Example
/// ```rust
/// use java_diff_utils_rs::unified_diff_text;
///
/// let diff = unified_diff_text(Some("a.txt"), Some("b.txt"), "hello\nworld", "hello\nrust", 3);
/// assert!(diff.contains("--- a.txt"));
/// assert!(diff.contains("+++ b.txt"));
/// assert!(diff.contains("-world"));
/// assert!(diff.contains("+rust"));
/// ```
pub fn unified_diff_text(
    original_file_name: Option<&str>,
    revised_file_name: Option<&str>,
    original_text: &str,
    revised_text: &str,
    context_size: usize,
) -> String {
    let orig_lines: Vec<String> = original_text.lines().map(str::to_string).collect();
    let rev_lines: Vec<String> = revised_text.lines().map(str::to_string).collect();
    let p = DiffUtils::diff(&orig_lines, &rev_lines, None);
    let diff_lines = UnifiedDiffUtils::generate_unified_diff(
        original_file_name,
        revised_file_name,
        &orig_lines,
        &p,
        context_size,
    );
    if diff_lines.is_empty() {
        String::new()
    } else {
        diff_lines.join("\n") + "\n"
    }
}

/// Generates side-by-side or inline `DiffRow` records with default settings.
///
/// # Example
/// ```rust
/// use java_diff_utils_rs::generate_diff_rows;
///
/// let orig = vec!["line 1".to_string(), "line 2".to_string()];
/// let rev = vec!["line 1".to_string(), "line 2 modified".to_string()];
/// let rows = generate_diff_rows(&orig, &rev);
/// assert_eq!(rows.len(), 2);
/// ```
#[inline]
pub fn generate_diff_rows(
    original_lines: &[String],
    revised_lines: &[String],
) -> Vec<DiffRow> {
    let generator = DiffRowGenerator::create().build();
    generator.generate_diff_rows(original_lines, revised_lines)
}
