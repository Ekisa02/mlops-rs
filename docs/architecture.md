# Architecture Overview

mlops-rs is intentionally small to demonstrate core patterns for building an MLOps service in Rust:

- api/ - HTTP layer (Actix Web). Accepts model registrations, artifact uploads, listing.
- registry/ - in-memory registry for models and experiments. Swapable with DB-backed implementation.
- storage/ - artifact storage trait with a LocalFilesystem adapter. Can be replaced with S3, GCS, etc.
- async-first design using Tokio and RwLock for concurrency.

Extending

- Add persistent storage: implement a DB-backed Registry (Postgres/Sqlx)
- Add authentication middleware to the API
- Add model deployment/actions and version promotion workflows
