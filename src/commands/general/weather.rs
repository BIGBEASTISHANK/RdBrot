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
        name: "Weather",
        description: "Shows current weather for a city or location",
        callname: "weather",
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
            "location",
            "City or location name",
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
        LogError("WEATHER", &format!("Error sending error response: {ERR:?}"));
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("WEATHER", &format!("Failed to defer /weather: {ERR:?}"));
            return;
        }

        let Some(LOCATION) = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "location")
            .and_then(|OPT| OPT.value.as_str())
            .map(str::trim)
            .filter(|S| !S.is_empty())
        else {
            ReplyError(CTX, INTERACTION, "Please provide a location.").await;
            return;
        };

        let mut url = match reqwest::Url::parse("https://wttr.in/") {
            Ok(U) => U,
            Err(ERR) => {
                LogError("WEATHER", &format!("Invalid base URL: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "An error occurred, try again.").await;
                return;
            }
        };

        if let Ok(mut segments) = url.path_segments_mut() {
            segments.pop_if_empty().push(LOCATION);
        }
        url.set_query(Some("format=j1"));

        let CLIENT = match reqwest::Client::builder()
            .user_agent(format!("RdBrot/{BOT_VERSION}"))
            .build()
        {
            Ok(C) => C,
            Err(ERR) => {
                LogError("WEATHER", &format!("Failed to build HTTP client: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "An error occurred, try again.").await;
                return;
            }
        };

        let RESP = match CLIENT.get(url).send().await {
            Ok(R) => R,
            Err(ERR) => {
                LogError("WEATHER", &format!("Weather request failed: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "Could not fetch weather right now.").await;
                return;
            }
        };

        if !RESP.status().is_success() {
            ReplyError(CTX, INTERACTION, "Location not found. Try another query.").await;
            return;
        }

        let DATA: Value = match RESP.json().await {
            Ok(J) => J,
            Err(ERR) => {
                LogError("WEATHER", &format!("Failed to parse weather JSON: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "Could not parse weather data.").await;
                return;
            }
        };

        let CURRENT = &DATA["current_condition"][0];
        let AREA = &DATA["nearest_area"][0];

        let CITY = AREA["areaName"][0]["value"].as_str().unwrap_or(LOCATION);
        let COUNTRY = AREA["country"][0]["value"].as_str().unwrap_or("");
        let TITLE = if COUNTRY.is_empty() {
            format!("Weather in {CITY}")
        } else {
            format!("Weather in {CITY}, {COUNTRY}")
        };

        let DESC = CURRENT["weatherDesc"][0]["value"]
            .as_str()
            .unwrap_or("Unknown");
        let TEMP_C = CURRENT["temp_C"].as_str().unwrap_or("?");
        let FEELS_C = CURRENT["FeelsLikeC"].as_str().unwrap_or("?");
        let HUMIDITY = CURRENT["humidity"].as_str().unwrap_or("?");
        let WIND_KM = CURRENT["windspeedKmph"].as_str().unwrap_or("?");

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title(TITLE)
            .description(EMBED_DIVIDER)
            .field("❯ Condition", DESC, true)
            .field("❯ Temperature", format!("{TEMP_C}°C"), true)
            .field("❯ Feels Like", format!("{FEELS_C}°C"), true)
            .field("❯ Humidity", format!("{HUMIDITY}%"), true)
            .field("❯ Wind", format!("{WIND_KM} km/h"), true)
            .footer(CreateEmbedFooter::new(format!(
                "Requested by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        if let Err(ERR) = INTERACTION
            .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
            .await
        {
            LogError("WEATHER", &format!("Error responding to /weather: {ERR:?}"));
        }
    })
}
