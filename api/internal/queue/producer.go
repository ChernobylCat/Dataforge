package queue

import (
	"encoding/json"

	"github.com/hibiken/asynq"
)

const (
	TypeExtraction = "document:extract"
)

type ExtractionPayload struct {
	JobID        string           `json:"job_id"`
	InputKey     string           `json:"input_key"`
	OutputPrefix string           `json:"output_prefix"`
	Config       ExtractionConfig `json:"config"`
	WebhookURL   string           `json:"webhook_url"`
}

type ExtractionConfig struct {
	EnableOCR         bool     `json:"enable_ocr"`
	OCRLanguages      []string `json:"ocr_languages"`
	ChunkTargetTokens int      `json:"chunk_target_tokens"`
	ChunkOverlapRatio float32  `json:"chunk_overlap_ratio"`
	ExtractImages     bool     `json:"extract_images"`
	OutputFormat      string   `json:"output_format"`
}

func NewExtractionTask(payload *ExtractionPayload) *asynq.Task {
	jsonPayload, _ := json.Marshal(payload)
	return asynq.NewTask(TypeExtraction, jsonPayload)
}
