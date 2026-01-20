package main

import (
	"context"
	"log"
	"net/http"

	"github.com/google/uuid"
	"github.com/labstack/echo/v4"
	"github.com/labstack/echo/v4/middleware"
	
	"dataforge-api/internal/handlers"
	"dataforge-api/internal/models"
)

func main() {
	// Initialize Echo
	e := echo.New()

	// Middleware
	e.Use(middleware.Logger())
	e.Use(middleware.Recover())
	e.Use(middleware.CORS())

	// Routes
	e.GET("/health", func(c echo.Context) error {
		return c.String(http.StatusOK, "OK")
	})

	// Initialize dependencies (Mocked for demo)
	// minioClient := ...
	// asynqClient := ...
	repo := &InMemoryJobRepo{}
	
	uploadHandler := handlers.NewUploadHandler(nil, nil, repo)

	api := e.Group("/api/v1")
	api.POST("/upload", uploadHandler.HandleUpload)

	// Start server
	log.Println("Starting DataForge API on :8080")
	e.Logger.Fatal(e.Start(":8080"))
}

type InMemoryJobRepo struct{}
func (r *InMemoryJobRepo) Create(ctx context.Context, job *models.Job) error { return nil }
func (r *InMemoryJobRepo) GetByID(ctx context.Context, id uuid.UUID) (*models.Job, error) { return nil, nil }
func (r *InMemoryJobRepo) Update(ctx context.Context, job *models.Job) error { return nil }
