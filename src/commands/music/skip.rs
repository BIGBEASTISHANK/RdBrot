use serenity::model::application::CommandInteraction;
use serenity::model::permissions::Permissions;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError};

use super::{MusicEmbed, ReplyEmbed, ReplyError};

pub fn init() -> Command {
    Command {
        name: "Skip",
        description: "Skips the currently playing track",
        callname: "skip",
        category: "Music",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: None,
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("SKIP", &format!("Failed to defer /skip: {ERR:?}"));
            return;
        }

        let Some(GUILD_ID) = INTERACTION.guild_id else {
            ReplyError(CTX, INTERACTION, "SKIP", "This command can only be used in a server.").await;
            return;
        };

        let Some(MANAGER) = songbird::get(CTX).await else {
            ReplyError(CTX, INTERACTION, "SKIP", "Voice manager is not initialized.").await;
            return;
        };

        let Some(HANDLER_LOCK) = MANAGER.get(GUILD_ID) else {
            ReplyError(CTX, INTERACTION, "SKIP", "I am not playing anything right now.").await;
            return;
        };

        let REMAINING = {
            let HANDLER = HANDLER_LOCK.lock().await;
            if HANDLER.queue().is_empty() {
                ReplyError(CTX, INTERACTION, "SKIP", "There is no track to skip.").await;
                return;
            }
            if let Err(ERR) = HANDLER.queue().skip() {
                LogError("SKIP", &format!("Failed to skip track: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "SKIP", "Failed to skip the current track.").await;
                return;
            }
            HANDLER.queue().len().saturating_sub(1)
        };

        let EMBED = MusicEmbed(
            CTX,
            "Track Skipped",
            format!("Skipped the current track. **{REMAINING}** track(s) remaining in queue."),
        );
        ReplyEmbed(CTX, INTERACTION, "SKIP", EMBED).await;
    })
}
