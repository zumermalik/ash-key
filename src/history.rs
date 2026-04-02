use dirs::home_dir;
use std::fs;
use std::io::{BufRead, BufReader, Write};

pub fn scrub_shell_history() {
    if let Some(mut home) = home_dir() {
        home.push(".bash_history");
        
        if home.exists() {
            clean_history_file(&home);
        } else {
            println!("ℹ️  No .bash_history found.");
        }
        
        // You can duplicate the block above for .zsh_history if needed
    }
}

fn clean_history_file(file_path: &std::path::PathBuf) {
    let file = fs::File::open(file_path).expect("Unable to open history file");
    let reader = BufReader::new(file);
    let mut safe_lines = Vec::new();
    let mut scrubbed_count = 0;

    let suspicious_keywords = ["export AWS", "export STARK", "export API_KEY", "export SECRET", "ghp_"];

    for line in reader.lines().filter_map(|l| l.ok()) {
        let is_sensitive = suspicious_keywords.iter().any(|&keyword| line.contains(keyword));
        
        if is_sensitive {
            scrubbed_count += 1;
        } else {
            safe_lines.push(line);
        }
    }

    if scrubbed_count > 0 {
        let mut file = fs::File::create(file_path).expect("Unable to write history file");
        for line in safe_lines {
            writeln!(file, "{}", line).unwrap();
        }
        println!("🔒 Scrubbed {} sensitive lines from {:?}", scrubbed_count, file_path);
    } else {
        println!("✅ No sensitive exports found in {:?}", file_path);
    }
}