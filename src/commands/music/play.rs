use std::process::{Command as StdCommand, Stdio};
use std::sync::Arc;

use serde_json::Value;
use serenity::async_trait;
use serenity::builder::{
    CreateCommand, CreateCommandOption, CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter,
};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;
use songbird::events::{Event, EventContext, EventHandler as VoiceEventHandler, TrackEvent};
use songbird::input::{ChildContainer, Compose, YoutubeDl};
use songbird::tracks::Track;

use rdbrot::{Command, CommandFuture, LogError, THEME_COLOR};

use super::{
    EMBED_DIVIDER, FormatDuration, HttpClient, ReplyEmbed, ReplyError, TrackMeta, UserVoiceChannel,
};

pub fn init() -> Command {
    Command {
        name: "Play",
        description: "Plays or queues a song from a URL or search query",
        callname: "play",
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
            "Song name or URL (YouTube, SoundCloud, etc.)",
        )
        .required(true)
        .max_length(300),
    )
}

struct TrackErrorNotifier;

#[async_trait]
impl VoiceEventHandler for TrackErrorNotifier {
    async fn act(&self, CTX: &EventContext<'_>) -> Option<Event> {
        if let EventContext::Track(TRACK_LIST) = CTX {
            for (STATE, HANDLE) in *TRACK_LIST {
                LogError(
                    "TRACK",
                    &format!("Track {:?} encountered error: {:?}", HANDLE.uuid(), STATE.playing),
                );
            }
        }
        None
    }
}

async fn ResolveSpotifyTrack(URL: &str) -> Option<String> {
    let CLIENT = HttpClient();

    if let Ok(RESP) = CLIENT.get(URL).send().await {
        if let Ok(HTML) = RESP.text().await {
            if let Some(START) = HTML.find("<title>") {
                let REST = &HTML[START + 7..];
                if let Some(END) = REST.find("</title>") {
                    let RAW = REST[..END].trim().trim_end_matches("| Spotify").trim();
                    let CLEANED = RAW
                        .replace(" - Song, Lyrics, and Music Video by ", " ")
                        .replace(" - song and lyrics by ", " ")
                        .replace(" - song by ", " ");
                    if !CLEANED.is_empty() && CLEANED != "Spotify" {
                        return Some(CLEANED);
                    }
                }
            }
        }
    }

    let mut oembedUrl = reqwest::Url::parse("https://open.spotify.com/oembed").ok()?;
    oembedUrl.query_pairs_mut().append_pair("url", URL);
    let RESP = CLIENT.get(oembedUrl).send().await.ok()?;
    let JSON: Value = RESP.json().await.ok()?;
    JSON["title"]
        .as_str()
        .map(str::trim)
        .filter(|S| !S.is_empty())
        .map(str::to_owned)
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("PLAY", &format!("Failed to defer /play: {ERR:?}"));
            return;
        }

        let Some(GUILD_ID) = INTERACTION.guild_id else {
            ReplyError(CTX, INTERACTION, "PLAY", "This command can only be used in a server.").await;
            return;
        };

        let Some(QUERY) = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "query")
            .and_then(|OPT| OPT.value.as_str())
            .map(str::trim)
            .filter(|S| !S.is_empty())
        else {
            ReplyError(CTX, INTERACTION, "PLAY", "Please provide a song name or URL.").await;
            return;
        };

        let Some(CHANNEL_ID) = UserVoiceChannel(CTX, GUILD_ID, INTERACTION.user.id) else {
            ReplyError(CTX, INTERACTION, "PLAY", "You must be in a voice channel first.").await;
            return;
        };

        let Some(MANAGER) = songbird::get(CTX).await else {
            ReplyError(CTX, INTERACTION, "PLAY", "Voice manager is not initialized.").await;
            return;
        };

        let HANDLER_LOCK = match MANAGER.get(GUILD_ID) {
            Some(CALL) => CALL,
            None => match MANAGER.join(GUILD_ID, CHANNEL_ID).await {
                Ok(CALL) => CALL,
                Err(ERR) => {
                    LogError("PLAY", &format!("Failed to join voice channel: {ERR:?}"));
                    ReplyError(CTX, INTERACTION, "PLAY", "Failed to join your voice channel.").await;
                    return;
                }
            },
        };

        let IS_SPOTIFY = QUERY.contains("open.spotify.com/");
        let mut searchQuery = None;

        if IS_SPOTIFY {
            if !QUERY.contains("open.spotify.com/track/") {
                ReplyError(
                    CTX,
                    INTERACTION,
                    "PLAY",
                    "Only Spotify track links are supported (playlists and albums are not supported).",
                )
                .await;
                return;
            }
            match ResolveSpotifyTrack(QUERY).await {
                Some(RESOLVED) => searchQuery = Some(RESOLVED),
                None => {
                    ReplyError(
                        CTX,
                        INTERACTION,
                        "PLAY",
                        "Could not resolve that Spotify track. Try searching by song name.",
                    )
                    .await;
                    return;
                }
            }
        }

        let IS_URL = searchQuery.is_none()
            && (QUERY.starts_with("http://") || QUERY.starts_with("https://"));
        let mut src = if let Some(REF_QUERY) = searchQuery {
            YoutubeDl::new_search(HttpClient(), REF_QUERY)
        } else if IS_URL {
            YoutubeDl::new(HttpClient(), QUERY.to_owned())
        } else {
            YoutubeDl::new_search(HttpClient(), QUERY.to_owned())
        };

        let META = match src.aux_metadata().await {
            Ok(M) => Some(M),
            Err(ERR) => {
                LogError("PLAY", &format!("Failed to fetch metadata for {QUERY:?}: {ERR:?}"));
                ReplyError(
                    CTX,
                    INTERACTION,
                    "PLAY",
                    "Could not load audio for that track.",
                )
                .await;
                return;
            }
        };

        let TITLE = META
            .as_ref()
            .and_then(|M| M.title.clone())
            .unwrap_or_else(|| QUERY.to_owned());
        let SOURCE_URL = META.as_ref().and_then(|M| M.source_url.clone());
        let DURATION = META.as_ref().and_then(|M| M.duration);
        let THUMBNAIL = META.as_ref().and_then(|M| M.thumbnail.clone());

        let STREAM_TARGET = SOURCE_URL
            .clone()
            .unwrap_or_else(|| {
                if IS_URL {
                    QUERY.to_owned()
                } else {
                    format!("ytsearch1:{QUERY}")
                }
            });

        let CHILD = match StdCommand::new("yt-dlp")
            .args([
                "-f",
                "bestaudio",
                "--no-playlist",
                "--quiet",
                "--no-warnings",
                "-o",
                "-",
                &STREAM_TARGET,
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(C) => C,
            Err(ERR) => {
                LogError("PLAY", &format!("Failed to spawn yt-dlp: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "PLAY", "Failed to start audio stream.").await;
                return;
            }
        };

        let TRACK = Track::new_with_data(
            ChildContainer::from(CHILD).into(),
            Arc::new(TrackMeta {
                title: TITLE.clone(),
                url: SOURCE_URL.clone(),
                duration: DURATION,
                requester: INTERACTION.user.name.clone(),
            }),
        );

        let QUEUE_POS = {
            let mut handler = HANDLER_LOCK.lock().await;
            let HANDLE = handler.enqueue(TRACK).await;
            let _ = HANDLE.add_event(Event::Track(TrackEvent::Error), TrackErrorNotifier);
            handler.queue().len()
        };

        let STATUS = if QUEUE_POS <= 1 {
            "Now Playing"
        } else {
            "Added to Queue"
        };

        let mut embed = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title(STATUS)
            .description(format!("{EMBED_DIVIDER}\n**{TITLE}**"))
            .field("❯ Duration", FormatDuration(DURATION), true)
            .field("❯ Position", format!("#{QUEUE_POS}"), true)
            .footer(CreateEmbedFooter::new(format!(
                "Requested by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        if let Some(URL) = SOURCE_URL {
            embed = embed.url(URL);
        }
        if let Some(THUMB) = THUMBNAIL {
            embed = embed.thumbnail(THUMB);
        }

        ReplyEmbed(CTX, INTERACTION, "PLAY", embed).await;
    })
}
