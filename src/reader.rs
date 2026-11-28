/// Text extraction from CV files.
///
/// Supports PDF (via pdf-extract), DOCX (ZIP + word/document.xml), and plain TXT.
/// Returns a single `String` of normalized plain text ready for the extractor.
use std::{
    fs,
    io::Read,
    path::Path,
};

use quick_xml::events::Event;
use quick_xml::reader::Reader as XmlReader;
use zip::ZipArchive;

use crate::error::CvError;

// Maximum file size we will attempt to read (50 MB).
const MAX_FILE_BYTES: u64 = 50 * 1024 * 1024;

// ── public entry point ───────────────────────────────────────────────────────

/// Extract plain text from a CV file.
///
/// Dispatches to the appropriate reader based on file extension.
/// Returns `CvError::NoTextExtracted` when the file yields no printable text.
pub fn extract_text(path: &Path) -> Result<String, CvError> {
    // --- existence + size check ---
    let meta = fs::metadata(path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            CvError::FileNotFound {
                path: path.display().to_string(),
            }
        } else {
            CvError::Io {
                path: path.display().to_string(),
                source: e,
            }
        }
    })?;
    if meta.len() == 0 {
        return Err(CvError::EmptyFile {
            path: path.display().to_string(),
        });
    }
    if meta.len() > MAX_FILE_BYTES {
        return Err(CvError::Extraction(format!(
            "File is too large ({} MB). Maximum supported size is 50 MB.",
            meta.len() / 1_048_576
        )));
    }

    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    let raw = match ext.as_str() {
        "pdf" => extract_pdf(path)?,
        "docx" => extract_docx(path)?,
        "txt" => extract_txt(path)?,
        other => {
            return Err(CvError::UnsupportedExtension {
                ext: other.to_string(),
            })
        }
    };

    let normalized = normalize_text(&raw);
    if normalized.trim().is_empty() {
        return Err(CvError::NoTextExtracted {
            path: path.display().to_string(),
        });
    }
    Ok(normalized)
}

// ── PDF ───────────────────────────────────────────────────────────────────────

/// Extract text from a PDF using `pdf-extract`.
fn extract_pdf(path: &Path) -> Result<String, CvError> {
    let bytes = fs::read(path).map_err(|e| CvError::Io {
        path: path.display().to_string(),
        source: e,
    })?;

    pdf_extract::extract_text_from_mem(&bytes).map_err(|e| CvError::PdfParse {
        path: path.display().to_string(),
        msg: e.to_string(),
    })
}

// ── DOCX ──────────────────────────────────────────────────────────────────────

/// Extract text from a DOCX file by reading `word/document.xml` from the ZIP.
fn extract_docx(path: &Path) -> Result<String, CvError> {
    let file = fs::File::open(path).map_err(|e| CvError::Io {
        path: path.display().to_string(),
        source: e,
    })?;

    let mut archive = ZipArchive::new(file).map_err(|e| CvError::DocxParse {
        path: path.display().to_string(),
        msg: e.to_string(),
    })?;

    let mut xml_content = String::new();
    {
        let mut doc_xml = archive
            .by_name("word/document.xml")
            .map_err(|e| CvError::DocxParse {
                path: path.display().to_string(),
                msg: format!("word/document.xml not found: {e}"),
            })?;
        doc_xml
            .read_to_string(&mut xml_content)
            .map_err(|e| CvError::Io {
                path: path.display().to_string(),
                source: e,
            })?;
    }

    parse_docx_xml(&xml_content).map_err(|e| CvError::DocxParse {
        path: path.display().to_string(),
        msg: e,
    })
}

/// Walk the DOCX XML and collect text from `<w:t>` nodes, inserting spaces
/// at paragraph (`<w:p>`) and run (`<w:r>`) boundaries.
fn parse_docx_xml(xml: &str) -> Result<String, String> {
    let mut reader = XmlReader::from_str(xml);
    reader.config_mut().trim_text(true);

    let mut text = String::new();
    let mut in_wt = false;

    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                let local = e
                    .local_name();
                let name = std::str::from_utf8(local.as_ref()).unwrap_or("");
                match name {
                    "p" | "tr" => text.push('\n'),
                    "t" => in_wt = true,
                    _ => {}
                }
            }
            Ok(Event::End(ref e)) => {
                let local = e.local_name();
                let name = std::str::from_utf8(local.as_ref()).unwrap_or("");
                if name == "t" {
                    in_wt = false;
                }
            }
            Ok(Event::Text(e)) if in_wt => {
                let t = e.unescape().map_err(|e| e.to_string())?;
                text.push_str(&t);
                text.push(' ');
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(e.to_string()),
            _ => {}
        }
    }
    Ok(text)
}

// ── TXT ───────────────────────────────────────────────────────────────────────

/// Read a plain-text file, handling non-UTF-8 gracefully with lossy conversion.
fn extract_txt(path: &Path) -> Result<String, CvError> {
    let bytes = fs::read(path).map_err(|e| CvError::Io {
        path: path.display().to_string(),
        source: e,
    })?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

// ── normalization ─────────────────────────────────────────────────────────────

/// Normalize raw extracted text:
/// - Replace Windows line endings.
/// - Replace common bullet Unicode characters with ASCII hyphen.
/// - Collapse runs of blank lines to a single blank line.
/// - Trim leading / trailing whitespace.
pub fn normalize_text(raw: &str) -> String {
    // Windows CRLF → LF
    let s = raw.replace("\r\n", "\n").replace('\r', "\n");

    // Common bullet / list characters → '-'
    let s = s.replace(['•', '·', '◦', '▪', '▸', '‣', '⁃', '\u{2022}'], "-");

    // Collapse 3+ consecutive newlines to 2
    let mut out = String::with_capacity(s.len());
    let mut blank_count = 0u32;
    for line in s.lines() {
        if line.trim().is_empty() {
            blank_count += 1;
            if blank_count <= 1 {
                out.push('\n');
            }
        } else {
            blank_count = 0;
            out.push_str(line);
            out.push('\n');
        }
    }
    out.trim().to_string()
}

// ── tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_bullets() {
        let raw = "• Python\n• Rust\n◦ Go";
        let n = normalize_text(raw);
        assert!(n.contains("- Python"));
        assert!(n.contains("- Rust"));
        assert!(n.contains("- Go"));
    }

    #[test]
    fn normalize_collapses_blank_lines() {
        let raw = "Line 1\n\n\n\nLine 2";
        let n = normalize_text(raw);
        // should have at most one blank line between the two content lines
        assert!(!n.contains("\n\n\n"));
    }

    #[test]
    fn docx_xml_parsing() {
        let xml = r#"<?xml version="1.0"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    <w:p><w:r><w:t>Hello</w:t></w:r><w:r><w:t>World</w:t></w:r></w:p>
    <w:p><w:r><w:t>Second line</w:t></w:r></w:p>
  </w:body>
</w:document>"#;
        let result = parse_docx_xml(xml).unwrap();
        assert!(result.contains("Hello"));
        assert!(result.contains("World"));
        assert!(result.contains("Second line"));
    }
}
