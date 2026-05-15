# SHA-256 File Checksum

A self-hosted web tool for computing SHA-256 checksums of files, built with **Rust** (Actix Web) and containerised for **Podman** (or Docker).

Inspired by [emn178/online-tools](https://emn178.github.io/online-tools/sha256_checksum.html).

## Features

- Drag-and-drop file upload
- SHA-256 and HMAC-SHA256
- Output encoding: hex (lower/upper), Base64
- Paste an expected hash to verify a match
- Upload progress bar
- Single static binary — no JS build step
- Configurable max upload size (default 512 MiB)

## Quick start with Podman Compose

```bash
podman-compose up -d          # build & run
# or with Docker:
docker compose up -d
```

Then open <http://localhost:8080>.

## Run locally (no container)

```bash
cargo run --release
# opens on http://localhost:8080
```

### Environment variables

| Variable | Default | Description |
|---|---|---|
| `BIND_ADDR` | `0.0.0.0:8080` | Listen address |
| `MAX_UPLOAD_MB` | `512` | Maximum upload size in MiB |

## API

```
POST /api/checksum?encoding=hex-lower&hmac_key=secret
Content-Type: multipart/form-data  (field name: "file")

→ 200  { "hash": "abc123…", "filename": "doc.pdf", "size": 102400 }
```

## Container build (manual)

```bash
podman build -t sha256-checksum -f Containerfile .
podman run --rm -p 8080:8080 sha256-checksum
```
