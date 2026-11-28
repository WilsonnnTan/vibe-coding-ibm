/// Integration tests that exercise the full pipeline against the sample CV files
/// in `samples/`.
///
/// Each test reads a real file on disk, runs `reader::extract_text` →
/// `extractor::extract`, and asserts that the key fields expected from that
/// specific sample are present and correct.
use std::path::Path;

use cv_extractor::{extractor, reader};

// ── helpers ───────────────────────────────────────────────────────────────────

/// Return the workspace root so tests work regardless of the current directory.
/// `cargo test` sets `CARGO_MANIFEST_DIR` to the package root.
fn manifest_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn sample(name: &str) -> std::path::PathBuf {
    manifest_dir().join("samples").join(name)
}

// ── English sample ────────────────────────────────────────────────────────────

#[test]
fn english_sample_text_extraction() {
    let path = sample("cv_english.txt");
    assert!(path.exists(), "sample file not found: {}", path.display());

    let text = reader::extract_text(&path)
        .expect("extract_text should succeed for cv_english.txt");

    // Basic sanity: the raw text must contain the candidate name and email.
    assert!(text.contains("Jane Smith"), "name not found in extracted text");
    assert!(
        text.contains("jane.smith@email.com"),
        "email not found in extracted text"
    );
}

#[test]
fn english_sample_email() {
    let path = sample("cv_english.txt");
    let text = reader::extract_text(&path).unwrap();
    let cv = extractor::extract(&text);
    assert_eq!(
        cv.email.as_deref(),
        Some("jane.smith@email.com"),
        "email mismatch"
    );
}

#[test]
fn english_sample_phone() {
    let path = sample("cv_english.txt");
    let text = reader::extract_text(&path).unwrap();
    let cv = extractor::extract(&text);
    let phone = cv.phone.expect("phone should be extracted");
    // The digit sequence 5551234567 must appear somewhere in the matched string.
    let digits: String = phone.chars().filter(|c| c.is_ascii_digit()).collect();
    assert!(
        digits.contains("5551234567"),
        "unexpected phone digits: {digits}"
    );
}

#[test]
fn english_sample_linkedin() {
    let path = sample("cv_english.txt");
    let text = reader::extract_text(&path).unwrap();
    let cv = extractor::extract(&text);
    assert_eq!(
        cv.linkedin.as_deref(),
        Some("https://linkedin.com/in/janesmith"),
    );
}

#[test]
fn english_sample_github() {
    let path = sample("cv_english.txt");
    let text = reader::extract_text(&path).unwrap();
    let cv = extractor::extract(&text);
    assert_eq!(
        cv.github.as_deref(),
        Some("https://github.com/janesmith"),
    );
}

#[test]
fn english_sample_education() {
    let path = sample("cv_english.txt");
    let text = reader::extract_text(&path).unwrap();
    let cv = extractor::extract(&text);

    assert_eq!(cv.education.len(), 2, "expected 2 education entries");

    let mit = &cv.education[0];
    assert!(
        mit.institution
            .as_deref()
            .unwrap_or("")
            .contains("Massachusetts Institute"),
        "first institution should be MIT, got: {:?}",
        mit.institution
    );
    assert_eq!(mit.year_start.as_deref(), Some("2010"));
    assert_eq!(mit.year_end.as_deref(), Some("2014"));

    let stanford = &cv.education[1];
    assert!(
        stanford
            .institution
            .as_deref()
            .unwrap_or("")
            .contains("Stanford"),
        "second institution should be Stanford, got: {:?}",
        stanford.institution
    );
}

#[test]
fn english_sample_work_experience() {
    let path = sample("cv_english.txt");
    let text = reader::extract_text(&path).unwrap();
    let cv = extractor::extract(&text);

    assert_eq!(cv.work_experience.len(), 2, "expected 2 work entries");

    let senior = &cv.work_experience[0];
    assert!(
        senior
            .position
            .as_deref()
            .unwrap_or("")
            .contains("Senior Software Engineer"),
        "first position mismatch: {:?}",
        senior.position
    );
    assert!(
        senior
            .company
            .as_deref()
            .unwrap_or("")
            .contains("Acme Corporation"),
        "first company mismatch: {:?}",
        senior.company
    );
    assert_eq!(senior.start.as_deref(), Some("2019"));
}

#[test]
fn english_sample_skills_non_empty() {
    let path = sample("cv_english.txt");
    let text = reader::extract_text(&path).unwrap();
    let cv = extractor::extract(&text);

    assert!(!cv.skills.is_empty(), "skills should not be empty");
    // Spot-check a few expected skills.
    let joined = cv.skills.join(",").to_lowercase();
    assert!(joined.contains("rust"), "Rust missing from skills: {joined}");
    assert!(joined.contains("python"), "Python missing from skills: {joined}");
    assert!(joined.contains("docker"), "Docker missing from skills: {joined}");
}

#[test]
fn english_sample_certifications() {
    let path = sample("cv_english.txt");
    let text = reader::extract_text(&path).unwrap();
    let cv = extractor::extract(&text);

    assert_eq!(cv.certifications.len(), 3, "expected 3 certifications");
    let joined = cv.certifications.join("|");
    assert!(joined.contains("AWS"), "AWS cert missing: {joined}");
    assert!(joined.contains("Google Cloud"), "GCP cert missing: {joined}");
}

#[test]
fn english_sample_languages() {
    let path = sample("cv_english.txt");
    let text = reader::extract_text(&path).unwrap();
    let cv = extractor::extract(&text);

    assert!(!cv.languages.is_empty(), "languages should not be empty");
    let joined = cv.languages.join(",").to_lowercase();
    assert!(joined.contains("english"), "English missing: {joined}");
    assert!(joined.contains("spanish"), "Spanish missing: {joined}");
}

// ── Indonesian sample ─────────────────────────────────────────────────────────

#[test]
fn indonesian_sample_text_extraction() {
    let path = sample("cv_indonesia.txt");
    assert!(path.exists(), "sample file not found: {}", path.display());

    let text = reader::extract_text(&path)
        .expect("extract_text should succeed for cv_indonesia.txt");

    assert!(text.contains("Budi Santoso"), "name not found in extracted text");
    assert!(
        text.contains("budi.santoso@email.co.id"),
        "email not found in extracted text"
    );
}

#[test]
fn indonesian_sample_email() {
    let path = sample("cv_indonesia.txt");
    let text = reader::extract_text(&path).unwrap();
    let cv = extractor::extract(&text);
    assert_eq!(
        cv.email.as_deref(),
        Some("budi.santoso@email.co.id"),
    );
}

#[test]
fn indonesian_sample_phone() {
    let path = sample("cv_indonesia.txt");
    let text = reader::extract_text(&path).unwrap();
    let cv = extractor::extract(&text);
    let phone = cv.phone.expect("phone should be extracted");
    let digits: String = phone.chars().filter(|c| c.is_ascii_digit()).collect();
    // +62 812-3456-7890 → digits contain 628123456789
    assert!(
        digits.contains("62") || digits.contains("812"),
        "unexpected phone digits: {digits}"
    );
}

#[test]
fn indonesian_sample_linkedin() {
    let path = sample("cv_indonesia.txt");
    let text = reader::extract_text(&path).unwrap();
    let cv = extractor::extract(&text);
    assert_eq!(
        cv.linkedin.as_deref(),
        Some("https://linkedin.com/in/budisantoso"),
    );
}

#[test]
fn indonesian_sample_education() {
    let path = sample("cv_indonesia.txt");
    let text = reader::extract_text(&path).unwrap();
    let cv = extractor::extract(&text);

    assert_eq!(cv.education.len(), 2, "expected 2 education entries");

    let ui = &cv.education[0];
    assert!(
        ui.institution
            .as_deref()
            .unwrap_or("")
            .contains("Universitas Indonesia"),
        "first institution should be UI, got: {:?}",
        ui.institution
    );
    assert_eq!(ui.year_start.as_deref(), Some("2013"));
    assert_eq!(ui.year_end.as_deref(), Some("2017"));
}

#[test]
fn indonesian_sample_work_experience() {
    let path = sample("cv_indonesia.txt");
    let text = reader::extract_text(&path).unwrap();
    let cv = extractor::extract(&text);

    assert_eq!(cv.work_experience.len(), 2, "expected 2 work entries");

    let first = &cv.work_experience[0];
    assert!(
        first
            .company
            .as_deref()
            .unwrap_or("")
            .contains("PT Teknologi Maju"),
        "first company mismatch: {:?}",
        first.company
    );
    assert_eq!(first.start.as_deref(), Some("2019"));
}

#[test]
fn indonesian_sample_skills_non_empty() {
    let path = sample("cv_indonesia.txt");
    let text = reader::extract_text(&path).unwrap();
    let cv = extractor::extract(&text);

    assert!(!cv.skills.is_empty(), "skills should not be empty");
    let joined = cv.skills.join(",").to_lowercase();
    assert!(joined.contains("kotlin"), "Kotlin missing: {joined}");
    assert!(joined.contains("docker"), "Docker missing: {joined}");
}

#[test]
fn indonesian_sample_certifications() {
    let path = sample("cv_indonesia.txt");
    let text = reader::extract_text(&path).unwrap();
    let cv = extractor::extract(&text);

    assert_eq!(cv.certifications.len(), 3, "expected 3 certifications");
    let joined = cv.certifications.join("|");
    assert!(joined.contains("Google"), "Google cert missing: {joined}");
    assert!(joined.contains("AWS"), "AWS cert missing: {joined}");
}

#[test]
fn indonesian_sample_languages() {
    let path = sample("cv_indonesia.txt");
    let text = reader::extract_text(&path).unwrap();
    let cv = extractor::extract(&text);

    assert!(!cv.languages.is_empty(), "languages should not be empty");
    let joined = cv.languages.join(",").to_lowercase();
    assert!(joined.contains("indonesia"), "Indonesian missing: {joined}");
    assert!(joined.contains("inggris"), "Inggris missing: {joined}");
}

// ── error-path / edge-case tests ──────────────────────────────────────────────

#[test]
fn missing_file_returns_error() {
    use cv_extractor::error::CvError;
    let path = Path::new("samples/does_not_exist.txt");
    let result = reader::extract_text(path);
    assert!(
        matches!(result, Err(CvError::FileNotFound { .. })),
        "expected FileNotFound, got: {result:?}"
    );
}

#[test]
fn unsupported_extension_returns_error() {
    use cv_extractor::error::CvError;
    // Write a temp file with an unsupported extension.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("resume.odt");
    std::fs::write(&path, b"dummy content").unwrap();
    let result = reader::extract_text(&path);
    assert!(
        matches!(result, Err(CvError::UnsupportedExtension { .. })),
        "expected UnsupportedExtension, got: {result:?}"
    );
}

#[test]
fn empty_file_returns_error() {
    use cv_extractor::error::CvError;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("empty.txt");
    std::fs::write(&path, b"").unwrap();
    let result = reader::extract_text(&path);
    assert!(
        matches!(result, Err(CvError::EmptyFile { .. })),
        "expected EmptyFile, got: {result:?}"
    );
}

#[test]
fn whitespace_only_file_returns_no_text_extracted() {
    use cv_extractor::error::CvError;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("blank.txt");
    std::fs::write(&path, b"   \n\n   \n").unwrap();
    let result = reader::extract_text(&path);
    assert!(
        matches!(result, Err(CvError::NoTextExtracted { .. })),
        "expected NoTextExtracted, got: {result:?}"
    );
}
