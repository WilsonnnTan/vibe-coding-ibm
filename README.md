# CV Information Extractor

A backend-only Rust CLI tool that reads a CV/résumé file (PDF, DOCX, or TXT),
extracts structured candidate information using regex and section-header
heuristics, prints a human-readable summary in the terminal, and saves the
result as JSON.

No web server, no GUI, no external API calls — pure Rust, runs in any terminal.

---

## Features

| Field | Extracted |
|---|---|
| Full name | ✓ (heuristic from header block) |
| Email | ✓ (regex) |
| Phone | ✓ (regex, int'l + local) |
| Location | ✓ (keyword heuristic) |
| LinkedIn / GitHub / Portfolio | ✓ (regex) |
| Summary / Objective | ✓ (section header) |
| Education | ✓ (institution, degree, field, years) |
| Work Experience | ✓ (company, position, dates, description) |
| Skills | ✓ (comma-separated or one-per-line) |
| Certifications | ✓ |
| Languages | ✓ |

Supports **English** and **Indonesian** section headers
(`Education` / `Pendidikan`, `Skills` / `Keahlian`, etc.).

---

## Requirements

- **Rust 1.85+** (edition 2024)
- Cargo (comes with Rust — install from <https://rustup.rs>)

---

## Install / Build

```bash
# Clone or enter the project directory
cd cv-extractor

# Build in release mode
cargo build --release
```

The binary will be at `target/release/cv-extractor`
(or `target\release\cv-extractor.exe` on Windows).

---

## How to Run

```bash
# Debug build (faster compile)
cargo run

# Release build (faster runtime)
cargo run --release
```

The program will prompt you:

```
╔══════════════════════════════════════╗
║      CV Information Extractor        ║
╚══════════════════════════════════════╝
Ketik path file CV lalu tekan Enter.
Ketik 'exit' untuk keluar.

Masukkan path file CV:
```

Type the path to a CV file and press Enter.  Type `exit` to quit.

---

## Example Terminal Session

```
Masukkan path file CV: samples/cv_english.txt

Membaca file: samples/cv_english.txt
═══════════════════════════════════════════
 CV EXTRACTION RESULT
═══════════════════════════════════════════
Name        : Jane Smith
Email       : jane.smith@email.com
Phone       : +1 (555) 123-4567
Location    : San Francisco, CA, USA
LinkedIn    : https://linkedin.com/in/janesmith
GitHub      : https://github.com/janesmith
Skills      : Rust, Python, Java, Go, Docker, Kubernetes, PostgreSQL, Redis, ...
Languages   : English (Native), Spanish (Intermediate), Mandarin (Basic)
Certs       : AWS Certified Solutions Architect – Associate | ...

EDUCATION
  • Massachusetts Institute of Technology (MIT)  Bachelor of Science Computer Science  2010–2014
  • Stanford University  Master of Science Software Engineering  2014–2016

WORK EXPERIENCE
  • Senior Software Engineer @ Acme Corporation  2019–Present
    Led migration of monolithic Java service to microservices (Rust + gRPC). ...
  • Software Engineer @ DataFlow Inc  2016–2019
    Built real-time data pipeline processing 1M events/day (Kafka + Spark). ...
═══════════════════════════════════════════

Hasil disimpan: output/cv_english.json

Masukkan path file CV: exit
Keluar. Sampai jumpa!
```

---

## Example JSON Output

`output/cv_english.json`:

```json
{
  "full_name": "Jane Smith",
  "email": "jane.smith@email.com",
  "phone": "+1 (555) 123-4567",
  "location": "San Francisco, CA, USA",
  "linkedin": "https://linkedin.com/in/janesmith",
  "github": "https://github.com/janesmith",
  "portfolio": null,
  "summary": "Results-driven software engineer with 6 years of experience...",
  "education": [
    {
      "institution": "Massachusetts Institute of Technology (MIT)",
      "degree": "Bachelor of Science",
      "field": "Computer Science",
      "year_start": "2010",
      "year_end": "2014"
    }
  ],
  "work_experience": [
    {
      "company": "Acme Corporation",
      "position": "Senior Software Engineer",
      "start": "2019",
      "end": "Present",
      "description": "Led migration of monolithic Java service..."
    }
  ],
  "skills": ["Rust", "Python", "Java", "Go", "Docker"],
  "certifications": ["AWS Certified Solutions Architect – Associate"],
  "languages": ["English (Native)", "Spanish (Intermediate)"]
}
```

---

## Project Structure

```
cv-extractor/
├── Cargo.toml
├── README.md
├── samples/
│   ├── cv_english.txt       # Sample English CV (plain text)
│   └── cv_indonesia.txt     # Sample Indonesian CV (plain text)
├── src/
│   ├── main.rs              # CLI loop, module declarations
│   ├── error.rs             # CvError enum (thiserror)
│   ├── models.rs            # CvData, EducationEntry, WorkEntry (serde)
│   ├── reader.rs            # Text extraction: PDF / DOCX / TXT
│   └── extractor.rs         # Regex + section-header information extraction
└── output/                  # Created at runtime; JSON results go here
```

---

## Running Tests

```bash
cargo test
```

Unit tests cover:

- Email regex (simple, uppercase input, absent)
- Phone regex (Indonesian international, local, absent)
- Section-header detection (English + Indonesian)
- Full extraction smoke test
- DOCX XML parser
- Text normalization (bullets, blank-line collapsing)

---

## Limitations

| Limitation | Detail |
|---|---|
| Scanned / image PDFs | No OCR — the tool prints a clear error message |
| PDF extraction quality | Depends on `pdf-extract`; complex layouts may lose some text |
| Name detection | Heuristic (first Title-Cased line); may fail on all-caps names |
| Date parsing | Year-only or year-range; month-level dates are not structured |
| Multi-column layouts | Columns may be merged into a single stream, confusing parsing |
| File size | Capped at 50 MB to prevent memory issues |
| Non-UTF-8 text | TXT files are read with lossy UTF-8 conversion; PDFs/DOCX must be text-based |
