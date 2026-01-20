# Dataforge

> Dataforge - Unified data pipeline orchestration platform (Polyglot services).

---

DataForge is a distributed system for ingesting, extracting, and chunking documents (PDF, DOCX) for LLM RAG applications.

## Project Structure

- **`worker/`**     : Rust-based extraction engine using `pdfium-render` and `tokio`.
- **`api/`**        : Go-based API Gateway using Echo and Asynq.

## Prerequisites

- **Rust** 1.70+ (`cargo`)
- **Go** 1.21+
- **Redis** (for Asynq queue)
- **MinIO/S3** (for file storage)
- **PDFium** library (needed for the Rust worker at runtime)

## Setup & Running

### 1. Start Support Services
Ensure Redis and MinIO are running. You can use Docker:
```bash
docker run -d -p 6379:6379 redis
docker run -d -p 9000:9000 -p 9001:9001 minio/minio server /data --console-address ":9001"
```

### 2. Run the Go API
```bash
cd api
go mod tidy
go run main.go
```
The API will start on `http://localhost:8080`.

### 3. Run the Rust Worker
```bash
cd worker
# Ensure pdfium.dll / libpdfium.so is available in the library path
cargo run
```

## API Usage

**Upload a File:**
```bash
curl -X POST -F "file=@/path/to/document.pdf" \
     -H "X-API-Key: test-key" \
     http://localhost:8080/api/v1/upload
```

**Check Job Status:**
```bash
curl http://localhost:8080/api/v1/jobs/{job_id}
```

## 📄 License
MIT


