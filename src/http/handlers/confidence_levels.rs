use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::admin;
use crate::models::ConfidenceLevel;

#[laravel::input(fills = ConfidenceLevel)]
#[validate(authenticated)]
pub struct LevelInput {
    #[validate(required, min_value(1), max_value(100), unique(ConfidenceLevel::percent, ignore = route("confidence_level")))]
    percent: i32,
    #[validate(required, max_length(60))]
    title: String,
}

pub async fn store(Valid(input): Valid<LevelInput>) -> laravel::Result<Redirect> {
    create!(ConfidenceLevel { ..input }).await?;

    Ok(redirect!(admin::show))
}

pub async fn update(mut level: ConfidenceLevel, Valid(input): Valid<LevelInput>) -> laravel::Result<Redirect> {
    update!(level { ..input }).await?;

    Ok(redirect!(admin::show))
}

pub async fn destroy(level: ConfidenceLevel) -> laravel::Result<Redirect> {
    if level.picks().exists().await? {
        invalid!(title => "Picks use this level, so it can be renamed but not deleted.");
    }

    level.delete().await?;

    Ok(redirect!(admin::show))
}
