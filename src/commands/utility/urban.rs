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
        name: "Urban",
        description: "Looks up a term on Urban Dictionary",
        callname: "urban",
        category: "Utility",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: Some(RegisterSlash),
    }
}

fn RegisterSlash(CMD: CreateCommand) -> CreateCommand {
    CMD.add_option(
        CreateCommandOption::new(
            CommandOptionType::String,
            "term",
            "Word or phrase to look up",
        )
        .required(true)
        .max_length(100),
    )
}

async fn ReplyError(CTX: &Context, INTERACTION: &CommandInteraction, MSG: &str) {
    let EMBED = MakeEmbed(MSG).color(0xDC143C).timestamp(Timestamp::now());
    if let Err(ERR) = INTERACTION
        .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
        .await
    {
        LogError("URBAN", &format!("Error sending error response: {ERR:?}"));
    }
}

fn CleanBrackets(RAW: &str, MAX: usize) -> String {
    let mut s = RAW.replace('[', "").replace(']', "");
    if s.len() > MAX {
        s.truncate(MAX);
        s.push_str("...");
    }
    s
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("URBAN", &format!("Failed to defer /urban: {ERR:?}"));
            return;
        }

        let Some(TERM) = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "term")
            .and_then(|OPT| OPT.value.as_str())
            .map(str::trim)
            .filter(|S| !S.is_empty())
        else {
            ReplyError(CTX, INTERACTION, "Please provide a term to search.").await;
            return;
        };

        let mut url = match reqwest::Url::parse("https://api.urbandictionary.com/v0/define") {
            Ok(U) => U,
            Err(_) => {
                ReplyError(CTX, INTERACTION, "An error occurred.").await;
                return;
            }
        };
        url.query_pairs_mut().append_pair("term", TERM);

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
                    LogError("URBAN", &format!("Failed to parse JSON: {ERR:?}"));
                    ReplyError(CTX, INTERACTION, "Could not parse Urban Dictionary response.").await;
                    return;
                }
            },
            Err(ERR) => {
                LogError("URBAN", &format!("Request failed: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "Could not reach Urban Dictionary.").await;
                return;
            }
        };

        let Some(ENTRY) = DATA["list"].as_array().and_then(|ARR| ARR.first()) else {
            ReplyError(CTX, INTERACTION, &format!("No results found for `{TERM}`.")).await;
            return;
        };

        let WORD = ENTRY["word"].as_str().unwrap_or(TERM);
        let DEFINITION = CleanBrackets(ENTRY["definition"].as_str().unwrap_or("No definition"), 900);
        let EXAMPLE = CleanBrackets(ENTRY["example"].as_str().unwrap_or("None"), 900);
        let THUMBS_UP = ENTRY["thumbs_up"].as_u64().unwrap_or(0);
        let THUMBS_DOWN = ENTRY["thumbs_down"].as_u64().unwrap_or(0);
        let PERMALINK = ENTRY["permalink"].as_str();

        let mut embed = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(CreateEmbedAuthor::new("Urban Dictionary"))
            .title(WORD)
            .description(format!("{EMBED_DIVIDER}\n{DEFINITION}"))
            .field("❯ Example", EXAMPLE, false)
            .field("❯ Rating", format!("👍 {THUMBS_UP} | 👎 {THUMBS_DOWN}"), true)
            .footer(CreateEmbedFooter::new(format!(
                "Requested by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        if let Some(LINK) = PERMALINK {
            embed = embed.url(LINK);
        }

        if let Err(ERR) = INTERACTION
            .edit_response(&CTX.http, EditInteractionResponse::new().embed(embed))
            .await
        {
            LogError("URBAN", &format!("Error responding to /urban: {ERR:?}"));
        }
    })
}
