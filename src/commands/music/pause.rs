use serenity::model::application::CommandInteraction;
use serenity::model::permissions::Permissions;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError};

use super::{MusicEmbed, ReplyEmbed, ReplyError};

pub fn init() -> Command {
    Command {
        name: "Pause",
        description: "Pauses the currently playing track",
        callname: "pause",
        category: "Music",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: None,
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("PAUSE", &format!("Failed to defer /pause: {ERR:?}"));
            return;
        }

        let Some(GUILD_ID) = INTERACTION.guild_id else {
            ReplyError(CTX, INTERACTION, "PAUSE", "This command can only be used in a server.").await;
            return;
        };

        let Some(MANAGER) = songbird::get(CTX).await else {
            ReplyError(CTX, INTERACTION, "PAUSE", "Voice manager is not initialized.").await;
            return;
        };

        let Some(HANDLER_LOCK) = MANAGER.get(GUILD_ID) else {
            ReplyError(CTX, INTERACTION, "PAUSE", "I am not playing anything right now.").await;
            return;
        };

        {
            let HANDLER = HANDLER_LOCK.lock().await;
            if HANDLER.queue().is_empty() {
                ReplyError(CTX, INTERACTION, "PAUSE", "There is no track playing.").await;
                return;
            }
            if let Err(ERR) = HANDLER.queue().pause() {
                LogError("PAUSE", &format!("Failed to pause track: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "PAUSE", "Failed to pause playback.").await;
                return;
            }
        }

        let EMBED = MusicEmbed(CTX, "Paused", String::from("Paused the current track."));
        ReplyEmbed(CTX, INTERACTION, "PAUSE", EMBED).await;
    })
}
