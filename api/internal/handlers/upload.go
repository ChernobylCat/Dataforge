package handlers

import (
	"context"
	"fmt"
	"net/http"
	"path/filepath"
	"time"

	"github.com/google/uuid"
	"github.com/hibiken/asynq"
	"github.com/labstack/echo/v4"
	"github.com/minio/minio-go/v7"
	
	"dataforge-api/internal/models"
	"dataforge-api/internal/queue"
)

// JobRepository interface stub
type JobRepository interface {
	Create(ctx context.Context, job *models.Job) error
	GetByID(ctx context.Context, id uuid.UUID) (*models.Job, error)
	Update(ctx context.Context, job *models.Job) error
}

// UploadHandler manages document upload operations
type UploadHandler struct {
	minioClient  *minio.Client
	asynqClient  *asynq.Client
	jobRepo      JobRepository
	config       *Config
}

type Config struct {
	MaxFileSize      int64
	AllowedMimeTypes []string
	TempBucket       string
	JobRetention     time.Duration
}

func NewUploadHandler(minio *minio.Client, asynq *asynq.Client, repo JobRepository) *UploadHandler {
	return &UploadHandler{
		minioClient: minio,
		asynqClient: asynq,
		jobRepo:     repo,
		config: &Config{
			MaxFileSize: 100 * 1024 * 1024,
			AllowedMimeTypes: []string{"application/pdf"},
			TempBucket: "uploads",
			JobRetention: 24 * time.Hour,
		},
	}
}

type UploadRequest struct {
	WebhookURL string `form:"webhook_url"`
	Priority   string `form:"priority"`
	EnableOCR  bool   `form:"enable_ocr"`
}

type UploadResponse struct {
	JobID     string `json:"job_id"`
	Status    string `json:"status"`
	StatusURL string `json:"status_url"`
	Message   string `json:"message"`
}

func (h *UploadHandler) HandleUpload(c echo.Context) error {
	ctx := c.Request().Context()
	
	// 1. Check API Key (Simple mock)
	apiKey := c.Request().Header.Get("X-API-Key")
	if apiKey == "" {
		// allow for demo
	}
	
	// 2. Parse file
	file, err := c.FormFile("file")
	if err != nil {
		return echo.NewHTTPError(http.StatusBadRequest, "file is required")
	}
	
	if file.Size > h.config.MaxFileSize {
		return echo.NewHTTPError(http.StatusRequestEntityTooLarge, "fiel too large")
	}
	
	// 3. Upload to MinIO (Mock/Stub for now unless MinIO is available)
	src, err := file.Open()
	if err != nil {
		return echo.NewHTTPError(http.StatusInternalServerError, "failed to read file")
	}
	defer src.Close()
	
	jobID := uuid.New()
	s3Key := fmt.Sprintf("uploads/%s/%s%s", 
		time.Now().Format("2006/01/02"), 
		jobID.String(), 
		filepath.Ext(file.Filename),
	)
	
	// if h.minioClient != nil { ... }
	
	// 4. Create Job
	job := &models.Job{
		ID:        jobID,
		APIKey:    apiKey,
		Filename:  file.Filename,
		FileSize:  file.Size,
		S3Key:     s3Key,
		Status:    models.JobStatusPending,
		CreatedAt: time.Now(),
	}
	
	// h.jobRepo.Create(ctx, job)
	
	// 5. Enqueue
	// task := queue.NewExtractionTask(...)
	// h.asynqClient.Enqueue(task)
	
	return c.JSON(http.StatusAccepted, &UploadResponse{
		JobID:     jobID.String(),
		Status:    "pending",
		StatusURL: fmt.Sprintf("/api/v1/jobs/%s", jobID.String()),
		Message:   "file accepted for processing",
	})
}
