use laravel::db::Vector;
use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Document {
    pub id: i64,
    pub kind: String,
    pub source_id: String,
    pub title: String,
    pub url: String,
    pub language: String,
    pub published: bool,
    pub content_hash: String,
    pub indexed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct DocumentChunk {
    pub id: i64,
    pub document_id: i64,
    pub chunk_index: i32,
    pub content: String,
    pub embedding: Vector,
    pub checksum: String,
    pub created_at: Timestamp,
}
