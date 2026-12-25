use serenity::model::application::CommandInteraction;
use serenity::model::permissions::Permissions;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError};

use super::{MusicEmbed, ReplyEmbed, ReplyError, SetQueueLoop};

pub fn init() -> Command {
    Command {
        name: "Stop",
        description: "Stops playback, clears the queue, and leaves the voice channel",
        callname: "stop",
        category: "Music",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: None,
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("STOP", &format!("Failed to defer /stop: {ERR:?}"));
            return;
        }

        let Some(GUILD_ID) = INTERACTION.guild_id else {
            ReplyError(CTX, INTERACTION, "STOP", "This command can only be used in a server.").await;
            return;
        };

        let Some(MANAGER) = songbird::get(CTX).await else {
            ReplyError(CTX, INTERACTION, "STOP", "Voice manager is not initialized.").await;
            return;
        };

        let Some(HANDLER_LOCK) = MANAGER.get(GUILD_ID) else {
            ReplyError(CTX, INTERACTION, "STOP", "I am not playing anything right now.").await;
            return;
        };

        SetQueueLoop(GUILD_ID, false);
        {
            let HANDLER = HANDLER_LOCK.lock().await;
            HANDLER.queue().stop();
        }

        if let Err(ERR) = MANAGER.remove(GUILD_ID).await {
            LogError("STOP", &format!("Failed to leave voice channel: {ERR:?}"));
            ReplyError(CTX, INTERACTION, "STOP", "Stopped playback, but failed to leave the voice channel.").await;
            return;
        }

        let EMBED = MusicEmbed(
            CTX,
            "Playback Stopped",
            String::from("Stopped playback, cleared the queue, and left the voice channel."),
        );
        ReplyEmbed(CTX, INTERACTION, "STOP", EMBED).await;
    })
}
