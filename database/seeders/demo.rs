use laravel::db::seeder;
use laravel::model::{create, update};
use laravel::time::civil::date;

use crate::actions::aura;
use crate::models::{Character, ConfidenceLevel, Pick, Stock, User};

/// Fills the chamber with made-up players and prices for trying the game locally.
#[seeder(without_events)]
pub async fn demo() -> laravel::Result<()> {
    let levels = ConfidenceLevel::query()
        .order_by(ConfidenceLevel::percent)
        .get()
        .await?;
    let characters = [
        Character::Male,
        Character::Female,
        Character::Nonbinary,
        Character::Hooded,
    ];

    // (player, ticker, start, peak gain, lowest close gain, latest gain)
    let picks: [(&str, &str, f64, f64, f64, f64); 18] = [
        ("PerryJ", "VKTX", 26.10, 1.12, -0.05, 1.04),
        ("PerryJ", "SAVA", 5.00, 0.08, -0.62, -0.58),
        ("biobagz", "MRNA", 38.40, 0.22, -0.31, -0.38),
        ("biobagz", "NVAX", 7.90, 0.12, -0.83, -0.81),
        ("PDUFA_Pete", "CRSP", 41.20, 0.71, -0.02, 0.66),
        ("PDUFA_Pete", "BEAM", 24.70, 0.47, -0.08, 0.42),
        ("CatalystCat", "IOVA", 3.80, 0.33, -0.12, 0.27),
        ("CatalystCat", "RXRX", 6.20, 0.05, -0.41, -0.22),
        ("DiamondDoc", "SRPT", 102.0, 0.95, -0.04, 0.88),
        ("DiamondDoc", "NTLA", 9.40, 0.16, -0.26, 0.12),
        ("DiamondDoc", "ARWR", 18.30, 0.58, -0.01, 0.53),
        ("HopiumHannah", "OCGN", 0.88, 0.04, -0.93, -0.92),
        ("HopiumHannah", "ALT", 4.10, 0.61, -0.21, 0.07),
        ("MedtechMo", "ISRG", 530.0, 0.11, -0.03, 0.09),
        ("MedtechMo", "PODD", 280.0, 0.02, -0.17, -0.14),
        ("Wraithling", "BNTX", 112.0, 0.36, -0.06, 0.31),
        ("Wraithling", "EXAS", 56.0, 0.18, -0.47, -0.46),
        ("QuietQuant", "REGN", 720.0, 0.07, -0.09, 0.02),
    ];

    for (index, (player, ticker, start, peak, lowest, latest)) in picks.into_iter().enumerate() {
        let user = match User::first_where(User::username.eq(player)).await? {
            Some(user) => user,
            None => create!(User::factory() { username: player, name: player }).await?,
        };

        let mut stock = create!(Stock {
            ticker: ticker,
            name: format!("{ticker} Therapeutics (demo)"),
            industry: "Pharmaceutical Preparations",
            start_price: start,
            latest_price: start,
        })
        .await?;

        for (day, high, close) in [(4, peak, lowest), (5, latest.max(lowest), latest)] {
            create!(stock.days() {
                traded_on: date(2027, 1, day),
                start_price: start,
                high: start * (1.0 + high),
                close: start * (1.0 + close),
            })
            .await?;
        }
        create!(Pick {
            user: &user,
            stock: &stock,
            confidence_level_id: levels[index % levels.len()].id,
            character: characters[index % characters.len()],
            entered_on: date(2027, 1, 1),
        })
        .await?;

        aura::recompute(&mut stock).await?;
        if peak >= 1.0 {
            update!(stock { double_confirmed: true }).await?;
        }
    }

    Ok(())
}
