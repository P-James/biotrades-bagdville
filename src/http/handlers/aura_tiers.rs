use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::admin;
use crate::models::{AuraTier, TierKind};

#[laravel::input(fills = AuraTier)]
#[validate(authenticated)]
pub struct TierInput {
    #[validate(one_of([TierKind::Glory, TierKind::Shame]))]
    kind: TierKind,
    #[validate(required, min_value(-100), max_value(1000))]
    threshold: i32,
    #[validate(required, max_length(60))]
    name: String,
}

pub async fn store(Valid(input): Valid<TierInput>) -> laravel::Result<Redirect> {
    check(&input, None).await?;

    create!(AuraTier { ..input }).await?;

    Ok(redirect!(admin::show))
}

pub async fn update(mut tier: AuraTier, Valid(input): Valid<TierInput>) -> laravel::Result<Redirect> {
    check(&input, Some(tier.id)).await?;

    update!(tier { ..input }).await?;

    Ok(redirect!(admin::show))
}

pub async fn destroy(tier: AuraTier) -> laravel::Result<Redirect> {
    tier.delete().await?;

    Ok(redirect!(admin::show))
}

async fn check(input: &TierInput, ignore: Option<u64>) -> laravel::Result<()> {
    match input.kind {
        TierKind::Glory if input.threshold <= 0 => invalid!(threshold => "Glory starts above 0%."),
        TierKind::Shame if input.threshold >= 0 => invalid!(threshold => "Shame starts below 0%."),
        _ => {}
    }

    let taken = AuraTier::query()
        .filter(AuraTier::kind.eq(input.kind) & AuraTier::threshold.eq(input.threshold))
        .filter(AuraTier::id.ne(ignore.unwrap_or(0)))
        .exists()
        .await?;
    if taken {
        invalid!(threshold => "Another tier already starts at that percentage.");
    }

    Ok(())
}
