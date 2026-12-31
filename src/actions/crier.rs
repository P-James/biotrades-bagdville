use laravel::http::client;
use serde_json::json;

use crate::config::services::Discord;

/// Posts the Town Crier's announcements to the community's Discord channel.
pub async fn announce(lines: &[String]) -> laravel::Result<()> {
    if lines.is_empty() {
        return Ok(());
    }

    let Some(webhook) = laravel::config().section::<Discord>().webhook_url.clone() else {
        for line in lines {
            tracing::info!(announcement = line.as_str(), "Town Crier has no webhook");
        }
        return Ok(());
    };

    let mut message = String::from("📯 **Hear ye, hear ye!**");
    for line in lines {
        if message.len() + line.len() > 1900 {
            post(&webhook, &message).await?;
            message = String::new();
        }
        message.push('\n');
        message.push_str(line);
    }

    post(&webhook, &message).await
}

async fn post(webhook: &str, content: &str) -> laravel::Result<()> {
    client::post(webhook)
        .json(json!({ "content": content, "allowed_mentions": { "parse": [] } }))
        .ensure_successful()
        .await?;

    Ok(())
}
