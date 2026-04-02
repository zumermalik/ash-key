use crate::patterns::SENSITIVE_PATTERNS;
use std::fs;
use std::path::Path;
use walkdir::WalkDir;

const REDACTION_STRING: &str = "[REDACTED_BY_ASH_KEY]";

pub fn scrub_directory(target_path: &Path) {
    for entry in WalkDir::new(target_path)
        .into_iter()
        .filter_entry(|e| !is_hidden_or_git(e))
        .filter_map(|e| e.ok())
    {
        if entry.path().is_file() {
            process_file(entry.path());
        }
    }
}

fn is_hidden_or_git(entry: &walkdir::DirEntry) -> bool {
    entry
        .file_name()
        .to_str()
        .map(|s| s.starts_with(".git") || s.starts_with("target"))
        .unwrap_or(false)
}

fn process_file(file_path: &Path) {
    // Attempt to read the file as UTF-8. Skip binary files.
    if let Ok(contents) = fs::read_to_string(file_path) {
        let mut modified_contents = contents.clone();
        let mut modified = false;

        for (name, regex) in SENSITIVE_PATTERNS.iter() {
            if regex.is_match(&modified_contents) {
                println!("⚠️  Found {} in {:?}", name, file_path);
                modified_contents = regex.replace_all(&modified_contents, REDACTION_STRING).to_string();
                modified = true;
            }
        }

        if modified {
            if let Err(e) = fs::write(file_path, modified_contents) {
                eprintln!("❌ Failed to write redacted file {:?}: {}", file_path, e);
            } else {
                println!("🔒 Successfully redacted {:?}", file_path);
            }
        }
    }
}