# SDD Coverage / SDD Navigator

SDD Coverage is a traceability tool that parses Software Design Document (SDD) requirements and tasks (from YAML files) and scans codebases for `@req` annotations. It aggregates this data to calculate implementation and test coverage, ensuring that your code properly implements and tests your defined requirements.

## How to Build
To build the project from source, use Cargo:
```bash
cargo build --release
```

## How to Run: Server Mode
Start the HTTP server to interact with the API:
```bash
cargo run --release -- server --port 8080
```
This runs a local server at `http://localhost:8080` returning structured JSON data.

## Typical API Flow
After starting the server, trigger an initial scan first:

```bash
curl -X POST http://localhost:8080/scan
```

## How to Run: CLI Mode
Run a one-off strict scan to check for missing traceability or orphans:
```bash
cargo run --release -- scan --requirements requirements.yaml --tasks tasks.yaml --source src --tests tests --strict
```
In `--strict` mode, the CLI will exit with code `1` if any requirements are uncovered or if there are orphan tasks/annotations.

## API Overview
- `GET /healthcheck`: Check server status.
- `POST /scan`: Start an asynchronous background scan. Returns 202 Accepted.
- `GET /scan`: Get the state of the most recent scan and its timing metadata. If no scan has been triggered yet, the endpoint returns a not-found error.
- `GET /stats`: Get coverage percentage, requirement stats, and annotation/task summaries.
- `GET /requirements`: List all requirements. Supports `?type=`, `?status=`, `?sort=`, and `?order=`.
- `GET /requirements/{requirementId}`: Get deep details of a single requirement including linked code snippets and tasks.
- `GET /tasks`: List tasks. Supports `?status=`, `?orphans=true/false`, and sorting.
- `GET /annotations`: List code annotations. Supports `?type=`, `?orphans=true/false`.

## Self-Hosting / Self-Scan
This repository is fully traceable against its own internal requirements. To verify the project's own SDD coverage:
```bash
cargo run --release -- scan --requirements requirements.yaml --tasks tasks.yaml --source src --tests tests --strict
```
