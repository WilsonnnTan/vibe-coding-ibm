/// CV Information Extractor – CLI entry point.
///
/// Usage:
///   cargo run
///
/// The program prompts the user to enter a CV file path (PDF / DOCX / TXT),
/// extracts structured information, prints a summary, and saves JSON output
/// under `output/<filename>.json`.  Type `exit` to quit.
use std::{
    fs,
    io::{self, BufRead, Write},
    path::{Path, PathBuf},
};

use cv_extractor::{error::CvError, extractor, models, reader};

fn main() {
    println!("╔══════════════════════════════════════╗");
    println!("║      CV Information Extractor        ║");
    println!("╚══════════════════════════════════════╝");
    println!("Ketik path file CV lalu tekan Enter.");
    println!("Ketik 'exit' untuk keluar.\n");

    let stdin = io::stdin();
    let stdout = io::stdout();

    loop {
        // Print prompt without newline and flush immediately.
        {
            let mut out = stdout.lock();
            out.write_all(b"Masukkan path file CV: ").expect("stdout write");
            out.flush().expect("stdout flush");
        }

        let mut raw = String::new();
        match stdin.lock().read_line(&mut raw) {
            Ok(0) => {
                // EOF (e.g. piped input ended)
                println!("\nEnd of input. Exiting.");
                break;
            }
            Err(e) => {
                eprintln!("Error reading input: {e}");
                break;
            }
            Ok(_) => {}
        }

        // Trim whitespace and surrounding quotes (single or double).
        let input = raw
            .trim()
            .trim_matches('"')
            .trim_matches('\'');

        if input.eq_ignore_ascii_case("exit") {
            println!("Keluar. Sampai jumpa!");
            break;
        }

        if input.is_empty() {
            continue;
        }

        match process_cv(input) {
            Ok(()) => {}
            Err(e) => eprintln!("\n[ERROR] {e}\n"),
        }
    }
}

/// Process a single CV file: extract text → parse → print → save JSON.
fn process_cv(raw_path: &str) -> Result<(), CvError> {
    let path = PathBuf::from(raw_path);

    // 1. Validate existence
    if !path.exists() {
        return Err(CvError::FileNotFound {
            path: raw_path.to_string(),
        });
    }

    // 2. Validate extension
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    if !matches!(ext.as_str(), "pdf" | "docx" | "txt") {
        return Err(CvError::UnsupportedExtension { ext });
    }

    // 3. Extract text
    println!("\nMembaca file: {}", path.display());
    let text = reader::extract_text(&path)?;

    // 4. Extract information
    let cv = extractor::extract(&text);

    // 5. Print summary
    println!("{}", cv.to_summary());

    // 6. Save JSON
    save_json(&path, &cv)?;

    Ok(())
}

/// Serialise `cv` to `output/<stem>.json`, creating the directory if needed.
fn save_json(source_path: &Path, cv: &models::CvData) -> Result<(), CvError> {
    let stem = source_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("cv");

    let out_dir = Path::new("output");
    fs::create_dir_all(out_dir).map_err(|e| CvError::Io {
        path: "output/".to_string(),
        source: e,
    })?;

    let json_path = out_dir.join(format!("{stem}.json"));

    let json = serde_json::to_string_pretty(cv)
        .map_err(|e| CvError::Extraction(e.to_string()))?;

    fs::write(&json_path, json).map_err(|e| CvError::Io {
        path: json_path.display().to_string(),
        source: e,
    })?;

    println!("\nHasil disimpan: {}", json_path.display());
    Ok(())
}
