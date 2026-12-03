// src/models/job_application.rs
use laravel::{model::model, time::Timestamp};

#[model]
pub struct JobApplication {
    pub id: i64,
    pub company: String,
    pub role: String,
    #[default]
    pub stack: String,
    #[default]
    pub status: String,
    pub job_url: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
