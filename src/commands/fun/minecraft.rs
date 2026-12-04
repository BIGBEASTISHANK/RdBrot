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
        name: "Minecraft",
        description: "Checks the status of a Minecraft server",
        callname: "minecraft",
        category: "Fun",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: Some(RegisterSlash),
    }
}

fn RegisterSlash(CMD: CreateCommand) -> CreateCommand {
    CMD.add_option(
        CreateCommandOption::new(
            CommandOptionType::String,
            "server",
            "Minecraft server IP or domain (e.g. mc.hypixel.net)",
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
        LogError("MINECRAFT", &format!("Error sending error response: {ERR:?}"));
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("MINECRAFT", &format!("Failed to defer /minecraft: {ERR:?}"));
            return;
        }

        let Some(SERVER) = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "server")
            .and_then(|OPT| OPT.value.as_str())
            .map(str::trim)
            .filter(|S| !S.is_empty())
        else {
            ReplyError(CTX, INTERACTION, "Please provide a Minecraft server address.").await;
            return;
        };

        let mut url = match reqwest::Url::parse("https://api.mcsrvstat.us/2/") {
            Ok(U) => U,
            Err(_) => {
                ReplyError(CTX, INTERACTION, "An error occurred.").await;
                return;
            }
        };
        if let Ok(mut segments) = url.path_segments_mut() {
            segments.pop_if_empty().push(SERVER);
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

        let DATA: Value = match CLIENT.get(url).send().await {
            Ok(R) => match R.json().await {
                Ok(J) => J,
                Err(ERR) => {
                    LogError("MINECRAFT", &format!("Failed to parse JSON: {ERR:?}"));
                    ReplyError(CTX, INTERACTION, "Could not parse server status.").await;
                    return;
                }
            },
            Err(ERR) => {
                LogError("MINECRAFT", &format!("Request failed: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "Could not reach Minecraft status API.").await;
                return;
            }
        };

        let ONLINE = DATA["online"].as_bool().unwrap_or(false);
        if !ONLINE {
            ReplyError(CTX, INTERACTION, &format!("Server `{SERVER}` is offline or unreachable.")).await;
            return;
        }

        let PLAYERS_ON = DATA["players"]["online"].as_u64().unwrap_or(0);
        let PLAYERS_MAX = DATA["players"]["max"].as_u64().unwrap_or(0);
        let VERSION = DATA["version"].as_str().unwrap_or("Unknown");
        let HOST = DATA["hostname"].as_str().unwrap_or(SERVER);

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title(format!("Minecraft: {HOST}"))
            .description(EMBED_DIVIDER)
            .field("❯ Status", "🟢 Online", true)
            .field("❯ Players", format!("{PLAYERS_ON} / {PLAYERS_MAX}"), true)
            .field("❯ Version", VERSION, true)
            .footer(CreateEmbedFooter::new(format!(
                "Requested by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        if let Err(ERR) = INTERACTION
            .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
            .await
        {
            LogError("MINECRAFT", &format!("Error responding to /minecraft: {ERR:?}"));
        }
    })
}
