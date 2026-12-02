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
        name: "Pokemon",
        description: "Shows stats and sprite for a Pokemon",
        callname: "pokemon",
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
            "name",
            "Pokemon name or Pokedex ID (e.g. pikachu)",
        )
        .required(true)
        .max_length(50),
    )
}

async fn ReplyError(CTX: &Context, INTERACTION: &CommandInteraction, MSG: &str) {
    let EMBED = MakeEmbed(MSG).color(0xDC143C).timestamp(Timestamp::now());
    if let Err(ERR) = INTERACTION
        .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
        .await
    {
        LogError("POKEMON", &format!("Error sending error response: {ERR:?}"));
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("POKEMON", &format!("Failed to defer /pokemon: {ERR:?}"));
            return;
        }

        let Some(QUERY) = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "name")
            .and_then(|OPT| OPT.value.as_str())
            .map(|S| S.trim().to_ascii_lowercase())
            .filter(|S| !S.is_empty())
        else {
            ReplyError(CTX, INTERACTION, "Please provide a Pokemon name or ID.").await;
            return;
        };

        let mut url = match reqwest::Url::parse("https://pokeapi.co/api/v2/pokemon/") {
            Ok(U) => U,
            Err(_) => {
                ReplyError(CTX, INTERACTION, "An error occurred.").await;
                return;
            }
        };
        if let Ok(mut segments) = url.path_segments_mut() {
            segments.pop_if_empty().push(&QUERY);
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

        let RESP = match CLIENT.get(url).send().await {
            Ok(R) => R,
            Err(ERR) => {
                LogError("POKEMON", &format!("Request failed: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "Could not reach PokeAPI.").await;
                return;
            }
        };

        if !RESP.status().is_success() {
            ReplyError(CTX, INTERACTION, &format!("Pokemon `{QUERY}` not found.")).await;
            return;
        }

        let DATA: Value = match RESP.json().await {
            Ok(J) => J,
            Err(ERR) => {
                LogError("POKEMON", &format!("Failed to parse JSON: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "Could not parse Pokemon data.").await;
                return;
            }
        };

        let NAME = DATA["name"].as_str().unwrap_or(&QUERY).to_ascii_uppercase();
        let ID = DATA["id"].as_u64().unwrap_or(0);
        let HEIGHT = DATA["height"].as_f64().unwrap_or(0.0) / 10.0;
        let WEIGHT = DATA["weight"].as_f64().unwrap_or(0.0) / 10.0;
        let TYPES = DATA["types"]
            .as_array()
            .map(|ARR| {
                ARR.iter()
                    .filter_map(|T| T["type"]["name"].as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_else(|| String::from("Unknown"));
        let SPRITE = DATA["sprites"]["front_default"].as_str();

        let mut embed = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title(format!("#{ID} {NAME}"))
            .description(EMBED_DIVIDER)
            .field("❯ Type(s)", TYPES, true)
            .field("❯ Height", format!("{HEIGHT:.1} m"), true)
            .field("❯ Weight", format!("{WEIGHT:.1} kg"), true)
            .footer(CreateEmbedFooter::new(format!(
                "Requested by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        if let Some(IMG) = SPRITE {
            embed = embed.thumbnail(IMG);
        }

        if let Err(ERR) = INTERACTION
            .edit_response(&CTX.http, EditInteractionResponse::new().embed(embed))
            .await
        {
            LogError("POKEMON", &format!("Error responding to /pokemon: {ERR:?}"));
        }
    })
}
