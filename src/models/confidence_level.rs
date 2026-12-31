use laravel::model::{HasMany, model};
use laravel::time::Timestamp;

use crate::models::Pick;

#[model]
pub struct ConfidenceLevel {
    pub id: u64,
    pub percent: i32,
    pub title: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub picks: HasMany<Pick>,
}
