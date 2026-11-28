=== LAYER 1: ROLE & CONTEXT ===

Act as a senior Rust backend engineer. You are building "CV Information
Extractor", a backend-only Rust application. There is NO frontend, NO web
server, and NO GUI. The user runs the program in a terminal and types the
file path of a CV manually through the CLI.

Project status: The Cargo project has ALREADY been initialized in the
current workspace (Cargo.toml and src/main.rs exist). Do NOT run
`cargo init` or `cargo new`, and do NOT create a new project folder.
Work inside the existing project: edit the existing src/main.rs, add new
modules under src/, and update the existing Cargo.toml (dependencies and
edition) instead of recreating it.

Problem context: HR staff and recruiters spend hours manually reading CVs
in inconsistent formats (PDF, DOCX, TXT) to copy candidate data into
spreadsheets. This is slow, error-prone, and does not scale. The tool must
automatically extract structured information from a CV file.

Target users: recruiters, HR staff, and hiring managers who need fast,
consistent candidate data from unstructured CVs.

Tech constraints: Rust stable (1.85 or newer), edition 2024, Cargo
project, CLI only. Make sure `edition = "2024"` is set in the existing
Cargo.toml and that all code and dependencies are compatible with it. Use
well-known crates only (e.g. clap or std::io for input, serde +
serde_json for output, regex for pattern matching, pdf-extract or lopdf
for PDF text, zip + quick-xml for DOCX, anyhow/thiserror for errors). No
external API calls, no network requirement for core extraction.

=== LAYER 2: TASK & REQUIREMENTS ===

Build a CLI program with this behavior:

1. INPUT FLOW
   - On start, print a prompt: "Masukkan path file CV: "
   - Read the file path from stdin (manual input), trim whitespace and
     surrounding quotes.
   - Validate: file exists, is readable, extension is .pdf, .docx, or .txt.
   - Loop so the user can process another CV or type "exit" to quit.

2. TEXT EXTRACTION
   - Module `reader`: convert PDF / DOCX / TXT into clean plain text.
   - Normalize whitespace, line breaks, and bullet characters.

3. INFORMATION EXTRACTION (module `extractor`)
   Extract these fields from the text:
   - full_name
   - email
   - phone
   - location / address
   - linkedin / github / portfolio URLs
   - summary / objective
   - education: list of {institution, degree, field, year_start, year_end}
   - work_experience: list of {company, position, start, end, description}
   - skills: list of strings (technical and soft skills)
   - certifications: list of strings
   - languages: list of strings
   Use section-header detection (e.g. "Education", "Pendidikan",
   "Experience", "Pengalaman Kerja", "Skills", "Keahlian") in both
   English and Indonesian, plus regex for email/phone/URL.
   Missing fields must be null or an empty list, never a crash.

4. OUTPUT
   - Print a readable summary in the terminal.
   - Also save result as JSON to `output/<cv_filename>.json`
     (create the output/ folder at runtime if it does not exist).

5. ARCHITECTURE
   - Modules: main.rs (CLI loop, edit the existing file), reader.rs,
     extractor.rs, models.rs (serde structs), error.rs. Declare them
     with `mod` in main.rs.
   - Include unit tests for the email, phone, and section-parsing logic.
   - Include sample CVs in `samples/` (one English, one Indonesian) for
     testing.

=== LAYER 3: CONSTRAINTS & OUTPUT ===

Code quality:
- `cargo build` and `cargo test` must pass with zero errors and zero
  warnings; run `cargo clippy` clean.
- Idiomatic Rust: Result-based error handling, no unwrap() in
  production paths, clear comments on every public function.
- Handle edge cases: empty file, scanned/image-only PDF (show a clear
  message), unsupported extension, non-UTF8 text, very large files.
- Use Rust 2024 edition idioms; the project must build on Rust 1.85+.

Deliverables (inside the existing project):
- Updated Cargo.toml (dependencies added, edition = "2024"), src/
  modules, samples/, and tests.
- README.md with: project description, install steps, how to run, example
  terminal session, example JSON output, and limitations.

Work step by step: first inspect the existing project structure (list
Cargo.toml and src/), then add dependencies to the existing Cargo.toml,
implement each module in src/, and run the tests.
Do not create any files unrelated to the CV extractor itself.