# Process and Tooling History

## Tools Used
- Cargo & Rust toolchain (Rust 1.x)
- Axum (HTTP Web framework)
- Tokio (Async runtime)
- Serde & Serde YAML (Config serialization)
- Walkdir (recursive source discovery)
- Lightweight text parsing for `@req` extraction
- Clap (CLI parsing)

## Conversation Log
The development occurred across 10 sequential phases:
1. **Spec First**: Baseline `requirements.yaml` and `tasks.yaml` defined.
2. **Project Skeleton**: Initialized repository and Cargo structure.
3. **Core Domain + Parsing**: Created domain models, error handling, and YAML config logic.
4. **Scanner**: Built file walker, extension filtering, and lightweight text parsing for `@req` tags.
5. **Application Service**: Designed `execute_scan_pass` pure orchestration and state snapshotting.
6. **CLI**: Created CLI surface with `scan` subcommand and strict mode exit code logic.
7. **HTTP API**: Built async API endpoints over the orchestration engine.
8. **Tests**: Implemented unit and integration tests covering the core parsing, scanning, CLI, and HTTP API flows.
9. **Self-Hosting**: Annotated the tool's source code and tests to self-trace against `requirements.yaml`.
10. **Polish**: Ran cargo tests, build validations, and finalized documentation.

## Timeline
Start to finish execution over sequential steps following the agreed Spec-First approach. Reiterations (e.g., Phase 6.1, 7.2, 8.2) ensured robust error boundaries and precise JSON outputs.

## Key Decisions
- Separated domain pure-functions (`calculate_coverage`) from side-effect wrappers (`execute_scan_pass`).
- Isolated API DTOs from internal state enums (`InternalScanState` vs `ScanStateResponse`).
- Used lightweight text parsing over AST parsing to support multiple languages with minimal complexity.
- Enforced deterministic ordering (alphabetical file, chronological line) across the whole engine and API endpoints.

## What the Developer Controlled
- Final codebase structure.
- API REST definitions and constraints.
- State mutation and concurrency behavior.
- Traceability mappings for the repository.

## Course Corrections
- Iterated the CLI to ensure `--tests` roots were actually parsed and combined properly.
- Re-architected `GET /scan` and `GET /stats` to persist `last_scan_at` instead of discarding it when a new scan triggers.
- Fixed an incorrect assertion during Phase 10 verification that broke the `test_coverage_and_orphans` test.

## Self Assessment

### Traceability
**Success.** The codebase is self-traceable: source files and tests are annotated with `@req` references to the repository’s own requirements.

### DRY (Don't Repeat Yourself)
**Success.** Shared orchestrator (`execute_scan_pass`) and snapshot state (`AppState`) power both the HTTP API and the CLI interface without business-logic duplication.

### Deterministic Enforcement
**Success.** Scanners sort all files alphabetically and by line number natively. APIs return pre-sorted lists. Tests enforce exact order.

### Parsimony
**Success.** Used lightweight dependencies, naive text parsing instead of complete AST parsing, zero redundant state caches, and thin API wrappers. Avoided database dependencies, using an atomic `RwLock` in-memory setup as required.
