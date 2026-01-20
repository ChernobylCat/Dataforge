use crate::models::{Document, Chunk, ChunkMetadata, ExtractionConfig, BlockType, BlockContent};
use uuid::Uuid;
use anyhow::Result;

#[derive(Debug, Clone)]
pub struct SemanticChunker;

impl SemanticChunker {
    pub fn new() -> Self {
        Self
    }

    pub fn chunk_document(&self, doc: &Document, config: &ExtractionConfig) -> Result<Vec<Chunk>> {
        let mut chunks = Vec::new();
        let mut current_chunk_text = String::new();
        let mut current_token_count = 0;
        let mut start_source_page = 1;
        
        let target_tokens = config.chunk_target_tokens;
        // Simple approximation: 1 token ~= 4 chars
        let target_chars = target_tokens * 4; 
        
        for page in &doc.pages {
            for block in &page.content_blocks {
                // Determine if we should split before this block
                let block_text = match &block.content {
                    BlockContent::Text(t) => t.text.clone(),
                    BlockContent::Table(t) => t.markdown.clone(),
                    BlockContent::Image(i) => i.alt_text.clone().unwrap_or_default(),
                };
                
                let block_len = block_text.len();
                let is_heading = matches!(block.block_type, BlockType::Heading { .. });
                
                // Splitting logic:
                // 1. If adding this block exceeds limit significantly AND we have enough content
                // 2. If this is a major heading (H1) and we have existing content
                
                let split_force = is_heading && current_token_count > target_chars / 2;
                let split_size = current_token_count + block_len > target_chars;
                
                if (split_force || split_size) && !current_chunk_text.is_empty() {
                    chunks.push(self.create_chunk(
                        doc.id, 
                        chunks.len(), 
                        &current_chunk_text, 
                        vec![start_source_page], // Simplified page tracking
                        &[] // TODO: Path tracking
                    ));
                    
                    current_chunk_text.clear();
                    current_token_count = 0;
                    start_source_page = page.page_number;
                }
                
                if !current_chunk_text.is_empty() {
                    current_chunk_text.push_str("\n\n");
                }
                current_chunk_text.push_str(&block_text);
                current_token_count += block_len;
            }
        }
        
        // Final chunk
        if !current_chunk_text.is_empty() {
            chunks.push(self.create_chunk(
                doc.id,
                chunks.len(),
                &current_chunk_text,
                vec![start_source_page],
                &[]
            ));
        }

        Ok(chunks)
    }

    fn create_chunk(
        &self, 
        doc_id: Uuid, 
        index: usize, 
        content: &str, 
        pages: Vec<usize>, 
        path: &[String]
    ) -> Chunk {
        // approx token count
        let token_count = content.len() / 4;
        
        Chunk {
            id: Uuid::new_v4(),
            document_id: doc_id,
            chunk_index: index,
            source_pages: pages,
            heading_path: path.to_vec(),
            content: content.to_string(),
            token_count,
            content_hash: format!("{:x}", md5::compute(content)),
            metadata: ChunkMetadata {
                primary_type: BlockType::Paragraph, // simplified
                has_table: content.contains("|---"),
                has_image: content.contains("!["),
                has_code: content.contains("```"),
                language: Some("en".to_string()),
                tags: vec![],
            },
            overlap_prev: None, // TODO: Implement overlap
            overlap_next: None,
        }
    }
}
