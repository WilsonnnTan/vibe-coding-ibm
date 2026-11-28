/// Public library surface for cv-extractor.
///
/// Exposes the four core modules so that integration tests under `tests/`
/// and downstream users can import them directly.
pub mod error;
pub mod extractor;
pub mod models;
pub mod reader;
