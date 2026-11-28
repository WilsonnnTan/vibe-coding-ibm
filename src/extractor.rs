/// Information extractor: parses plain CV text into a `CvData` struct.
///
/// Strategy:
/// 1. Use regex to pull out email, phone, and URLs anywhere in the text.
/// 2. Split the text into named sections using common English / Indonesian headers.
/// 3. Parse each section with simple heuristics.
use lazy_static::lazy_static;
use regex::Regex;

use crate::models::{CvData, EducationEntry, WorkEntry};

// ── compiled regexes (compiled once) ─────────────────────────────────────────

lazy_static! {
    /// RFC-5322-inspired email regex.
    static ref RE_EMAIL: Regex =
        Regex::new(r"(?i)[a-z0-9._%+\-]+@[a-z0-9.\-]+\.[a-z]{2,}")
            .expect("RE_EMAIL");

    /// Phone: international (+62…), local (08…), or spaced groups.
    static ref RE_PHONE: Regex =
        Regex::new(r"(?x)
            (\+?\d{1,3}[\s\-]?)?         # optional country code
            (\(?\d{2,4}\)?[\s\-]?)       # area code
            \d{3,5}[\s\-]?\d{3,5}        # number body
        ").expect("RE_PHONE");

    /// LinkedIn profile URL.
    static ref RE_LINKEDIN: Regex =
        Regex::new(r"(?i)https?://(?:www\.)?linkedin\.com/in/[^\s,]+")
            .expect("RE_LINKEDIN");

    /// GitHub profile URL.
    static ref RE_GITHUB: Regex =
        Regex::new(r"(?i)https?://(?:www\.)?github\.com/[^\s,]+")
            .expect("RE_GITHUB");

    /// Generic portfolio / website URL (not LinkedIn/GitHub).
    static ref RE_URL: Regex =
        Regex::new(r"(?i)https?://[^\s,]+")
            .expect("RE_URL");

    /// Year range: "2018 – 2022", "2018-2022", "2018 – Present", etc.
    static ref RE_YEAR_RANGE: Regex =
        Regex::new(r"(?i)(\d{4})\s*[-–—]\s*(\d{4}|present|sekarang|now)")
            .expect("RE_YEAR_RANGE");

    /// Standalone year (4 digits starting with 19xx or 20xx).
    static ref RE_YEAR: Regex =
        Regex::new(r"\b(19|20)\d{2}\b")
            .expect("RE_YEAR");

    /// Section header detection (English + Indonesian).
    ///
    /// Matches a line that consists of nothing but a known header keyword
    /// (optionally surrounded by whitespace).  Uses `(?im)` for
    /// case-insensitive, multi-line matching.  No verbose mode — all
    /// alternatives are listed inline, separated only by `|`.
    static ref RE_SECTION: Regex = Regex::new(
        concat!(
            r"(?im)^\s*(?P<hdr>",
            // Experience
            r"work experience|professional experience|experience|",
            r"pengalaman kerja|pengalaman profesional|pengalaman|",
            // Education
            r"education|educational background|riwayat pendidikan|pendidikan|",
            // Skills
            r"skills|skill|technical skills|technical skill|keahlian|kemampuan|kompetensi|",
            // Summary / objective
            r"summary|professional summary|objective|career objective|",
            r"ringkasan|profil singkat|profil|",
            // Certifications
            r"certifications|certification|licenses and certifications|licenses & certifications|",
            r"sertifikasi|sertifikat|lisensi|",
            // Languages
            r"languages|language|bahasa yang dikuasai|bahasa|",
            // Projects
            r"projects|project|proyek|",
            // Interests / Hobbies
            r"interests|interest|hobbies|minat|hobi",
            r")\s*$"
        )
    ).expect("RE_SECTION");
}

// ── public entry point ────────────────────────────────────────────────────────

/// Parse a plain-text CV into structured `CvData`.
///
/// Never returns an error; missing fields are `None` / empty `Vec`.
pub fn extract(text: &str) -> CvData {
    // 1. Global regex extractions (email, phone, URLs)
    let portfolio = RE_URL.find_iter(text).find_map(|m| {
        let u = m.as_str();
        if !u.to_lowercase().contains("linkedin.com")
            && !u.to_lowercase().contains("github.com")
        {
            Some(u.to_string())
        } else {
            None
        }
    });

    let mut cv = CvData {
        email: extract_email(text),
        phone: extract_phone(text),
        linkedin: RE_LINKEDIN.find(text).map(|m| m.as_str().to_string()),
        github: RE_GITHUB.find(text).map(|m| m.as_str().to_string()),
        portfolio,
        ..CvData::default()
    };

    // 2. Split into sections
    let sections = split_sections(text);

    // 3. Parse each section
    for (header, body) in &sections {
        let hdr = header.to_lowercase();
        if is_experience_header(&hdr) {
            cv.work_experience = parse_work_experience(body);
        } else if is_education_header(&hdr) {
            cv.education = parse_education(body);
        } else if is_skills_header(&hdr) {
            cv.skills = parse_list_items(body);
        } else if is_summary_header(&hdr) {
            cv.summary = Some(body.trim().to_string());
        } else if is_cert_header(&hdr) {
            cv.certifications = parse_list_items(body);
        } else if is_language_header(&hdr) {
            cv.languages = parse_list_items(body);
        }
    }

    // 4. Name and location come from the "header block" (lines before first section).
    let header_block = sections
        .first()
        .filter(|(h, _)| h == "__header__")
        .map(|(_, b)| b.as_str())
        .unwrap_or("");
    cv.full_name = extract_name(header_block, &cv.email);
    cv.location = extract_location(header_block);

    cv
}

// ── section splitting ─────────────────────────────────────────────────────────

type Section = (String, String);

/// Split `text` into `(header, body)` pairs.
/// The first tuple has header `"__header__"` and contains everything before
/// the first recognized section header.
fn split_sections(text: &str) -> Vec<Section> {
    let mut sections: Vec<Section> = Vec::new();
    let mut current_header = "__header__".to_string();
    let mut current_body = String::new();

    for line in text.lines() {
        if let Some(cap) = RE_SECTION.captures(line) {
            // Save previous section
            sections.push((current_header.clone(), current_body.clone()));
            current_header = cap["hdr"].trim().to_string();
            current_body.clear();
        } else {
            current_body.push_str(line);
            current_body.push('\n');
        }
    }
    // Push last section
    sections.push((current_header, current_body));
    sections
}

// ── header classifiers ────────────────────────────────────────────────────────

fn is_experience_header(h: &str) -> bool {
    matches!(
        h,
        "work experience"
            | "professional experience"
            | "experience"
            | "pengalaman kerja"
            | "pengalaman profesional"
            | "pengalaman"
    )
}

fn is_education_header(h: &str) -> bool {
    matches!(
        h,
        "education"
            | "educational background"
            | "riwayat pendidikan"
            | "pendidikan"
    )
}

fn is_skills_header(h: &str) -> bool {
    matches!(
        h,
        "skills"
            | "skill"
            | "technical skills"
            | "technical skill"
            | "keahlian"
            | "kemampuan"
            | "kompetensi"
            | "interests"
            | "interest"
            | "hobbies"
            | "minat"
            | "hobi"
    )
}

fn is_summary_header(h: &str) -> bool {
    matches!(
        h,
        "summary"
            | "professional summary"
            | "objective"
            | "career objective"
            | "ringkasan"
            | "profil singkat"
            | "profil"
    )
}

fn is_cert_header(h: &str) -> bool {
    matches!(
        h,
        "certifications"
            | "certification"
            | "licenses and certifications"
            | "licenses & certifications"
            | "sertifikasi"
            | "sertifikat"
            | "lisensi"
    )
}

fn is_language_header(h: &str) -> bool {
    h == "languages"
        || h == "language"
        || h.starts_with("bahasa")
}

// ── field extractors ─────────────────────────────────────────────────────────

/// Extract the first valid email address from text.
pub fn extract_email(text: &str) -> Option<String> {
    RE_EMAIL.find(text).map(|m| m.as_str().to_lowercase())
}

/// Extract the first plausible phone number from text.
///
/// We skip matches that are purely year-like (4 digits) and prefer longer matches.
pub fn extract_phone(text: &str) -> Option<String> {
    RE_PHONE
        .find_iter(text)
        .map(|m| m.as_str().trim().to_string())
        .find(|s| {
            // must have at least 7 digits
            let digit_count = s.chars().filter(|c| c.is_ascii_digit()).count();
            digit_count >= 7
        })
}

/// Guess the candidate's full name from the header block.
///
/// Heuristic: the first non-empty line that is not an email / URL / phone
/// and whose words are all Title-cased (or all-caps) is treated as the name.
fn extract_name(header: &str, email: &Option<String>) -> Option<String> {
    for line in header.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        // skip if it looks like contact info
        if RE_EMAIL.is_match(trimmed)
            || RE_URL.is_match(trimmed)
            || RE_PHONE.is_match(trimmed)
        {
            continue;
        }
        // skip the email address itself used as a line
        if let Some(em) = email
            && trimmed.to_lowercase().contains(em.as_str())
        {
            continue;
        }
        // skip obvious section headers
        if RE_SECTION.is_match(trimmed) {
            continue;
        }
        let words: Vec<&str> = trimmed.split_whitespace().collect();
        if words.is_empty() || words.len() > 8 {
            continue;
        }
        // All words start with uppercase (name heuristic)
        let looks_like_name = words.iter().all(|w| {
            let first = w.chars().next().unwrap_or('a');
            first.is_uppercase()
        });
        if looks_like_name {
            return Some(trimmed.to_string());
        }
    }
    None
}

/// Guess the location from the header block.
///
/// Looks for lines containing city-like tokens (comma-separated, known keywords).
fn extract_location(header: &str) -> Option<String> {
    let location_keywords = [
        "jakarta",
        "bandung",
        "surabaya",
        "medan",
        "yogyakarta",
        "bali",
        "indonesia",
        "singapore",
        "malaysia",
        "new york",
        "london",
        "berlin",
        "tokyo",
        "city",
        "province",
        "street",
        "jalan",
        "jl.",
        "kota",
        "kabupaten",
        "provinsi",
    ];
    for line in header.lines() {
        let lower = line.trim().to_lowercase();
        if lower.is_empty() {
            continue;
        }
        if location_keywords.iter().any(|kw| lower.contains(kw)) {
            return Some(line.trim().to_string());
        }
        // "City, Country" pattern
        if lower.contains(',') && lower.split(',').count() == 2 {
            let parts: Vec<&str> = lower.split(',').collect();
            if parts.iter().all(|p| {
                let w: Vec<&str> = p.split_whitespace().collect();
                (1..=4).contains(&w.len())
            }) {
                return Some(line.trim().to_string());
            }
        }
    }
    None
}

// ── section parsers ───────────────────────────────────────────────────────────

/// Parse a skills/certifications/languages section into a deduplicated list.
fn parse_list_items(body: &str) -> Vec<String> {
    let mut items = Vec::new();
    for line in body.lines() {
        let trimmed = line.trim().trim_start_matches('-').trim();
        if trimmed.is_empty() {
            continue;
        }
        // Lines with commas or slashes are often comma-separated skill lists.
        if trimmed.contains(',') {
            for part in trimmed.split(',') {
                let p = part.trim().to_string();
                if !p.is_empty() && !items.contains(&p) {
                    items.push(p);
                }
            }
        } else {
            let s = trimmed.to_string();
            if !items.contains(&s) {
                items.push(s);
            }
        }
    }
    items
}

/// Parse a work experience section into a list of `WorkEntry`.
///
/// Heuristic: each "block" is separated by a blank line or starts with a
/// known date/year pattern. Within a block the first line is the position
/// (or company – position), the second line a date range, and the rest
/// the description.
fn parse_work_experience(body: &str) -> Vec<WorkEntry> {
    let blocks = split_into_blocks(body);
    blocks
        .iter()
        .filter_map(|block| parse_work_block(block))
        .collect()
}

/// Parse one work-experience block.
fn parse_work_block(block: &str) -> Option<WorkEntry> {
    let lines: Vec<&str> = block
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    if lines.is_empty() {
        return None;
    }
    let mut entry = WorkEntry::default();

    // First line: "Position @ Company" or "Position | Company" or just "Position"
    let first = lines[0];
    if let Some(sep_pos) = first.find('@').or_else(|| first.find('|')) {
        entry.position = Some(first[..sep_pos].trim().to_string());
        entry.company = Some(first[sep_pos + 1..].trim().to_string());
    } else if first.contains(" - ") || first.contains(" – ") {
        // "Company - Position"
        let sep = if first.contains(" - ") {
            " - "
        } else {
            " – "
        };
        let mut parts = first.splitn(2, sep);
        entry.company = Some(parts.next().unwrap_or("").trim().to_string());
        entry.position = Some(parts.next().unwrap_or("").trim().to_string());
    } else {
        entry.position = Some(first.to_string());
    }

    // Look for year range in remaining lines
    let desc_lines: Vec<&str> = lines[1..].to_vec();
    let (start, end) = extract_date_range(&desc_lines.join(" "));
    entry.start = start;
    entry.end = end;

    // Description: lines that don't look purely like dates
    let desc: Vec<&str> = desc_lines
        .iter()
        .copied()
        .filter(|l| !RE_YEAR_RANGE.is_match(l) && !is_pure_date_line(l))
        .collect();
    if !desc.is_empty() {
        entry.description = Some(desc.join(" "));
    }

    Some(entry)
}

/// Parse an education section into a list of `EducationEntry`.
fn parse_education(body: &str) -> Vec<EducationEntry> {
    let blocks = split_into_blocks(body);
    blocks
        .iter()
        .filter_map(|block| parse_edu_block(block))
        .collect()
}

/// Parse one education block.
fn parse_edu_block(block: &str) -> Option<EducationEntry> {
    let lines: Vec<&str> = block
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    if lines.is_empty() {
        return None;
    }
    // Second line often: "Degree, Field"
    let (degree, field) = if lines.len() > 1 {
        split_degree_field(lines[1])
    } else {
        (None, None)
    };

    // Year range anywhere in the block
    let all = lines.join(" ");
    let (year_start, year_end) = extract_date_range(&all);

    Some(EducationEntry {
        institution: Some(lines[0].to_string()),
        degree,
        field,
        year_start,
        year_end,
    })
}

// ── helpers ───────────────────────────────────────────────────────────────────

/// Split a body of text into blank-line-delimited blocks.
fn split_into_blocks(body: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut current = String::new();
    for line in body.lines() {
        if line.trim().is_empty() {
            if !current.trim().is_empty() {
                blocks.push(current.trim().to_string());
                current.clear();
            }
        } else {
            current.push_str(line);
            current.push('\n');
        }
    }
    if !current.trim().is_empty() {
        blocks.push(current.trim().to_string());
    }
    blocks
}

/// Extract start / end from a string containing a year range or single year.
fn extract_date_range(text: &str) -> (Option<String>, Option<String>) {
    if let Some(cap) = RE_YEAR_RANGE.captures(text) {
        return (Some(cap[1].to_string()), Some(cap[2].to_string()));
    }
    if let Some(m) = RE_YEAR.find(text) {
        return (Some(m.as_str().to_string()), None);
    }
    (None, None)
}

/// Returns `true` if a line consists mostly of date / period information.
fn is_pure_date_line(line: &str) -> bool {
    let stripped = line.replace(|c: char| !c.is_alphanumeric(), " ");
    let words: Vec<&str> = stripped.split_whitespace().collect();
    if words.is_empty() {
        return true;
    }
    let digit_words = words
        .iter()
        .filter(|w| w.chars().all(|c| c.is_ascii_digit()))
        .count();
    digit_words as f32 / words.len() as f32 > 0.5
}

/// Split "Bachelor of Science in Computer Science" into (degree, field).
fn split_degree_field(s: &str) -> (Option<String>, Option<String>) {
    // Try splitting on " in " or " – " or ","
    for sep in &[" in ", " – ", " - ", ","] {
        if let Some(pos) = s.to_lowercase().find(sep) {
            let deg = s[..pos].trim().to_string();
            let field = s[pos + sep.len()..].trim().to_string();
            if !deg.is_empty() && !field.is_empty() {
                return (Some(deg), Some(field));
            }
        }
    }
    (Some(s.to_string()), None)
}

// ── tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    // ── email tests ──────────────────────────────────────────────────────────

    #[test]
    fn email_simple() {
        assert_eq!(
            extract_email("Contact: john.doe@example.com"),
            Some("john.doe@example.com".to_string())
        );
    }

    #[test]
    fn email_uppercase_lowercased() {
        assert_eq!(
            extract_email("Email: JOHN@EXAMPLE.ORG"),
            Some("john@example.org".to_string())
        );
    }

    #[test]
    fn email_none_when_absent() {
        assert_eq!(extract_email("No email here"), None);
    }

    // ── phone tests ──────────────────────────────────────────────────────────

    #[test]
    fn phone_indonesian_format() {
        let p = extract_phone("+62 812-3456-7890 | Bandung");
        assert!(p.is_some(), "expected a phone match");
        let p = p.unwrap();
        assert!(p.contains("62") || p.contains("812"), "got: {p}");
    }

    #[test]
    fn phone_local_format() {
        let p = extract_phone("Phone: 0812 3456 7890");
        assert!(p.is_some(), "expected a phone match");
    }

    #[test]
    fn phone_none_when_absent() {
        assert_eq!(extract_phone("No phone number here whatsoever."), None);
    }

    // ── section parsing tests ────────────────────────────────────────────────

    #[test]
    fn sections_detected_english() {
        let text = "John Doe\njohn@example.com\n\nEducation\nSome University\n\nSkills\nRust, Python";
        let sections = split_sections(text);
        let headers: Vec<&str> = sections.iter().map(|(h, _)| h.as_str()).collect();
        assert!(
            headers.contains(&"Education"),
            "expected Education header, got {headers:?}"
        );
        assert!(
            headers.contains(&"Skills"),
            "expected Skills header, got {headers:?}"
        );
    }

    #[test]
    fn sections_detected_indonesian() {
        let text = "Budi Santoso\nbudi@email.com\n\nPendidikan\nUniversitas Indonesia\n\nKeahlian\nJava, Python";
        let sections = split_sections(text);
        let headers: Vec<&str> = sections.iter().map(|(h, _)| h.as_str()).collect();
        assert!(
            headers.contains(&"Pendidikan"),
            "expected Pendidikan, got {headers:?}"
        );
        assert!(
            headers.contains(&"Keahlian"),
            "expected Keahlian, got {headers:?}"
        );
    }

    #[test]
    fn full_extraction_smoke() {
        let cv_text = r#"
Jane Smith
jane.smith@email.com
+1 555-123-4567
New York, USA

Summary
Experienced software engineer with 5 years in backend development.

Education
MIT
Bachelor of Science in Computer Science
2010 - 2014

Work Experience
Senior Engineer @ Acme Corp
2018 - Present
Led backend architecture redesign.

Skills
Rust, Python, Go, Docker

Languages
English, Spanish

Certifications
AWS Certified Solutions Architect
"#;
        let cv = extract(cv_text);
        assert_eq!(cv.email.as_deref(), Some("jane.smith@email.com"));
        assert!(!cv.skills.is_empty(), "skills should not be empty");
        assert!(!cv.education.is_empty(), "education should not be empty");
        assert!(!cv.work_experience.is_empty(), "work exp should not be empty");
        assert!(!cv.certifications.is_empty(), "certs should not be empty");
        assert!(!cv.languages.is_empty(), "languages should not be empty");
    }
}
