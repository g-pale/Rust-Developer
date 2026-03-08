use clap::{Parser, Subcommand};
use std::path::PathBuf;

use crate::domain::engine::execute_scan_pass;

#[derive(Parser)]
#[command(
    name = "sdd-coverage",
    version = "0.1.0",
    about = "SDD Requirements coverage scanner"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Run a scan of the codebase against requirements
    Scan {
        /// Path to requirements.yaml
        #[arg(long, default_value = "requirements.yaml")]
        requirements: PathBuf,

        /// Path to tasks.yaml
        #[arg(long, default_value = "tasks.yaml")]
        tasks: PathBuf,

        /// Path to source code directory
        #[arg(long, default_value = ".")]
        source: PathBuf,

        /// Additional optional path to test directory. Both source and tests will be scanned together.
        #[arg(long)]
        tests: Option<PathBuf>,

        /// Strict mode fails (exit code 1) if any requirements are missing coverage or there are orphans
        #[arg(long)]
        strict: bool,
    },

    /// Run the HTTP server
    Server {
        #[arg(long, default_value = "8080")]
        port: u16,
    },
}

// @req FR-CLI-001
pub fn run_scan_command(
    requirements: PathBuf,
    tasks: PathBuf,
    source: PathBuf,
    tests: Option<PathBuf>,
    strict: bool,
) -> Result<(), i32> {
    let mut scan_roots = vec![source.clone()];
    if let Some(t) = tests.clone() {
        scan_roots.push(t);
    }

    println!("Running SDD coverage scan...");
    println!("Requirements: {}", requirements.display());
    println!("Tasks: {}", tasks.display());
    println!("Source Roots: {:?}", scan_roots);

    match execute_scan_pass(&requirements, &tasks, &scan_roots) {
        Ok(snapshot) => {
            println!("\n--- SCAN COMPLETE ---");
            println!("Duration: {}ms", snapshot.duration_ms);
            println!("Requirements Total: {}", snapshot.stats.req_total);
            println!("Coverage: {:.2}%", snapshot.stats.coverage_percent);
            println!(
                "Annotations: {} (Impl: {}, Test: {})",
                snapshot.stats.ann_total, snapshot.stats.ann_impl, snapshot.stats.ann_test
            );

            if snapshot.stats.ann_orphans > 0 {
                println!(
                    "WARNING: {} orphan annotations found.",
                    snapshot.stats.ann_orphans
                );
            }
            if snapshot.stats.task_orphans > 0 {
                println!(
                    "WARNING: {} orphan tasks found.",
                    snapshot.stats.task_orphans
                );
            }

            if strict {
                let is_perfect = snapshot.stats.coverage_percent == 100.0
                    && snapshot.stats.ann_orphans == 0
                    && snapshot.stats.task_orphans == 0;

                if !is_perfect {
                    eprintln!("\n[STRICT MODE] Failure: Traceability is incomplete.");
                    return Err(1);
                } else {
                    println!("\n[STRICT MODE] Success: 100% Traceability and no orphans.");
                }
            }
            Ok(())
        }
        // @req AR-SAFE-001
        Err(e) => {
            eprintln!("Scan failed: {}", e);
            Err(1)
        }
    }
}
