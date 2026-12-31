use crate::*;

pub(crate) async fn run(memory_cmd: MemoryCommand, args: Args) {
    // Handle /memory command
    let project = match args.project {
        Some(p) => {
            if p.is_empty() {
                eprintln!("Error: --project must not be empty");
                std::process::exit(2);
            }
            // FR-211-01 / FR-211-04: encode the slug and sanitize against path
            // traversal before using it as a memory directory name.
            oh_my_moda_cli::memory::project_slug(&p)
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
            // REQ-008 / FR-008-09: print the CC-format MEMORY.md index
            // verbatim when present; otherwise CC-format lines derived
            // from the memory directory scan. Empty output when empty.
            match oh_my_moda_cli::memory::list_output(&project) {
                Ok(out) => print!("{}", out),
                Err(e) => fail(e),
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
