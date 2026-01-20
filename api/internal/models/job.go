package models

import (
	"time"

	"github.com/google/uuid"
)

type Priority int

const (
	PriorityCritical Priority = 0
	PriorityNormal   Priority = 1
	PriorityBulk     Priority = 2
)

type JobStatus string

const (
	JobStatusPending    JobStatus = "pending"
	JobStatusProcessing JobStatus = "processing"
	JobStatusCompleted  JobStatus = "completed"
	JobStatusFailed     JobStatus = "failed"
)

type Job struct {
	ID           uuid.UUID   `json:"id" db:"id"`
	BatchID      *uuid.UUID  `json:"batch_id,omitempty" db:"batch_id"`
	APIKey       string      `json:"-" db:"api_key"`
	Filename     string      `json:"filename" db:"filename"`
	MimeType     string      `json:"mime_type" db:"mime_type"`
	FileSize     int64       `json:"file_size" db:"file_size"`
	S3Key        string      `json:"-" db:"s3_key"`
	WebhookURL   string      `json:"webhook_url,omitempty" db:"webhook_url"`
	Status       JobStatus   `json:"status" db:"status"`
	Priority     Priority    `json:"priority" db:"priority"`
	EnableOCR    bool        `json:"enable_ocr" db:"enable_ocr"`
	ErrorMessage string      `json:"error_message,omitempty" db:"error_message"`
	ResultURL    string      `json:"result_url,omitempty" db:"result_url"`
	CreatedAt    time.Time   `json:"created_at" db:"created_at"`
	CompletedAt  *time.Time  `json:"completed_at,omitempty" db:"completed_at"`
	Stats        interface{} `json:"stats,omitempty" db:"stats"` // JSONB
}
