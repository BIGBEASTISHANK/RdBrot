use serde_json::Value;
use serenity::builder::{
    CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter, EditInteractionResponse,
};
use serenity::model::application::CommandInteraction;
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{BOT_VERSION, Command, CommandFuture, LogError, MakeEmbed, THEME_COLOR};

const EMBED_DIVIDER: &str = "────────────────────────────";

pub fn init() -> Command {
    Command {
        name: "Meme",
        description: "Fetches a random meme from Reddit",
        callname: "meme",
        category: "Fun",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: None,
    }
}

async fn ReplyError(CTX: &Context, INTERACTION: &CommandInteraction, MSG: &str) {
    let EMBED = MakeEmbed(MSG).color(0xDC143C).timestamp(Timestamp::now());
    if let Err(ERR) = INTERACTION
        .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
        .await
    {
        LogError("MEME", &format!("Error sending error response: {ERR:?}"));
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("MEME", &format!("Failed to defer /meme: {ERR:?}"));
            return;
        }

        let CLIENT = match reqwest::Client::builder()
            .user_agent(format!("RdBrot/{BOT_VERSION}"))
            .build()
        {
            Ok(C) => C,
            Err(_) => {
                ReplyError(CTX, INTERACTION, "Failed to build HTTP client.").await;
                return;
            }
        };

        let DATA: Value = match CLIENT.get("https://meme-api.com/gimme").send().await {
            Ok(R) => match R.json().await {
                Ok(J) => J,
                Err(ERR) => {
                    LogError("MEME", &format!("Failed to parse meme JSON: {ERR:?}"));
                    ReplyError(CTX, INTERACTION, "Could not parse meme response.").await;
                    return;
                }
            },
            Err(ERR) => {
                LogError("MEME", &format!("Meme request failed: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "Could not fetch a meme right now.").await;
                return;
            }
        };

        let TITLE = DATA["title"].as_str().unwrap_or("Random Meme");
        let SUBREDDIT = DATA["subreddit"].as_str().unwrap_or("memes");
        let POST_URL = DATA["postLink"].as_str();
        let IMAGE_URL = DATA["url"].as_str();
        let UPS = DATA["ups"].as_u64().unwrap_or(0);

        let mut embed = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(CreateEmbedAuthor::new(format!("r/{SUBREDDIT}")))
            .title(TITLE)
            .description(EMBED_DIVIDER)
            .footer(CreateEmbedFooter::new(format!("👍 {UPS}")))
            .timestamp(Timestamp::now());

        if let Some(LINK) = POST_URL {
            embed = embed.url(LINK);
        }
        if let Some(IMG) = IMAGE_URL {
            embed = embed.image(IMG);
        }

        if let Err(ERR) = INTERACTION
            .edit_response(&CTX.http, EditInteractionResponse::new().embed(embed))
            .await
        {
            LogError("MEME", &format!("Error responding to /meme: {ERR:?}"));
        }
    })
}
