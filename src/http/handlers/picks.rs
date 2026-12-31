use laravel::config::Section;
use laravel::model::create;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::invalid;

use crate::actions::stocks;
use crate::config::game::Game;
use crate::http::handlers::chamber::{self, PICKS_PER_PLAYER};
use crate::models::{Character, ConfidenceLevel, Pick, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewPick {
    #[transform(uppercase)]
    #[validate(required, max_length(10), alpha_dash, ascii)]
    ticker: String,
    #[validate(required, exists(ConfidenceLevel::id))]
    confidence_level_id: u64,
    #[validate(one_of([Character::Male, Character::Female, Character::Nonbinary, Character::Hooded]))]
    character: Character,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    game: Section<Game>,
    Valid(input): Valid<NewPick>,
) -> laravel::Result<Redirect> {
    if !game.is_entry_open() {
        invalid!(ticker => "The chamber doors are closed. Picks could be made from Jan 1 to Jan 9.");
    }

    let attempts = format!("picks:{}", user.id);
    if rate_limit::attempt(&attempts, Limit::per_minute(10)).await?.is_err()
        || rate_limit::attempt(&format!("{attempts}:day"), Limit::per_day(50))
            .await?
            .is_err()
    {
        invalid!(ticker => "The scribes need a breather. Try again in a minute.");
    }

    let picks = user.picks().get().await?;
    if picks.len() >= PICKS_PER_PLAYER {
        invalid!(ticker => "You have already summoned all three of your champions.");
    }

    let stock = match stocks::find_or_add(&input.ticker).await? {
        Ok(stock) => stock,
        Err(rejection) => invalid!(ticker => rejection.message()),
    };
    if picks.iter().any(|pick| pick.stock_id == stock.id) {
        invalid!(ticker => format!("You already have a champion riding on ${}.", stock.ticker));
    }

    create!(Pick {
        user: &user,
        stock: &stock,
        confidence_level_id: input.confidence_level_id,
        character: input.character,
        entered_on: Pick::entry_date()?,
    })
    .await?;

    Ok(redirect!(chamber::show))
}
