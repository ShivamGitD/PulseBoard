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
    #[default]
    pub follow_up_due: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
