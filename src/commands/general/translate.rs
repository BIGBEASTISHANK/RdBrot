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
        name: "Translate",
        description: "Translates text into another language",
        callname: "translate",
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
            "to",
            "Target language code (e.g. es, fr, de, hi, ja)",
        )
        .required(true)
        .max_length(10),
    )
    .add_option(
        CreateCommandOption::new(CommandOptionType::String, "text", "Text to translate")
            .required(true)
            .max_length(500),
    )
    .add_option(
        CreateCommandOption::new(
            CommandOptionType::String,
            "from",
            "Source language code (default: en)",
        )
        .required(false)
        .max_length(10),
    )
}

async fn ReplyError(CTX: &Context, INTERACTION: &CommandInteraction, MSG: &str) {
    let EMBED = MakeEmbed(MSG).color(0xDC143C).timestamp(Timestamp::now());
    if let Err(ERR) = INTERACTION
        .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
        .await
    {
        LogError("TRANSLATE", &format!("Error sending error response: {ERR:?}"));
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("TRANSLATE", &format!("Failed to defer /translate: {ERR:?}"));
            return;
        }

        let TO = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "to")
            .and_then(|OPT| OPT.value.as_str())
            .map(str::trim)
            .unwrap_or("en");

        let TEXT = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "text")
            .and_then(|OPT| OPT.value.as_str())
            .map(str::trim)
            .unwrap_or("");

        let FROM = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "from")
            .and_then(|OPT| OPT.value.as_str())
            .map(str::trim)
            .filter(|S| !S.is_empty())
            .unwrap_or("en");

        if TEXT.is_empty() {
            ReplyError(CTX, INTERACTION, "Please provide text to translate.").await;
            return;
        }

        let mut url = match reqwest::Url::parse("https://api.mymemory.translated.net/get") {
            Ok(U) => U,
            Err(_) => {
                ReplyError(CTX, INTERACTION, "An error occurred.").await;
                return;
            }
        };
        url.query_pairs_mut()
            .append_pair("q", TEXT)
            .append_pair("langpair", &format!("{FROM}|{TO}"));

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

        let DATA: Value = match CLIENT.get(url).send().await {
            Ok(R) => match R.json().await {
                Ok(J) => J,
                Err(ERR) => {
                    LogError("TRANSLATE", &format!("Failed to parse JSON: {ERR:?}"));
                    ReplyError(CTX, INTERACTION, "Could not parse translation response.").await;
                    return;
                }
            },
            Err(ERR) => {
                LogError("TRANSLATE", &format!("Request failed: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "Could not reach translation service.").await;
                return;
            }
        };

        let Some(TRANSLATED) = DATA["responseData"]["translatedText"]
            .as_str()
            .map(str::trim)
            .filter(|S| !S.is_empty())
        else {
            ReplyError(CTX, INTERACTION, "Could not translate that text.").await;
            return;
        };

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title(format!("Translator ({FROM} -> {TO})"))
            .description(EMBED_DIVIDER)
            .field("❯ Original", TEXT, false)
            .field("❯ Translated", TRANSLATED, false)
            .footer(CreateEmbedFooter::new(format!(
                "Requested by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        if let Err(ERR) = INTERACTION
            .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
            .await
        {
            LogError("TRANSLATE", &format!("Error responding to /translate: {ERR:?}"));
        }
    })
}
