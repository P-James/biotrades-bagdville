use std::collections::HashMap;

use app::actions::aura;
use app::models::{AuraTier, Character, ConfidenceLevel, Pick, Stock, User};
use laravel::auth::social;
use laravel::http::client::{self, Request};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};

const ENTRY_WEEK: &str = "2027-01-04T15:00:00Z";

#[laravel::test]
async fn anyone_signs_in_with_discord_and_no_email(app: Application) -> laravel::Result<()> {
    let _social = social::fake().with(
        "discord",
        social::User::fake("424242")
            .name("Perry")
            .raw(json!({ "user": { "id": "424242" } })),
    );

    let response = app.get("/auth/discord/callback").await;

    response.assert_redirect_to("/");
    app.assert_database_has(
        "users",
        json!({ "discord_id": "424242", "name": "Perry", "is_admin": false }),
    )
    .await;
    app.get("/admin").with_cookies_from(&response).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn admins_named_in_config_reach_the_auditors_desk(app: Application) {
    let _social = social::fake().with(
        "discord",
        social::User::fake("admin-1").raw(json!({ "user": { "id": "admin-1" } })),
    );

    let response = app.get("/auth/discord/callback").await;

    app.get("/admin").with_cookies_from(&response).await.assert_ok();
}

#[laravel::test]
async fn a_pick_is_measured_from_the_dec_31_close(app: Application) -> laravel::Result<()> {
    app.travel_to(ENTRY_WEEK.parse::<Timestamp>()?);
    let _http = market(Market::new().close("VKTX", date(2026, 12, 31), 20.0));
    let user = player().await?;

    app.post("/picks")
        .acting_as(&user)
        .json(new_pick("vktx").await?)
        .await
        .assert_redirect_to("/");

    let stock = Stock::first_where(Stock::ticker.eq("VKTX"))
        .await?
        .expect("the stock was added");
    assert_eq!(stock.start_price, 20.0);
    assert_eq!(stock.name, "Viking Therapeutics");
    app.assert_database_has(
        "picks",
        json!({ "user_id": user.id, "stock_id": stock.id, "character": "hooded" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_pick_before_the_dec_31_close_gets_that_close_overnight(app: Application) -> laravel::Result<()> {
    app.travel_to("2026-12-31T15:00:00Z".parse::<Timestamp>()?);
    let _http = market(
        Market::new()
            .close("VKTX", date(2026, 12, 30), 18.0)
            .close("VKTX", date(2026, 12, 31), 20.0)
            .split_adjusted_close("VKTX", 20.0)
            .minute_high("VKTX", date(2026, 12, 31), 20.5),
    );

    app.post("/picks")
        .acting_as(&player().await?)
        .json(new_pick("VKTX").await?)
        .await
        .assert_redirect_to("/");
    let mut stock = Stock::first_where(Stock::ticker.eq("VKTX"))
        .await?
        .expect("the stock was added");
    assert_eq!(
        stock.start_price, 18.0,
        "the Dec 30 close stands in until the market closes"
    );

    app.travel_to("2027-01-01T01:30:00Z".parse::<Timestamp>()?);
    aura::record_day(date(2026, 12, 31)).await?;

    stock.refresh().await?;
    assert_eq!(stock.start_price, 20.0);
    assert!(
        !stock.reverse_split,
        "an 11% jump to the real close is not a reverse split"
    );
    assert!(stock.latest_gain.abs() < 1e-9);

    Ok(())
}

#[laravel::test]
async fn picks_can_change_until_the_jan_4_open(app: Application) -> laravel::Result<()> {
    app.travel_to("2026-12-31T20:30:00Z".parse::<Timestamp>()?);
    let _http = market(
        Market::new()
            .close("VKTX", date(2026, 12, 30), 18.0)
            .close("MRNA", date(2026, 12, 30), 30.0),
    );
    let (player, rival) = (player().await?, player().await?);
    for (user, ticker) in [(&player, "VKTX"), (&player, "MRNA"), (&rival, "MRNA")] {
        app.post("/picks")
            .acting_as(user)
            .json(new_pick(ticker).await?)
            .await
            .assert_redirect_to("/");
    }
    let lottery = ConfidenceLevel::first_where(ConfidenceLevel::percent.eq(10))
        .await?
        .expect("a seeded level");
    let pick_of = async |user: &User, ticker: &str| -> laravel::Result<Pick> {
        let stock = Stock::first_where(Stock::ticker.eq(ticker)).await?.expect("a stock");
        Ok(Pick::query()
            .filter(Pick::user_id.eq(user.id))
            .filter(Pick::stock_id.eq(stock.id))
            .first()
            .await?
            .expect("a pick"))
    };
    let (vktx, mrna, rivals) = (
        pick_of(&player, "VKTX").await?,
        pick_of(&player, "MRNA").await?,
        pick_of(&rival, "MRNA").await?,
    );

    app.put(format!("/picks/{}", vktx.id))
        .acting_as(&player)
        .json(json!({ "confidence_level_id": lottery.id }))
        .await
        .assert_redirect_to("/");
    app.assert_database_has("picks", json!({ "id": vktx.id, "confidence_level_id": lottery.id }))
        .await;
    app.delete(format!("/picks/{}", rivals.id))
        .acting_as(&player)
        .await
        .assert_not_found();
    app.delete(format!("/picks/{}", vktx.id))
        .acting_as(&player)
        .await
        .assert_redirect_to("/");

    app.assert_database_has("stocks", json!({ "ticker": "MRNA" })).await;
    app.assert_database_missing("stocks", json!({ "ticker": "VKTX" })).await;

    app.travel_to("2027-01-04T14:29:00Z".parse::<Timestamp>()?);
    app.put(format!("/picks/{}", mrna.id))
        .acting_as(&player)
        .json(json!({ "confidence_level_id": lottery.id }))
        .await
        .assert_redirect_to("/");

    app.travel_to("2027-01-04T14:30:00Z".parse::<Timestamp>()?);
    app.put(format!("/picks/{}", mrna.id))
        .acting_as(&player)
        .json(json!({ "confidence_level_id": lottery.id }))
        .await
        .assert_invalid_messages(&[("pick", "sealed in stone")]);
    app.delete(format!("/picks/{}", mrna.id))
        .acting_as(&player)
        .await
        .assert_invalid_messages(&[("pick", "sealed in stone")]);
    app.assert_database_count("picks", 2).await;

    Ok(())
}

#[laravel::test]
async fn only_healthcare_stocks_may_be_picked(app: Application) -> laravel::Result<()> {
    app.travel_to(ENTRY_WEEK.parse::<Timestamp>()?);
    let _http = market(Market::new().close("AAPL", date(2026, 12, 31), 250.0));
    let user = player().await?;

    app.post("/picks")
        .acting_as(&user)
        .json(new_pick("AAPL").await?)
        .await
        .assert_invalid_messages(&[("ticker", "Electronic Computers")]);

    app.assert_database_count("stocks", 0).await;

    Ok(())
}

#[laravel::test]
async fn a_player_spamming_tickers_is_told_to_slow_down(app: Application) -> laravel::Result<()> {
    app.travel_to(ENTRY_WEEK.parse::<Timestamp>()?);
    let _http = market(
        Market::new()
            .close("AAPL", date(2026, 12, 31), 250.0)
            .close("VKTX", date(2026, 12, 31), 20.0),
    );
    let spammer = player().await?;

    for _ in 0..10 {
        app.post("/picks")
            .acting_as(&spammer)
            .json(new_pick("AAPL").await?)
            .await
            .assert_invalid_messages(&[("ticker", "Electronic Computers")]);
    }
    app.post("/picks")
        .acting_as(&spammer)
        .json(new_pick("VKTX").await?)
        .await
        .assert_invalid_messages(&[("ticker", "breather")]);
    app.post("/picks")
        .acting_as(&player().await?)
        .json(new_pick("VKTX").await?)
        .await
        .assert_valid(&["ticker"]);

    app.travel(2.minutes());
    app.post("/picks")
        .acting_as(&spammer)
        .json(new_pick("VKTX").await?)
        .await
        .assert_valid(&["ticker"]);

    Ok(())
}

#[laravel::test]
async fn players_get_three_picks_in_the_first_week(app: Application) -> laravel::Result<()> {
    app.travel_to(ENTRY_WEEK.parse::<Timestamp>()?);
    let _http = market(
        Market::new()
            .close("VKTX", date(2026, 12, 31), 20.0)
            .close("MRNA", date(2026, 12, 31), 30.0)
            .close("SRPT", date(2026, 12, 31), 40.0)
            .close("CRSP", date(2026, 12, 31), 50.0),
    );
    let user = player().await?;

    app.post("/picks")
        .acting_as(&user)
        .json(new_pick("VKTX").await?)
        .await
        .assert_valid(&["ticker"]);
    app.post("/picks")
        .acting_as(&user)
        .json(new_pick("vktx").await?)
        .await
        .assert_invalid_messages(&[("ticker", "already have a champion")]);
    for ticker in ["MRNA", "SRPT"] {
        app.post("/picks")
            .acting_as(&user)
            .json(new_pick(ticker).await?)
            .await
            .assert_valid(&["ticker"]);
    }
    app.post("/picks")
        .acting_as(&user)
        .json(new_pick("CRSP").await?)
        .await
        .assert_invalid_messages(&[("ticker", "all three")]);

    let latecomer = player().await?;
    app.travel_to("2027-01-10T05:00:00Z".parse::<Timestamp>()?);
    app.post("/picks")
        .acting_as(&latecomer)
        .json(new_pick("CRSP").await?)
        .await
        .assert_invalid_messages(&[("ticker", "closed")]);

    app.assert_database_count("picks", 3).await;

    Ok(())
}

#[laravel::test]
async fn a_premarket_double_awaits_the_auditor_before_it_counts(app: Application) -> laravel::Result<()> {
    let http = market(
        Market::new()
            .split_adjusted_close("VKTX", 10.0)
            .close("VKTX", date(2027, 1, 5), 15.0)
            .minute_high("VKTX", date(2027, 1, 5), 21.0),
    );
    let mut stock = picked_stock("VKTX", 10.0).await?;

    aura::record_day(date(2027, 1, 5)).await?;

    stock.refresh().await?;
    assert!(
        (stock.peak_gain - 1.1).abs() < 1e-9,
        "the premarket high counts, not the 15.00 close"
    );
    assert!((stock.latest_gain - 0.5).abs() < 1e-9);
    assert_eq!(stock.doubled_on, Some(date(2027, 1, 5)));
    assert!(!stock.double_confirmed);

    let standing = standing_of(&stock).await?;
    assert_eq!(
        standing.glory.map(|tier| tier.name).as_deref(),
        Some("One Catalyst Away")
    );
    http.assert_sent(|request| crier_said(request, "Royal Auditor"));

    let admin = User::factory().admin().create().await?;
    app.post(format!("/admin/stocks/{}/double-confirmation", stock.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    stock.refresh().await?;
    assert!(stock.double_confirmed);
    assert_eq!(
        standing_of(&stock).await?.score,
        1.0,
        "a confirmed +110% double scores the +100% cap"
    );
    http.assert_sent(|request| crier_said(request, "Bagdville Legend"));

    Ok(())
}

#[laravel::test]
async fn a_high_counts_only_where_50000_dollars_traded_at_or_above_it(_app: Application) -> laravel::Result<()> {
    let day = date(2027, 2, 1);
    let http = market(
        Market::new()
            .split_adjusted_close("ALT", 10.0)
            .close("ALT", day, 18.0)
            .minute("ALT", day, "14:31", 25.0, 19.0, 1_000.0, 20.0)
            .minute("ALT", day, "14:32", 21.0, 20.0, 3_000.0, 20.5)
            .trade("ALT", "2027-02-01T14:31:05Z", 25.0, 100.0)
            .trade("ALT", "2027-02-01T14:31:40Z", 19.5, 900.0)
            .trade("ALT", "2027-02-01T14:32:10Z", 21.0, 1_000.0)
            .trade("ALT", "2027-02-01T14:32:20Z", 30.0, 10_000.0)
            .trade("ALT", "2027-02-01T14:32:30Z", 20.4, 2_000.0),
    );
    let mut stock = picked_stock("ALT", 10.0).await?;

    aura::record_day(day).await?;

    // $2,500 at $25 and $21,000 at $21 fall short; $40,800 more at $20.40 passes $50,000. The $30 print is
    // above its minute's high, so Alpaca says it can't set a high.
    stock.refresh().await?;
    assert!(
        (stock.peak_gain - 1.04).abs() < 1e-9,
        "credited +104%, got {:+.1}%",
        stock.peak_gain * 100.0
    );
    assert_eq!(stock.doubled_on, Some(day));
    http.assert_sent(|request| request.url().contains("/v2/stocks/trades"));

    Ok(())
}

#[laravel::test]
async fn a_quiet_day_reads_no_trades(_app: Application) -> laravel::Result<()> {
    let day = date(2027, 2, 2);
    let http = market(
        Market::new()
            .split_adjusted_close("ALT", 10.0)
            .close("ALT", day, 11.0)
            .minute("ALT", day, "15:00", 12.0, 11.0, 50_000.0, 11.5),
    );
    let mut stock = picked_stock("ALT", 10.0).await?;

    aura::record_day(day).await?;

    stock.refresh().await?;
    assert!(
        (stock.peak_gain - 0.1).abs() < 1e-9,
        "a day below +40% keeps the bars' floor, got {}",
        stock.peak_gain
    );
    http.assert_not_sent(|request| request.url().contains("/v2/stocks/trades"));

    Ok(())
}

#[laravel::test]
async fn a_delisted_ticker_does_not_stop_the_others(_app: Application) -> laravel::Result<()> {
    let day = date(2027, 2, 3);
    let _http = market(
        Market::new()
            .split_adjusted_close("VKTX", 10.0)
            .close("VKTX", day, 12.0)
            .minute_high("VKTX", day, 13.0),
    );
    let mut stock = picked_stock("VKTX", 10.0).await?;
    picked_stock("GONEX", 5.0).await?;

    assert_eq!(aura::record_day(day).await?, 1);

    stock.refresh().await?;
    assert!((stock.latest_gain - 0.2).abs() < 1e-9);

    Ok(())
}

#[laravel::test]
async fn a_pick_that_never_rose_scores_its_best_day(_app: Application) -> laravel::Result<()> {
    let _http = market(
        Market::new()
            .split_adjusted_close("NVAX", 10.0)
            .close("NVAX", date(2027, 1, 5), 8.0)
            .minute_high("NVAX", date(2027, 1, 5), 9.0)
            .close("NVAX", date(2027, 1, 6), 6.0)
            .minute_high("NVAX", date(2027, 1, 6), 7.0),
    );
    let mut stock = picked_stock("NVAX", 10.0).await?;

    aura::record_day(date(2027, 1, 5)).await?;
    aura::record_day(date(2027, 1, 6)).await?;

    stock.refresh().await?;
    let score = standing_of(&stock).await?.score;
    assert!(
        (score + 0.1).abs() < 1e-9,
        "its best was $9, -10%, got {:+.1}%",
        score * 100.0
    );

    Ok(())
}

#[laravel::test]
async fn a_pick_counts_only_highs_after_it_was_entered(_app: Application) -> laravel::Result<()> {
    let _http = market(
        Market::new()
            .split_adjusted_close("VKTX", 10.0)
            .close("VKTX", date(2027, 1, 5), 17.0)
            .minute_high("VKTX", date(2027, 1, 5), 18.0)
            .close("VKTX", date(2027, 1, 6), 12.0)
            .minute_high("VKTX", date(2027, 1, 6), 13.0),
    );
    let stock = picked_stock("VKTX", 10.0).await?;
    let level = ConfidenceLevel::query().first().await?.expect("a seeded level");
    let latecomer = player().await?;
    let late = create!(Pick {
        user: &latecomer,
        stock: &stock,
        confidence_level: &level,
        character: Character::Male,
        entered_on: date(2027, 1, 5),
    })
    .await?;

    aura::record_day(date(2027, 1, 5)).await?;
    aura::record_day(date(2027, 1, 6)).await?;

    let stock = Stock::find_or_fail(stock.id).await?;
    let tiers = AuraTier::ranked().await?;
    let early = Pick::first_where(Pick::stock_id.eq(stock.id) & Pick::id.ne(late.id))
        .await?
        .expect("the early pick");
    let late = Pick::find_or_fail(late.id).await?;
    assert!(
        (aura::standing(&early, &stock, &tiers).score - 0.8).abs() < 1e-9,
        "the Jan 5 spike counts for a Dec 31 pick"
    );
    assert!(
        (aura::standing(&late, &stock, &tiers).score - 0.3).abs() < 1e-9,
        "a pick entered on Jan 5 counts from Jan 6"
    );

    Ok(())
}

#[laravel::test]
async fn a_60_percent_drawdown_from_the_high_kills_the_pick(_app: Application) -> laravel::Result<()> {
    let http = market(
        Market::new()
            .split_adjusted_close("SAVA", 10.0)
            .split_adjusted_close("CRSP", 10.0)
            .close("SAVA", date(2027, 1, 5), 17.0)
            .minute_high("SAVA", date(2027, 1, 5), 18.0)
            .close("SAVA", date(2027, 1, 6), 7.0)
            .minute_high("SAVA", date(2027, 1, 6), 9.0)
            .close("SAVA", date(2027, 1, 7), 20.0)
            .minute_high("SAVA", date(2027, 1, 7), 25.0)
            .close("CRSP", date(2027, 1, 5), 21.0)
            .minute_high("CRSP", date(2027, 1, 5), 21.0)
            .close("CRSP", date(2027, 1, 6), 7.0)
            .minute_high("CRSP", date(2027, 1, 6), 9.0),
    );
    let sava = picked_stock("SAVA", 10.0).await?;
    let crsp = picked_stock("CRSP", 10.0).await?;

    for day in [5, 6, 7] {
        aura::record_day(date(2027, 1, day)).await?;
    }

    // $7 is 61% below the $18 high, so the pick dies on Jan 6 and its later double never counts.
    let sava = Stock::find_or_fail(sava.id).await?;
    let fallen = Pick::first_where(Pick::stock_id.eq(sava.id)).await?.expect("a pick");
    assert_eq!(fallen.died_on, Some(date(2027, 1, 6)));
    assert_eq!(fallen.doubled_on, None);
    assert_eq!(standing_of(&sava).await?.score, 0.0);
    http.assert_sent(|request| crier_said(request, "has fallen"));

    // A pick that already doubled has been sold at the top, so a crash afterwards doesn't kill it.
    let survivor = Pick::first_where(Pick::stock_id.eq(crsp.id)).await?.expect("a pick");
    assert_eq!(survivor.died_on, None);
    assert_eq!(survivor.doubled_on, Some(date(2027, 1, 5)));

    Ok(())
}

#[laravel::test]
async fn capped_doubles_rank_by_who_doubled_first(app: Application) -> laravel::Result<()> {
    let _http = market(
        Market::new()
            .split_adjusted_close("VKTX", 10.0)
            .split_adjusted_close("CRSP", 10.0)
            .close("VKTX", date(2027, 1, 5), 11.0)
            .minute_high("VKTX", date(2027, 1, 5), 12.0)
            .close("VKTX", date(2027, 1, 6), 28.0)
            .minute_high("VKTX", date(2027, 1, 6), 30.0)
            .close("CRSP", date(2027, 1, 5), 20.0)
            .minute_high("CRSP", date(2027, 1, 5), 21.0)
            .close("CRSP", date(2027, 1, 6), 20.0)
            .minute_high("CRSP", date(2027, 1, 6), 20.5),
    );
    let moonshot = picked_stock("VKTX", 10.0).await?;
    let steady = picked_stock("CRSP", 10.0).await?;
    aura::record_day(date(2027, 1, 5)).await?;
    aura::record_day(date(2027, 1, 6)).await?;
    let admin = User::factory().admin().create().await?;
    for stock in [&moonshot, &steady] {
        app.post(format!("/admin/stocks/{}/double-confirmation", stock.id))
            .acting_as(&admin)
            .await
            .assert_redirect();
    }

    // +200% on Jan 6 and +110% on Jan 5 both score the +100% cap, so the earlier double ranks first.
    app.travel_to("2027-01-07T15:00:00Z".parse::<Timestamp>()?);
    let steady_player = Pick::query()
        .filter(Pick::stock_id.eq(steady.id))
        .with(Pick::user)
        .first()
        .await?
        .expect("a pick");
    app.get("/")
        .await
        .assert_inertia()
        .equals("leaderboard.0.name", steady_player.user.name.as_str())
        .equals("leaderboard.0.score", 1.0)
        .equals("leaderboard.1.score", 1.0);

    Ok(())
}

#[laravel::test]
async fn picks_stay_sealed_until_the_jan_4_close(app: Application) -> laravel::Result<()> {
    app.travel_to("2027-01-04T20:59:00Z".parse::<Timestamp>()?);
    let _http = market(
        Market::new()
            .close("VKTX", date(2026, 12, 31), 20.0)
            .close("MRNA", date(2026, 12, 31), 30.0),
    );
    let (early, rival) = (player().await?, player().await?);
    app.post("/picks")
        .acting_as(&early)
        .json(new_pick("VKTX").await?)
        .await
        .assert_valid(&["ticker"]);

    let page = app.get("/").acting_as(&rival).await;
    page.assert_dont_see("VKTX");
    page.assert_inertia()
        .equals("picks.0.ticker", "???")
        .equals("picks.0.sealed", true);
    app.get("/")
        .acting_as(&early)
        .await
        .assert_inertia()
        .equals("picks.0.ticker", "VKTX");

    app.travel_to("2027-01-04T21:00:00Z".parse::<Timestamp>()?);
    app.post("/picks")
        .acting_as(&rival)
        .json(new_pick("MRNA").await?)
        .await
        .assert_valid(&["ticker"]);

    app.get("/")
        .await
        .assert_inertia()
        .equals("picks.0.ticker", "VKTX")
        .equals("picks.0.late", false)
        .equals("picks.1.ticker", "MRNA")
        .equals("picks.1.late", true);

    Ok(())
}

#[laravel::test]
async fn a_reverse_split_is_not_a_double(app: Application) -> laravel::Result<()> {
    app.travel_to("2027-03-03T01:30:00Z".parse::<Timestamp>()?);
    let _http = market(
        Market::new()
            .split_adjusted_close("OCGN", 10.0)
            .close("OCGN", date(2027, 3, 2), 11.0)
            .minute_high("OCGN", date(2027, 3, 2), 12.0),
    );
    let mut stock = picked_stock("OCGN", 1.0).await?;

    aura::record_day(date(2027, 3, 2)).await?;

    stock.refresh().await?;
    assert!(
        (stock.peak_gain - 0.2).abs() < 1e-9,
        "a 1-for-10 split shouldn't read as +1100%"
    );
    assert!(stock.reverse_split);
    assert_eq!(stock.doubled_on, None);
    app.assert_database_count("stock_days", 1).await;

    Ok(())
}

#[laravel::test]
async fn shame_counts_the_lowest_close_and_glory_the_highest_trade(app: Application) -> laravel::Result<()> {
    let _http = market(
        Market::new()
            .split_adjusted_close("SAVA", 10.0)
            .close("SAVA", date(2027, 1, 5), 6.5)
            .minute_high("SAVA", date(2027, 1, 5), 14.0)
            .close("SAVA", date(2027, 1, 6), 9.0),
    );
    let mut stock = picked_stock("SAVA", 10.0).await?;

    aura::record_day(date(2027, 1, 5)).await?;
    aura::record_day(date(2027, 1, 6)).await?;

    stock.refresh().await?;
    let standing = standing_of(&stock).await?;
    assert_eq!(
        standing.glory.as_ref().map(|tier| tier.name.as_str()),
        Some("Green Candle Glow")
    );
    assert_eq!(
        standing.shame.as_ref().map(|tier| tier.name.as_str()),
        Some("Bag Holder")
    );
    assert!(
        (standing.score - 0.4).abs() < 1e-9,
        "the score is the peak, not the latest -10%"
    );
    assert!((stock.latest_gain + 0.1).abs() < 1e-9);
    app.assert_database_count("stock_days", 2).await;

    Ok(())
}

#[laravel::test]
async fn tiers_start_exactly_at_their_threshold(_app: Application) -> laravel::Result<()> {
    let tiers = AuraTier::ranked().await?;
    let glory = |gain| tiers.glory(gain).map(|tier| tier.name.clone());
    let shame = |gain| tiers.shame(gain).map(|tier| tier.name.clone());

    assert_eq!(glory(0.4).as_deref(), Some("Green Candle Glow"));
    assert_eq!(glory(0.3999), None);
    assert_eq!(glory(0.749).as_deref(), Some("Squeeze Whisperer"));
    assert_eq!(glory(3.0).as_deref(), Some("Bagdville Legend"));
    assert_eq!(shame(-0.2).as_deref(), Some("Paper Cut"));
    assert_eq!(shame(-0.1999), None);
    assert_eq!(shame(-0.95).as_deref(), Some("Delisting Ghost"));

    Ok(())
}

async fn player() -> laravel::Result<User> {
    User::factory().create().await
}

async fn new_pick(ticker: &str) -> laravel::Result<serde_json::Value> {
    let level = ConfidenceLevel::first_where(ConfidenceLevel::percent.eq(90))
        .await?
        .expect("a seeded level");

    Ok(json!({ "ticker": ticker, "confidence_level_id": level.id, "character": "hooded" }))
}

async fn picked_stock(ticker: &str, start_price: f64) -> laravel::Result<Stock> {
    let stock = create!(Stock {
        ticker: ticker,
        name: ticker,
        industry: "Pharmaceutical Preparations",
        start_price: start_price,
        latest_price: start_price,
    })
    .await?;
    let level = ConfidenceLevel::query().first().await?.expect("a seeded level");
    create!(Pick {
        user: &player().await?,
        stock: &stock,
        confidence_level: &level,
        character: Character::Female,
        entered_on: date(2026, 12, 31),
    })
    .await?;

    Ok(stock)
}

async fn standing_of(stock: &Stock) -> laravel::Result<aura::Standing> {
    let pick = Pick::first_where(Pick::stock_id.eq(stock.id)).await?.expect("a pick");

    Ok(aura::standing(&pick, stock, &AuraTier::ranked().await?))
}

fn crier_said(request: &Request, text: &str) -> bool {
    request.url().starts_with("https://discord.test/")
        && request.data()["content"]
            .as_str()
            .is_some_and(|content| content.contains(text))
}

/// Fake SEC filings and Alpaca bars for the tickers a test trades.
#[derive(Clone, Default)]
struct Market {
    closes: HashMap<(String, Date), f64>,
    adjusted_starts: HashMap<String, f64>,
    minutes: HashMap<(String, Date), Vec<serde_json::Value>>,
    trades: HashMap<String, Vec<serde_json::Value>>,
}

impl Market {
    fn new() -> Self {
        Self::default()
    }

    fn close(mut self, ticker: &str, date: Date, price: f64) -> Self {
        self.closes.insert((ticker.to_owned(), date), price);
        self
    }

    fn split_adjusted_close(mut self, ticker: &str, price: f64) -> Self {
        self.adjusted_starts.insert(ticker.to_owned(), price);
        self
    }

    /// A minute where a million shares traded at exactly this price, so the price counts without reading trades.
    fn minute_high(self, ticker: &str, date: Date, price: f64) -> Self {
        self.minute(ticker, date, "13:00", price, price, 1_000_000.0, price)
    }

    #[allow(clippy::too_many_arguments)]
    fn minute(mut self, ticker: &str, date: Date, utc: &str, high: f64, low: f64, shares: f64, average: f64) -> Self {
        let bar =
            json!({ "t": format!("{date}T{utc}:00Z"), "h": high, "l": low, "c": low, "v": shares, "vw": average });
        self.minutes.entry((ticker.to_owned(), date)).or_default().push(bar);
        self
    }

    fn trade(mut self, ticker: &str, time: &str, price: f64, shares: f64) -> Self {
        self.trades
            .entry(ticker.to_owned())
            .or_default()
            .push(json!({ "t": time, "p": price, "s": shares }));
        self
    }

    fn trades(&self, request: &Request) -> serde_json::Value {
        let query = url_query(request.url());
        let symbol = query["symbols"].as_str();
        let (start, end) = (query["start"].as_str(), query["end"].as_str());
        let trades: Vec<_> = self
            .trades
            .get(symbol)
            .into_iter()
            .flatten()
            .filter(|trade| trade["t"].as_str().is_some_and(|time| time >= start && time <= end))
            .cloned()
            .collect();

        json!({ "trades": { symbol: trades }, "next_page_token": null })
    }

    fn bars(&self, request: &Request) -> client::FakeHandler {
        let query: HashMap<String, String> = url_query(request.url());
        let symbols: Vec<&str> = query["symbols"].split(',').collect();
        if let Some(gone) = symbols.iter().find(|symbol| symbol.starts_with("GONE")) {
            return client::response()
                .status(400)
                .json(json!({ "message": format!("invalid symbol: {gone}") }))
                .into();
        }
        let day: Date = query["start"][..10].parse().expect("a date");
        let mut bars = serde_json::Map::new();

        for symbol in symbols {
            if query["timeframe"] == "1Min" {
                if let Some(minutes) = self.minutes.get(&(symbol.to_owned(), day)) {
                    bars.insert(symbol.to_owned(), json!(minutes));
                }
                continue;
            }
            let price = match query["adjustment"].as_str() {
                "split" => self.adjusted_starts.get(symbol).copied(),
                _ => self.closes.get(&(symbol.to_owned(), day)).copied(),
            };
            if let Some(price) = price {
                bars.insert(symbol.to_owned(), json!([{ "h": price, "c": price }]));
            }
        }

        json!({ "bars": bars, "next_page_token": null }).into()
    }
}

fn market(market: Market) -> client::HttpFake {
    client::fake()
        .with(
            "www.sec.gov/files/company_tickers_exchange.json",
            json!({
                "fields": ["cik", "name", "ticker", "exchange"],
                "data": [
                    [1, "Viking Therapeutics", "VKTX", "Nasdaq"],
                    [2, "Moderna", "MRNA", "Nasdaq"],
                    [3, "Sarepta Therapeutics", "SRPT", "Nasdaq"],
                    [4, "CRISPR Therapeutics", "CRSP", "Nasdaq"],
                    [320193, "Apple Inc.", "AAPL", "Nasdaq"],
                ],
            }),
        )
        .with(
            "data.sec.gov/submissions/CIK0000320193.json",
            json!({ "sic": "3571", "sicDescription": "Electronic Computers" }),
        )
        .with(
            "data.sec.gov/submissions/*",
            json!({ "sic": "2834", "sicDescription": "Pharmaceutical Preparations" }),
        )
        .with("data.alpaca.markets/v2/stocks/trades*", {
            let market = market.clone();
            move |request: &Request| market.trades(request)
        })
        .with("data.alpaca.markets/v2/stocks/bars*", move |request: &Request| {
            market.bars(request)
        })
        .with("discord.test/*", 204)
}

fn url_query(url: &str) -> HashMap<String, String> {
    let query = url.split_once('?').map_or("", |(_, query)| query);

    query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .map(|(key, value)| (key.to_owned(), percent_decode(value)))
        .collect()
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'%' if index + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[index + 1..index + 3]).unwrap_or("00");
                decoded.push(u8::from_str_radix(hex, 16).unwrap_or(b'?'));
                index += 3;
            }
            b'+' => {
                decoded.push(b' ');
                index += 1;
            }
            byte => {
                decoded.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8_lossy(&decoded).into_owned()
}
