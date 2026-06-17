use std::fs;
use std::path::Path;

fn main() {
    // Verify that every struct/enum with #[derive(Serialize, Deserialize)]
    // in the protocol module has a #[serde(rename_all = "...")] attribute.
    let protocol_dir = Path::new("src/protocol");
    if !protocol_dir.exists() {
        panic!("Protocol directory not found: {:?}", protocol_dir);
    }

    let mut violations = Vec::new();

    for entry in fs::read_dir(protocol_dir).expect("Failed to read protocol directory") {
        let entry = entry.expect("Failed to read directory entry");
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }

        let content = fs::read_to_string(&path).expect("Failed to read file");
        let file_name = path.file_name().unwrap().to_string_lossy();

        let lines: Vec<&str> = content.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("#[derive(")
                && trimmed.contains("Serialize")
                && trimmed.contains("Deserialize")
                && !trimmed.contains("rename_all")
            {
                // Check if a preceding line OR the immediately following line
                // has #[serde(rename_all = "...")]
                let mut found = false;

                // Check preceding line
                for j in (0..i).rev() {
                    let prev = lines[j].trim();
                    if prev.is_empty() || prev.starts_with("//") {
                        continue;
                    }
                    if prev.contains("#[serde(rename_all") {
                        found = true;
                    }
                    break;
                }

                // Check following line (derive helper attribute after derive)
                if !found && i + 1 < lines.len() {
                    let next = lines[i + 1].trim();
                    if next.contains("#[serde(rename_all") {
                        found = true;
                    }
                }

                if !found {
                    violations.push(format!(
                        "{}:{} — missing #[serde(rename_all)] near `{}`",
                        file_name,
                        i + 1,
                        trimmed
                    ));
                }
            }
        }
    }

    if !violations.is_empty() {
        eprintln!("\n=== SERDE RENAME_ALL VIOLATIONS ===");
        for v in &violations {
            eprintln!("  {}", v);
        }
        eprintln!("====================================\n");
        panic!(
            "build.rs: {} protocol type(s) missing #[serde(rename_all)] attribute",
            violations.len()
        );
    }

    println!("cargo:warning=build.rs: All protocol types have serde rename_all attribute ✓");
}
