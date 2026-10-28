use serde_json::Value;
use serenity::builder::{
    CreateCommand, CreateCommandOption, CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter,
    EditInteractionResponse,
};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{BOT_VERSION, Command, CommandFuture, LogError, MakeEmbed, THEME_COLOR};

const EMBED_DIVIDER: &str = "────────────────────────────";

pub fn init() -> Command {
    Command {
        name: "Wiki",
        description: "Searches Wikipedia for a topic summary",
        callname: "wiki",
        category: "General",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: Some(RegisterSlash),
    }
}

fn RegisterSlash(CMD: CreateCommand) -> CreateCommand {
    CMD.add_option(
        CreateCommandOption::new(
            CommandOptionType::String,
            "query",
            "Topic to search on Wikipedia",
        )
        .required(true),
    )
}

async fn ReplyError(CTX: &Context, INTERACTION: &CommandInteraction, MSG: &str) {
    let EMBED = MakeEmbed(MSG).color(0xDC143C).timestamp(Timestamp::now());
    if let Err(ERR) = INTERACTION
        .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
        .await
    {
        LogError("WIKI", &format!("Error sending error response: {ERR:?}"));
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("WIKI", &format!("Failed to defer /wiki: {ERR:?}"));
            return;
        }

        let Some(QUERY) = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "query")
            .and_then(|OPT| OPT.value.as_str())
            .map(str::trim)
            .filter(|S| !S.is_empty())
        else {
            ReplyError(CTX, INTERACTION, "Provide a query to search.").await;
            return;
        };

        let mut url = match reqwest::Url::parse("https://en.wikipedia.org/api/rest_v1/page/summary/") {
            Ok(U) => U,
            Err(ERR) => {
                LogError("WIKI", &format!("Invalid base URL: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "An error occurred, try again.").await;
                return;
            }
        };

        if let Ok(mut segments) = url.path_segments_mut() {
            segments.pop_if_empty().push(QUERY);
        }

        let CLIENT = match reqwest::Client::builder()
            .user_agent(format!("RdBrot/{BOT_VERSION}"))
            .build()
        {
            Ok(C) => C,
            Err(ERR) => {
                LogError("WIKI", &format!("Failed to build HTTP client: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "An error occurred, try again.").await;
                return;
            }
        };

        let RESP = match CLIENT.get(url).send().await {
            Ok(R) => R,
            Err(ERR) => {
                LogError("WIKI", &format!("Wikipedia request failed: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "An error occurred, try again.").await;
                return;
            }
        };

        if !RESP.status().is_success() {
            ReplyError(CTX, INTERACTION, "Provide a valid query to search.").await;
            return;
        }

        let DATA: Value = match RESP.json().await {
            Ok(J) => J,
            Err(ERR) => {
                LogError("WIKI", &format!("Failed to parse Wikipedia JSON: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "An error occurred, try again.").await;
                return;
            }
        };

        let TITLE = DATA["title"].as_str().unwrap_or(QUERY);
        let EXTRACT = DATA["extract"]
            .as_str()
            .unwrap_or("No summary available.");
        let PAGE_URL = DATA["content_urls"]["desktop"]["page"].as_str();
        let THUMB_URL = DATA["thumbnail"]["source"].as_str();
        let IS_DISAMBIG = DATA["type"].as_str() == Some("disambiguation");

        let DESCRIPTION = if IS_DISAMBIG {
            if let Some(LINK) = PAGE_URL {
                format!("{EMBED_DIVIDER}\n{EXTRACT}\n\n[View disambiguation page]({LINK})")
            } else {
                format!("{EMBED_DIVIDER}\n{EXTRACT}")
            }
        } else {
            format!("{EMBED_DIVIDER}\n{EXTRACT}")
        };

        let mut embed = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new("Wikipedia")
                    .icon_url("https://en.wikipedia.org/static/images/icons/wikipedia.png"),
            )
            .title(TITLE)
            .description(DESCRIPTION)
            .footer(CreateEmbedFooter::new(format!(
                "Requested by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        if let Some(LINK) = PAGE_URL {
            embed = embed.url(LINK);
        }
        if let Some(THUMB) = THUMB_URL {
            embed = embed.thumbnail(THUMB);
        }

        if let Err(ERR) = INTERACTION
            .edit_response(&CTX.http, EditInteractionResponse::new().embed(embed))
            .await
        {
            LogError("WIKI", &format!("Error responding to /wiki: {ERR:?}"));
        }
    })
}
