use serenity::builder::{CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter};
use serenity::model::application::CommandInteraction;
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;
use songbird::tracks::LoopState;

use rdbrot::{Command, CommandFuture, LogError, THEME_COLOR};

use super::{EMBED_DIVIDER, FormatDuration, IsQueueLooping, ReplyEmbed, ReplyError, TrackMeta};

pub fn init() -> Command {
    Command {
        name: "Now Playing",
        description: "Shows the currently playing track and its playback status",
        callname: "nowplaying",
        category: "Music",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: None,
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("NOWPLAYING", &format!("Failed to defer /nowplaying: {ERR:?}"));
            return;
        }

        let Some(GUILD_ID) = INTERACTION.guild_id else {
            ReplyError(CTX, INTERACTION, "NOWPLAYING", "This command can only be used in a server.").await;
            return;
        };

        let Some(MANAGER) = songbird::get(CTX).await else {
            ReplyError(CTX, INTERACTION, "NOWPLAYING", "Voice manager is not initialized.").await;
            return;
        };

        let Some(HANDLER_LOCK) = MANAGER.get(GUILD_ID) else {
            ReplyError(CTX, INTERACTION, "NOWPLAYING", "Nothing is playing right now.").await;
            return;
        };

        let CURRENT = {
            let HANDLER = HANDLER_LOCK.lock().await;
            HANDLER.queue().current()
        };

        let Some(TRACK) = CURRENT else {
            ReplyError(CTX, INTERACTION, "NOWPLAYING", "Nothing is playing right now.").await;
            return;
        };

        let META = TRACK.data::<TrackMeta>();
        let INFO = TRACK.get_info().await.ok();

        let POSITION = INFO
            .as_ref()
            .map(|I| FormatDuration(Some(I.position)))
            .unwrap_or_else(|| String::from("0:00"));
        let TOTAL = FormatDuration(META.duration);
        let VOLUME = INFO
            .as_ref()
            .map(|I| format!("{}%", (I.volume * 100.0).round() as i32))
            .unwrap_or_else(|| String::from("100%"));
        let LOOPING = if INFO.as_ref().map(|I| I.loops) == Some(LoopState::Infinite) {
            "Current Song"
        } else if IsQueueLooping(GUILD_ID) {
            "Entire Queue"
        } else {
            "Off"
        };

        let mut embed = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title("Now Playing")
            .description(format!("{EMBED_DIVIDER}\n**{}**", META.title))
            .field("❯ Progress", format!("{POSITION} / {TOTAL}"), true)
            .field("❯ Volume", VOLUME, true)
            .field("❯ Loop", LOOPING, true)
            .footer(CreateEmbedFooter::new(format!(
                "Requested by {}",
                META.requester
            )))
            .timestamp(Timestamp::now());

        if let Some(ref URL) = META.url {
            embed = embed.url(URL);
        }

        ReplyEmbed(CTX, INTERACTION, "NOWPLAYING", embed).await;
    })
}
