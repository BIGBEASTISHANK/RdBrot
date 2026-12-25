use std::sync::Arc;
use std::time::Duration;

use serde_json::Value;
use serenity::builder::{
    CreateCommand, CreateCommandOption, CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter,
};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;
use songbird::input::{Compose, YoutubeDl};

use rdbrot::{Command, CommandFuture, LogError, THEME_COLOR};

use super::{
    EMBED_DIVIDER, EnqueueLazyTrack, FormatDuration, HttpClient, ReplyEmbed, ReplyError, TrackMeta,
    UserVoiceChannel,
};

struct SpotifyCollection {
    name: String,
    tracks: Vec<(String, Option<Duration>)>,
}

pub fn init() -> Command {
    Command {
        name: "Play",
        description: "Plays or queues a song or Spotify playlist",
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
            "Song name, URL, or Spotify track/playlist link",
        )
        .required(true)
        .max_length(300),
    )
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

fn ExtractSpotifyEmbedUrl(URL: &str) -> Option<String> {
    let PARSED = reqwest::Url::parse(URL).ok()?;
    let SEGMENTS: Vec<&str> = PARSED.path_segments()?.collect();
    if SEGMENTS.len() >= 2 && (SEGMENTS[0] == "playlist" || SEGMENTS[0] == "album") {
        let KIND = SEGMENTS[0];
        let ID = SEGMENTS[1];
        if !ID.is_empty() {
            return Some(format!("https://open.spotify.com/embed/{KIND}/{ID}"));
        }
    }
    None
}

async fn ResolveSpotifyCollection(URL: &str) -> Option<SpotifyCollection> {
    let EMBED_URL = ExtractSpotifyEmbedUrl(URL)?;
    let HTML = HttpClient().get(&EMBED_URL).send().await.ok()?.text().await.ok()?;

    let MARKER = "<script id=\"__NEXT_DATA__\" type=\"application/json\">";
    let START = HTML.find(MARKER)?;
    let REST = &HTML[START + MARKER.len()..];
    let END = REST.find("</script>")?;
    let JSON: Value = serde_json::from_str(&REST[..END]).ok()?;

    let ENTITY = &JSON["props"]["pageProps"]["state"]["data"]["entity"];
    let NAME = ENTITY["name"]
        .as_str()
        .unwrap_or("Spotify Playlist")
        .to_owned();

    let TRACK_LIST = ENTITY["trackList"].as_array()?;
    let mut tracks = Vec::new();
    for ITEM in TRACK_LIST {
        let Some(TITLE) = ITEM["title"].as_str().map(str::trim).filter(|S| !S.is_empty()) else {
            continue;
        };
        let ARTIST = ITEM["subtitle"].as_str().map(str::trim).unwrap_or("");
        let FULL_TITLE = if ARTIST.is_empty() {
            TITLE.to_owned()
        } else {
            format!("{TITLE} - {ARTIST}")
        };
        let DUR = ITEM["duration"].as_u64().map(Duration::from_millis);
        tracks.push((FULL_TITLE, DUR));
    }

    if tracks.is_empty() {
        return None;
    }

    Some(SpotifyCollection { name: NAME, tracks })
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

        if QUERY.contains("open.spotify.com/playlist/") || QUERY.contains("open.spotify.com/album/") {
            let Some(COLLECTION) = ResolveSpotifyCollection(QUERY).await else {
                ReplyError(
                    CTX,
                    INTERACTION,
                    "PLAY",
                    "Could not load tracks from that Spotify playlist/album.",
                )
                .await;
                return;
            };

            let COUNT = COLLECTION.tracks.len();
            let FIRST_TITLE = COLLECTION
                .tracks
                .first()
                .map(|(T, _)| T.clone())
                .unwrap_or_default();

            {
                let mut handler = HANDLER_LOCK.lock().await;
                for (TITLE, DUR) in COLLECTION.tracks {
                    let TARGET = format!("ytsearch1:{TITLE}");
                    let _ = EnqueueLazyTrack(
                        &mut handler,
                        GUILD_ID,
                        Arc::clone(&MANAGER),
                        TrackMeta {
                            title: TITLE,
                            url: Some(QUERY.to_owned()),
                            duration: DUR,
                            requester: INTERACTION.user.name.clone(),
                            stream_target: TARGET,
                        },
                    )
                    .await;
                }
            }

            let EMBED = CreateEmbed::new()
                .color(THEME_COLOR)
                .author(
                    CreateEmbedAuthor::new(&INTERACTION.user.name)
                        .icon_url(INTERACTION.user.face()),
                )
                .title("Playlist Queued")
                .url(QUERY)
                .description(format!("{EMBED_DIVIDER}\n**{}**", COLLECTION.name))
                .field("❯ Tracks Added", format!("**{COUNT}**"), true)
                .field("❯ First Track", FIRST_TITLE, true)
                .footer(CreateEmbedFooter::new(format!(
                    "Requested by {}",
                    INTERACTION.user.name
                )))
                .timestamp(Timestamp::now());

            ReplyEmbed(CTX, INTERACTION, "PLAY", EMBED).await;
            return;
        }

        let IS_SPOTIFY = QUERY.contains("open.spotify.com/");
        let mut searchQuery = None;

        if IS_SPOTIFY {
            if !QUERY.contains("open.spotify.com/track/") {
                ReplyError(
                    CTX,
                    INTERACTION,
                    "PLAY",
                    "Unsupported Spotify link. Pass a track, playlist, or album URL.",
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

        let QUEUE_POS = {
            let mut handler = HANDLER_LOCK.lock().await;
            EnqueueLazyTrack(
                &mut handler,
                GUILD_ID,
                Arc::clone(&MANAGER),
                TrackMeta {
                    title: TITLE.clone(),
                    url: SOURCE_URL.clone(),
                    duration: DURATION,
                    requester: INTERACTION.user.name.clone(),
                    stream_target: STREAM_TARGET,
                },
            )
            .await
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
