/// Application-level errors for cv-extractor.
///
/// Every variant carries a descriptive message so that callers can present
/// meaningful output to the user without panicking.
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CvError {
    /// The file path provided by the user does not exist or is not readable.
    #[error("File not found or not readable: {path}")]
    FileNotFound { path: String },

    /// The file extension is not one of the supported types (.pdf, .docx, .txt).
    #[error("Unsupported file extension '{ext}'. Supported: .pdf, .docx, .txt")]
    UnsupportedExtension { ext: String },

    /// The file exists but contains no extractable text (e.g. scanned/image PDF).
    #[error("No text could be extracted from '{path}'. The file may be a scanned/image-only document.")]
    NoTextExtracted { path: String },

    /// The file is empty (zero bytes).
    #[error("The file '{path}' is empty.")]
    EmptyFile { path: String },

    /// A low-level I/O error while reading the file.
    #[error("I/O error reading '{path}': {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },

    /// Error while parsing a PDF.
    #[error("PDF parse error for '{path}': {msg}")]
    PdfParse { path: String, msg: String },

    /// Error while parsing a DOCX (ZIP/XML).
    #[error("DOCX parse error for '{path}': {msg}")]
    DocxParse { path: String, msg: String },

    /// A general extraction failure.
    #[error("Extraction failed: {0}")]
    Extraction(String),
}
