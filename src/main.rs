// Top level entrypoint - will parse clap args and dispatch
use clap::Parser;
use sdd_coverage::cli::{run_scan_command, Cli, Commands};
use std::process::exit;

#[tokio::main]
async fn main() {
    let args = Cli::parse();

    match args.command {
        // @req FR-CLI-001
        Commands::Scan {
            requirements,
            tasks,
            source,
            tests,
            strict,
        } => {
            if let Err(code) = run_scan_command(requirements, tasks, source, tests, strict) {
                exit(code);
            }
        }
        // @req FR-API-005
        Commands::Server { port } => {
            let req_path = std::path::PathBuf::from("requirements.yaml");
            let tasks_path = std::path::PathBuf::from("tasks.yaml");
            let roots = vec![std::path::PathBuf::from(".")];

            if let Err(e) =
                sdd_coverage::server::start_server(port, req_path, tasks_path, roots).await
            {
                eprintln!("Failed to start server: {}", e);
                exit(1);
            }
        }
    }
}
