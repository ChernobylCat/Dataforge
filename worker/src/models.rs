//! DataForge Core Domain Types
//! High-performance document ingestion pipeline structures

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use std::collections::HashMap;

// ============================================================================
// Document Level
// ============================================================================

/// Root document representation after extraction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    /// Unique document identifier
    pub id: Uuid,
    /// Original filename
    pub filename: String,
    /// MIME type (application/pdf, application/vnd.openxmlformats-officedocument.wordprocessingml.document)
    pub mime_type: String,
    /// Total page count
    pub page_count: usize,
    /// Document-level metadata extracted from PDF info dict or DOCX core.xml
    pub metadata: DocumentMetadata,
    /// Ordered collection of pages
    pub pages: Vec<Page>,
    /// Processing statistics
    pub stats: ProcessingStats,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentMetadata {
    pub title: Option<String>,
    pub author: Option<String>,
    pub subject: Option<String>,
    pub creator: Option<String>,
    pub producer: Option<String>,
    pub creation_date: Option<String>,
    pub modification_date: Option<String>,
    /// Custom metadata key-value pairs
    pub custom: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessingStats {
    /// Total extraction time in milliseconds
    pub extraction_time_ms: u64,
    /// OCR processing time (if applicable)
    pub ocr_time_ms: Option<u64>,
    /// Number of pages requiring OCR
    pub ocr_page_count: usize,
    /// Total character count
    pub total_characters: usize,
    /// Total table count
    pub table_count: usize,
    /// Total image count
    pub image_count: usize,
}

// ============================================================================
// Page Level
// ============================================================================

/// Single page representation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Page {
    /// 1-indexed page number
    pub page_number: usize,
    /// Page dimensions in points (1/72 inch)
    pub width: f32,
    pub height: f32,
    /// Extraction method used
    pub extraction_method: ExtractionMethod,
    /// Ordered content blocks (reading order)
    pub content_blocks: Vec<ContentBlock>,
    /// Header content (if detected)
    pub header: Option<String>,
    /// Footer content (if detected)
    pub footer: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ExtractionMethod {
    /// Direct text extraction from PDF operators
    Native,
    /// OCR was required (scanned page or image-based)
    Ocr,
    /// Hybrid: some native text + OCR for images
    Hybrid,
}

// ============================================================================
// Content Block Level
// ============================================================================

/// A semantic unit of content within a page
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentBlock {
    /// Unique block identifier
    pub id: Uuid,
    /// Block type discriminator
    pub block_type: BlockType,
    /// Bounding box in page coordinates (x, y, width, height)
    pub bbox: BoundingBox,
    /// Reading order index within page
    pub reading_order: usize,
    /// Confidence score (0.0-1.0, primarily for OCR)
    pub confidence: f32,
    /// The actual content
    pub content: BlockContent,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum BlockType {
    /// Heading (H1-H6 equivalent)
    Heading { level: u8 },
    /// Regular paragraph text
    Paragraph,
    /// Bulleted or numbered list
    List { ordered: bool },
    /// Tabular data
    Table,
    /// Image or figure
    Image,
    /// Code block or preformatted text
    Code,
    /// Mathematical formula
    Formula,
    /// Page header (repeated)
    PageHeader,
    /// Page footer (repeated)
    PageFooter,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoundingBox {
    /// X coordinate of top-left corner
    pub x: f32,
    /// Y coordinate of top-left corner
    pub y: f32,
    /// Width of bounding box
    pub width: f32,
    /// Height of bounding box
    pub height: f32,
}

/// Content payload variant
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum BlockContent {
    /// Plain text content with optional formatting hints
    Text(TextContent),
    /// Table structure
    Table(TableContent),
    /// Image reference and optional extracted text
    Image(ImageContent),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextContent {
    /// Raw text content
    pub text: String,
    /// Detected font family
    pub font_family: Option<String>,
    /// Font size in points
    pub font_size: Option<f32>,
    /// Style flags
    pub is_bold: bool,
    pub is_italic: bool,
    /// Text color (hex)
    pub color: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableContent {
    /// Number of rows
    pub row_count: usize,
    /// Number of columns
    pub column_count: usize,
    /// Header row index (usually 0)
    pub header_row: Option<usize>,
    /// Cell data in row-major order
    pub cells: Vec<Vec<TableCell>>,
    /// Pre-rendered Markdown representation
    pub markdown: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableCell {
    /// Cell text content
    pub text: String,
    /// Row span (default 1)
    pub rowspan: usize,
    /// Column span (default 1)
    pub colspan: usize,
    /// Is header cell
    pub is_header: bool,
    /// Text alignment
    pub alignment: TextAlignment,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum TextAlignment {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageContent {
    /// S3/MinIO key for extracted image
    pub storage_key: String,
    /// Original image format
    pub format: String,
    /// Image dimensions
    pub width_px: u32,
    pub height_px: u32,
    /// OCR text from image (if extracted)
    pub ocr_text: Option<String>,
    /// Alt text or caption (if available)
    pub alt_text: Option<String>,
}

// ============================================================================
// Chunk Level (Output for Vector DB)
// ============================================================================

/// A semantic chunk optimized for RAG retrieval
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Chunk {
    /// Unique chunk identifier
    pub id: Uuid,
    /// Parent document ID
    pub document_id: Uuid,
    /// Sequential chunk index within document
    pub chunk_index: usize,
    /// Source page numbers (may span multiple)
    pub source_pages: Vec<usize>,
    /// Hierarchical path (e.g., "Chapter 1 > Section 1.2")
    pub heading_path: Vec<String>,
    /// The chunk text content (Markdown formatted)
    pub content: String,
    /// Token count (using tiktoken cl100k_base or similar)
    pub token_count: usize,
    /// Content hash for deduplication
    pub content_hash: String,
    /// Chunk metadata for filtering
    pub metadata: ChunkMetadata,
    /// Overlap with previous chunk (for context)
    pub overlap_prev: Option<String>,
    /// Overlap with next chunk (for context)
    pub overlap_next: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkMetadata {
    /// Primary content type in this chunk
    pub primary_type: BlockType,
    /// Contains a table
    pub has_table: bool,
    /// Contains an image reference
    pub has_image: bool,
    /// Contains code
    pub has_code: bool,
    /// Language detection (ISO 639-1)
    pub language: Option<String>,
    /// Custom tags from extraction
    pub tags: Vec<String>,
}

// ============================================================================
// Processing Job Types
// ============================================================================

/// Job definition (matches Asynq task payload)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractionJob {
    /// Unique job identifier
    pub job_id: Uuid,
    /// S3 key for input file
    pub input_key: String,
    /// Expected output S3 prefix
    pub output_prefix: String,
    /// Processing configuration
    pub config: ExtractionConfig,
    /// Webhook URL for completion notification
    pub webhook_url: Option<String>,
    /// Priority level (0 = highest)
    pub priority: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractionConfig {
    /// Enable OCR for scanned pages
    pub enable_ocr: bool,
    /// OCR language hints (ISO 639-1)
    pub ocr_languages: Vec<String>,
    /// Target chunk size in tokens
    pub chunk_target_tokens: usize,
    /// Chunk overlap ratio (0.0-0.5)
    pub chunk_overlap_ratio: f32,
    /// Extract images to separate files
    pub extract_images: bool,
    /// Output format
    pub output_format: OutputFormat,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum OutputFormat {
    #[default]
    Markdown,
    Json,
    Both,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractionResult {
    /// Job identifier
    pub job_id: Uuid,
    /// Processing status
    pub status: JobStatus,
    /// S3 key for Markdown output
    pub markdown_key: Option<String>,
    /// S3 key for JSON output
    pub json_key: Option<String>,
    /// S3 keys for extracted images
    pub image_keys: Vec<String>,
    /// Generated chunks
    pub chunks: Vec<Chunk>,
    /// Processing statistics
    pub stats: ProcessingStats,
    /// Error message (if failed)
    pub error: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum JobStatus {
    Pending,
    Processing,
    Completed,
    Failed,
    Cancelled,
}

// ============================================================================
// Supporting Types (Internal)
// ============================================================================

/// Raw text object from PDF
#[derive(Debug, Clone)]
pub struct TextObject {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub font_size: f32,
    pub char_index: usize,
}

/// Grouped text block
#[derive(Debug, Clone)]
pub struct TextBlock {
    pub text: String,
    pub bbox: BoundingBox,
    pub font_family: Option<String>,
    pub font_size: Option<f32>,
    pub is_bold: bool,
    pub is_italic: bool,
}
