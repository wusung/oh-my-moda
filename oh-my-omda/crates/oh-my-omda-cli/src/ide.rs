use std::process::Command;
use std::time::Instant;

/// Supported IDE types
#[derive(Debug, PartialEq)]
pub enum IdeType {
    VSCode,
    JetBrains,
    Unknown,
}

/// Detect installed IDEs
pub fn detect_ide() -> IdeType {
    let start = Instant::now();

    // Check VS Code
    if Command::new("which")
        .arg("code")
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
    {
        println!("Detected VS Code");
        return IdeType::VSCode;
    }

    // Check JetBrains (generic)
    if Command::new("which")
        .arg("jetbrains")
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
    {
        println!("Detected JetBrains IDE");
        return IdeType::JetBrains;
    }

    // Check common JetBrains IDEs
    let jetbrains_ides = ["idea", "pycharm", "webstorm", "goland", "clion", "rider"];
    for ide in jetbrains_ides.iter() {
        if Command::new("which")
            .arg(ide)
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
        {
            println!("Detected JetBrains IDE: {}", ide);
            return IdeType::JetBrains;
        }
    }

    // Timeout check (NFR-041-01: ≤ 2 seconds)
    if start.elapsed().as_secs() >= 2 {
        eprintln!("Warning: IDE detection timed out");
    }

    IdeType::Unknown
}

/// Handle --ide mode
pub async fn handle_ide_mode(print_text: String) {
    match detect_ide() {
        IdeType::VSCode => {
            println!("Connecting to VS Code...");
            // Simulate connection (actual VS Code extension integration would go here)
            println!("Print output in VS Code: {}", print_text);
        }
        IdeType::JetBrains => {
            println!("Connecting to JetBrains IDE...");
            // Simulate connection
            println!("Print output in JetBrains: {}", print_text);
        }
        IdeType::Unknown => {
            eprintln!("Warning: No supported IDE detected. Falling back to terminal mode.");
            println!("{}", print_text);
        }
    }
}