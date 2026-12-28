# HTTP API

POST /api/models
- Body: {"name": "model", "version":"v1", "checksum": null}
- Returns: ModelMeta JSON

GET /api/models
- Returns: list of models

PUT /api/artifacts/{key}
- Body: binary
- Uploads an artifact to configured storage

GET /api/artifacts/{key}
- Returns: artifact bytes
