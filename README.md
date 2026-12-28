# mlops-rs

mlops-rs is a compact MLOps starter service written in Rust leveraging Actix Web and Tokio. It demonstrates a small model registry, experiment tracking, artifact storage interface, and HTTP APIs for model lifecycle operations. The project emphasizes modularity and async patterns suitable for extension into production.

Features

- Model registry (in-memory + pluggable storage adapter)
- Experiment tracking metadata API
- Artifact storage trait with an example local filesystem adapter
- Async HTTP API using Actix Web and Tokio runtime
- Unit and integration tests

Getting started

Requirements

- Rust 1.70+ (with cargo)

Run the server:

```
cargo run --bin mlops-server
```

Run tests:

```
cargo test
```

Project layout

- Cargo.toml - dependency metadata
- .gitignore
- src/ - core library and binary
- tests/ - integration tests
- docs/ - short design notes and API examples

Contributing

This repository is a template. Open issues or PRs with improvements.
