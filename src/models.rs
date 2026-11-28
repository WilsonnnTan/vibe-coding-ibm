/// Data models for extracted CV information.
///
/// Every field is wrapped in `Option` or uses an empty `Vec` so that
/// missing information never causes a crash.
use serde::{Deserialize, Serialize};

/// One entry in the Education section.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct EducationEntry {
    /// Name of the institution (university, school, etc.)
    pub institution: Option<String>,
    /// Degree type (e.g. "Bachelor of Science", "S1")
    pub degree: Option<String>,
    /// Field of study / major
    pub field: Option<String>,
    /// Year the programme started
    pub year_start: Option<String>,
    /// Year the programme ended (or "Present")
    pub year_end: Option<String>,
}

/// One entry in the Work Experience section.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct WorkEntry {
    /// Company / organisation name
    pub company: Option<String>,
    /// Job title / position
    pub position: Option<String>,
    /// Start date (month-year or year)
    pub start: Option<String>,
    /// End date (month-year, year, or "Present")
    pub end: Option<String>,
    /// Free-text description of responsibilities / achievements
    pub description: Option<String>,
}

/// The complete structured output for one CV.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct CvData {
    /// Candidate's full name
    pub full_name: Option<String>,
    /// Primary email address
    pub email: Option<String>,
    /// Primary phone number
    pub phone: Option<String>,
    /// Location or address
    pub location: Option<String>,
    /// LinkedIn profile URL
    pub linkedin: Option<String>,
    /// GitHub profile URL
    pub github: Option<String>,
    /// Portfolio or personal website URL
    pub portfolio: Option<String>,
    /// Professional summary or objective statement
    pub summary: Option<String>,
    /// Education history
    pub education: Vec<EducationEntry>,
    /// Work experience history
    pub work_experience: Vec<WorkEntry>,
    /// Technical and soft skills
    pub skills: Vec<String>,
    /// Certifications and licenses
    pub certifications: Vec<String>,
    /// Spoken / written languages
    pub languages: Vec<String>,
}

impl CvData {
    /// Returns a human-readable multi-line summary suitable for terminal output.
    pub fn to_summary(&self) -> String {
        let mut lines = Vec::new();

        lines.push("═══════════════════════════════════════════".to_string());
        lines.push(" CV EXTRACTION RESULT".to_string());
        lines.push("═══════════════════════════════════════════".to_string());

        push_opt(&mut lines, "Name        ", &self.full_name);
        push_opt(&mut lines, "Email       ", &self.email);
        push_opt(&mut lines, "Phone       ", &self.phone);
        push_opt(&mut lines, "Location    ", &self.location);
        push_opt(&mut lines, "LinkedIn    ", &self.linkedin);
        push_opt(&mut lines, "GitHub      ", &self.github);
        push_opt(&mut lines, "Portfolio   ", &self.portfolio);

        if let Some(ref s) = self.summary {
            lines.push(format!("Summary     : {}", truncate(s, 160)));
        }

        if !self.skills.is_empty() {
            lines.push(format!("Skills      : {}", self.skills.join(", ")));
        }

        if !self.languages.is_empty() {
            lines.push(format!("Languages   : {}", self.languages.join(", ")));
        }

        if !self.certifications.is_empty() {
            lines.push(format!(
                "Certs       : {}",
                self.certifications.join(" | ")
            ));
        }

        if !self.education.is_empty() {
            lines.push("\nEDUCATION".to_string());
            for e in &self.education {
                let inst = e.institution.as_deref().unwrap_or("?");
                let deg = e.degree.as_deref().unwrap_or("");
                let field = e.field.as_deref().unwrap_or("");
                let yrs = match (&e.year_start, &e.year_end) {
                    (Some(s), Some(e)) => format!("{s}–{e}"),
                    (Some(s), None) => s.clone(),
                    _ => String::new(),
                };
                lines.push(format!("  • {inst}  {deg} {field}  {yrs}"));
            }
        }

        if !self.work_experience.is_empty() {
            lines.push("\nWORK EXPERIENCE".to_string());
            for w in &self.work_experience {
                let pos = w.position.as_deref().unwrap_or("?");
                let co = w.company.as_deref().unwrap_or("?");
                let period = match (&w.start, &w.end) {
                    (Some(s), Some(e)) => format!("{s}–{e}"),
                    (Some(s), None) => s.clone(),
                    _ => String::new(),
                };
                lines.push(format!("  • {pos} @ {co}  {period}"));
                if let Some(ref d) = w.description {
                    lines.push(format!("    {}", truncate(d, 120)));
                }
            }
        }

        lines.push("═══════════════════════════════════════════".to_string());
        lines.join("\n")
    }
}

// ── helpers ──────────────────────────────────────────────────────────────────

fn push_opt(out: &mut Vec<String>, label: &str, val: &Option<String>) {
    if let Some(v) = val {
        out.push(format!("{label}: {v}"));
    }
}

fn truncate(s: &str, max: usize) -> &str {
    if s.len() <= max {
        s
    } else {
        // safe: trim at char boundary
        let mut idx = max;
        while !s.is_char_boundary(idx) {
            idx -= 1;
        }
        &s[..idx]
    }
}
