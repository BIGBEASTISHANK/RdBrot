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

        let IS_URL = QUERY.starts_with("http://") || QUERY.starts_with("https://");
        let mut src = if IS_URL {
            YoutubeDl::new(HttpClient(), QUERY.to_owned())
        } else {
            YoutubeDl::new_search(HttpClient(), QUERY.to_owned())
        };

        let META = match src.aux_metadata().await {
            Ok(M) => Some(M),
            Err(ERR) => {
                LogError("PLAY", &format!("Failed to fetch metadata for {QUERY:?}: {ERR:?}"));
                None
            }
        };

        let TITLE = META
            .as_ref()
            .and_then(|M| M.title.clone())
            .unwrap_or_else(|| QUERY.to_owned());
        let SOURCE_URL = META.as_ref().and_then(|M| M.source_url.clone());
        let DURATION = META.as_ref().and_then(|M| M.duration);
        let THUMBNAIL = META.as_ref().and_then(|M| M.thumbnail.clone());

        let (QUEUE_POS, HANDLE) = {
            let mut handler = HANDLER_LOCK.lock().await;
            let HANDLE = handler.enqueue_input(src.into()).await;
            let LEN = handler.queue().len();
            (LEN, HANDLE)
        };

        {
            let mut data = HANDLE.typemap().write().await;
            data.insert::<TrackMeta>(TrackMeta {
                title: TITLE.clone(),
                url: SOURCE_URL.clone(),
                duration: DURATION,
                requester: INTERACTION.user.name.clone(),
            });
        }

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
