use serenity::model::application::CommandInteraction;
use serenity::model::permissions::Permissions;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError};

use super::{MusicEmbed, ReplyEmbed, ReplyError};

pub fn init() -> Command {
    Command {
        name: "Resume",
        description: "Resumes the paused track",
        callname: "resume",
        category: "Music",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: None,
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("RESUME", &format!("Failed to defer /resume: {ERR:?}"));
            return;
        }

        let Some(GUILD_ID) = INTERACTION.guild_id else {
            ReplyError(CTX, INTERACTION, "RESUME", "This command can only be used in a server.").await;
            return;
        };

        let Some(MANAGER) = songbird::get(CTX).await else {
            ReplyError(CTX, INTERACTION, "RESUME", "Voice manager is not initialized.").await;
            return;
        };

        let Some(HANDLER_LOCK) = MANAGER.get(GUILD_ID) else {
            ReplyError(CTX, INTERACTION, "RESUME", "I am not in a voice channel.").await;
            return;
        };

        {
            let HANDLER = HANDLER_LOCK.lock().await;
            if HANDLER.queue().is_empty() {
                ReplyError(CTX, INTERACTION, "RESUME", "There is no paused track to resume.").await;
                return;
            }
            if let Err(ERR) = HANDLER.queue().resume() {
                LogError("RESUME", &format!("Failed to resume track: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "RESUME", "Failed to resume playback.").await;
                return;
            }
        }

        let EMBED = MusicEmbed(CTX, "Resumed", String::from("Resumed playback."));
        ReplyEmbed(CTX, INTERACTION, "RESUME", EMBED).await;
    })
}
