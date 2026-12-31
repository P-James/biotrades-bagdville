use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::{aura, crier};
use crate::http::handlers::admin;
use crate::models::{AuraTier, Stock};

/// An admin confirms that a stock really doubled, crowning its holders.
pub async fn store(mut stock: Stock) -> laravel::Result<Redirect> {
    if stock.doubled_on.is_none() {
        invalid!(stock => "This stock hasn't doubled.");
    }

    update!(stock { double_confirmed: true }).await?;

    let tiers = AuraTier::ranked().await?;
    let mut lines = vec![format!("👑 The Royal Auditor confirms it: ${} DOUBLED!", stock.ticker)];
    lines.extend(aura::announce_new_tiers(&stock, &tiers).await?);
    crier::announce(&lines).await?;

    Ok(redirect!(admin::show))
}
