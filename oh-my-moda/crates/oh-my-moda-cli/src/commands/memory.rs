use crate::*;
use oh_my_moda_config::auto_memory;
use std::path::PathBuf;

pub(crate) async fn run(memory_cmd: MemoryCommand, args: Args) {
    // Handle /memory command
    let project = match &args.project {
        Some(p) => {
            if p.is_empty() {
                eprintln!("Error: --project must not be empty");
                std::process::exit(2);
            }
            // FR-211-01 / FR-211-04: encode the slug and sanitize against path
            // traversal before using it as a memory directory name.
            oh_my_moda_cli::memory::project_slug(p)
        }
        None => match std::env::current_dir() {
            Ok(cwd) => oh_my_moda_agent::tool::memory::default_project_key(&cwd),
            Err(e) => {
                eprintln!("Error: failed to determine current directory: {}", e);
                std::process::exit(2);
            }
        },
    };
    match memory_cmd {
        MemoryCommand::List => {
            // FR-178-10: stderr 註記 (auto memory: on|off)，不污染 stdout 的索引內容。
            let enabled = auto_memory::enabled();
            eprintln!("(auto memory: {})", if enabled { "on" } else { "off" });
            // REQ-008 / FR-008-09: print the CC-format MEMORY.md index
            // verbatim when present; otherwise CC-format lines derived
            // from the memory directory scan. Empty output when empty.
            match oh_my_moda_cli::memory::list_output(&project) {
                Ok(out) => print!("{}", out),
                Err(e) => fail(e),
            }
            return;
        }
        MemoryCommand::Path => {
            // FR-178-10: 印一行絕對路徑，不建目錄。
            let home = dirs::home_dir().expect("Failed to get home directory");
            let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
            let dir = match args.project.as_ref() {
                Some(_) => Some(oh_my_moda_cli::memory::get_memory_dir(&project)),
                None => oh_my_moda_agent::tool::memory_dir::resolve_memory_dir(&cwd, &home, None),
            };
            match dir {
                Some(d) => println!("{}", d.display()),
                None => {
                    eprintln!("Error: cannot determine memory directory");
                    std::process::exit(2);
                }
            }
            return;
        }
        MemoryCommand::Read(args) => {
            match oh_my_moda_cli::memory::read_memory(&project, &args.name) {
                Ok(content) => println!("{}", content),
                Err(e) => fail(e),
            }
            return;
        }
        MemoryCommand::Write(args) => {
            match oh_my_moda_cli::memory::write_memory(&project, &args.name, &args.content) {
                Ok(()) => println!("Memory file updated: {}", args.name),
                Err(e) => fail(e),
            }
            return;
        }
        MemoryCommand::Delete(args) => {
            match oh_my_moda_cli::memory::delete_memory(&project, &args.name) {
                Ok(()) => println!("Memory file deleted: {}", args.name),
                Err(e) => fail(e),
            }
            return;
        }
    }
}

/// D-055: memory subcommand errors go to stderr and exit non-zero.
fn fail(e: anyhow::Error) -> ! {
    eprintln!("Error: {:#}", e);
    std::process::exit(1);
}
