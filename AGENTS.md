# AGENTS.md

## Project at a glance
- `data-generator-tool` is a Rust CLI that generates fake tabular data from a JSON schema and can also read/write CSV or Parquet datasets.
- The main flow is `schema.json` -> `src/generate.rs` -> `polars::DataFrame` -> `src/extract.rs` for persistence.
- `src/main.rs` owns CLI parsing, input/output routing, and timing/logging.

## Key files to know
- `schema.json`: canonical example of the schema shape (`main_seed` + `columns[]`).
- `src/generate.rs`: schema-driven column generators; unsupported `type` values currently `panic!`.
- `src/extract.rs`: CSV/Parquet readers/writers plus stats sidecar generation.
- `src/locales/hu.rs`: custom Hungarian locale wired into `generate.rs` via `HU` / `HungarianCityName`.

## Schema and generation conventions
- Each column definition uses `name`, `type`, and optional type-specific fields such as `seed`, `format`, `min`, `max`, `values`, `start`, `end`, or `ratio`.
- Generation is intentionally deterministic per row for most types: `main_seed` is the default, and per-column `seed` overrides it.
- Example types implemented in `src/generate.rs`: `Hash`, `Uuid`, `RowNumber`, `Number`, `Date`, `Bool`, `Enum`, `Words`, and several fake-data providers like `FirstName`, `Address`, `CompanyName`.
- `Hash` uses `sha2::Sha256`; `Uuid` uses `Uuid::from_u128` with a seeded RNG; most other types use `fake` + `StdRng`.

## CLI and runtime behavior
- CLI flags map to env vars: `DATAGEN_SCHEMA_FILE`, `DATAGEN_NUM_ROWS`, `DATAGEN_NUM_THREADS`, `DATAGEN_OUTPUT_PATH`, `DATAGEN_INPUT_PATH`, `DATAGEN_OUTPUT_FORMAT`.
- `-f/--format` controls both read and write mode; the code does not infer CSV vs Parquet from the file extension.
- `-t/--threads` sets `RAYON_NUM_THREADS`; the default is `1`.
- If `-i/--input` is set, the tool reads an existing file or partitioned directory instead of generating fresh data.

## Output layout conventions
- CSV output uses `;` as the separator in `src/extract.rs`.
- A single output file produces a data file plus a `*-stats.csv` or `*-stats.parquet` sibling.
- A directory output or a path ending in `/` produces partitioned data under `dataset=<id>/part-00000.*` plus matching stats files.
- Partitioned writes clean up existing `.csv`/`.parquet` files in the dataset directory before rewriting.

## Working with the codebase
- Use `schema.json` as the quickest smoke test for generator changes.
- Keep new generators aligned with the existing `create_series_from_type` match pattern in `src/generate.rs`.
- When adding new output formats or readers, update both the read and write branches in `src/main.rs`.
- The project depends on `polars`, `rayon`, `fake`, `clap`, `serde_json`, `sha2`, `chrono`, and `uuid`; check `Cargo.toml` before changing data types or parallel behavior.

## Validation and debugging
- `cargo test` currently acts as a compile check; on this Windows workspace it fails without the MSVC linker (`link.exe`) / Visual Studio Build Tools.
- For quick manual validation, try `cargo run -- -s schema.json -r 10 -f csv -o out.csv`.
- For round-trip checks, read back a generated file with `-i` and the same `-f` value.

