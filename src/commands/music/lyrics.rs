use serde_json::Value;
use serenity::builder::{
    CreateCommand, CreateCommandOption, CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter,
};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{BOT_VERSION, Command, CommandFuture, LogError, THEME_COLOR};

use super::{EMBED_DIVIDER, ReplyEmbed, ReplyError, TrackMeta};

pub fn init() -> Command {
    Command {
        name: "Lyrics",
        description: "Fetches lyrics for a song or the currently playing track",
        callname: "lyrics",
        category: "Music",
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
            "Song name (defaults to currently playing track)",
        )
        .required(false)
        .max_length(200),
    )
}

fn TruncateLyrics(TEXT: &str, MAX_CHARS: usize) -> String {
    if TEXT.chars().count() <= MAX_CHARS {
        return TEXT.to_owned();
    }
    let mut out: String = TEXT.chars().take(MAX_CHARS).collect();
    out.push_str("\n...");
    out
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("LYRICS", &format!("Failed to defer /lyrics: {ERR:?}"));
            return;
        }

        let ARG_QUERY = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "query")
            .and_then(|OPT| OPT.value.as_str())
            .map(str::trim)
            .filter(|S| !S.is_empty())
            .map(str::to_owned);

        let QUERY = match ARG_QUERY {
            Some(Q) => Q,
            None => {
                let mut currentTitle = None;
                if let Some(GUILD_ID) = INTERACTION.guild_id {
                    if let Some(MANAGER) = songbird::get(CTX).await {
                        if let Some(HANDLER_LOCK) = MANAGER.get(GUILD_ID) {
                            let CURRENT = {
                                let HANDLER = HANDLER_LOCK.lock().await;
                                HANDLER.queue().current()
                            };
                            if let Some(TRACK) = CURRENT {
                                currentTitle = Some(TRACK.data::<TrackMeta>().title.clone());
                            }
                        }
                    }
                }
                match currentTitle {
                    Some(T) => T,
                    None => {
                        ReplyError(
                            CTX,
                            INTERACTION,
                            "LYRICS",
                            "Please provide a song name or play a track first.",
                        )
                        .await;
                        return;
                    }
                }
            }
        };

        let mut url = match reqwest::Url::parse("https://lrclib.net/api/search") {
            Ok(U) => U,
            Err(_) => {
                ReplyError(CTX, INTERACTION, "LYRICS", "An error occurred.").await;
                return;
            }
        };
        url.query_pairs_mut().append_pair("q", &QUERY);

        let CLIENT = match reqwest::Client::builder()
            .user_agent(format!("RdBrot/{BOT_VERSION}"))
            .build()
        {
            Ok(C) => C,
            Err(_) => {
                ReplyError(CTX, INTERACTION, "LYRICS", "Failed to build HTTP client.").await;
                return;
            }
        };

        let DATA: Value = match CLIENT.get(url).send().await {
            Ok(R) => match R.json().await {
                Ok(J) => J,
                Err(ERR) => {
                    LogError("LYRICS", &format!("Failed to parse JSON: {ERR:?}"));
                    ReplyError(CTX, INTERACTION, "LYRICS", "Could not parse lyrics response.").await;
                    return;
                }
            },
            Err(ERR) => {
                LogError("LYRICS", &format!("Request failed: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "LYRICS", "Could not reach lyrics service.").await;
                return;
            }
        };

        let Some(ENTRY) = DATA.as_array().and_then(|ARR| {
            ARR.iter().find(|ITEM| {
                ITEM["plainLyrics"]
                    .as_str()
                    .is_some_and(|L| !L.trim().is_empty())
            })
        }) else {
            ReplyError(
                CTX,
                INTERACTION,
                "LYRICS",
                &format!("No lyrics found for `{QUERY}`."),
            )
            .await;
            return;
        };

        let TRACK_NAME = ENTRY["trackName"].as_str().unwrap_or(&QUERY);
        let ARTIST_NAME = ENTRY["artistName"].as_str().unwrap_or("Unknown Artist");
        let RAW_LYRICS = ENTRY["plainLyrics"].as_str().unwrap_or("").trim();
        let LYRICS = TruncateLyrics(RAW_LYRICS, 3800);

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title(format!("{TRACK_NAME} - {ARTIST_NAME}"))
            .description(format!("{EMBED_DIVIDER}\n{LYRICS}"))
            .footer(CreateEmbedFooter::new(format!(
                "Requested by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        ReplyEmbed(CTX, INTERACTION, "LYRICS", EMBED).await;
    })
}
