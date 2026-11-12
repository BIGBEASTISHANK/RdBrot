use serenity::model::application::CommandInteraction;
use serenity::model::permissions::Permissions;
use serenity::prelude::Context;
use songbird::tracks::LoopState;

use rdbrot::{Command, CommandFuture, LogError};

use super::{MusicEmbed, ReplyEmbed, ReplyError};

pub fn init() -> Command {
    Command {
        name: "Loop",
        description: "Toggles looping for the currently playing track",
        callname: "loop",
        category: "Music",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: None,
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("LOOP", &format!("Failed to defer /loop: {ERR:?}"));
            return;
        }

        let Some(GUILD_ID) = INTERACTION.guild_id else {
            ReplyError(CTX, INTERACTION, "LOOP", "This command can only be used in a server.").await;
            return;
        };

        let Some(MANAGER) = songbird::get(CTX).await else {
            ReplyError(CTX, INTERACTION, "LOOP", "Voice manager is not initialized.").await;
            return;
        };

        let Some(HANDLER_LOCK) = MANAGER.get(GUILD_ID) else {
            ReplyError(CTX, INTERACTION, "LOOP", "I am not playing anything right now.").await;
            return;
        };

        let CURRENT = {
            let HANDLER = HANDLER_LOCK.lock().await;
            HANDLER.queue().current()
        };

        let Some(TRACK) = CURRENT else {
            ReplyError(CTX, INTERACTION, "LOOP", "There is no track playing.").await;
            return;
        };

        let INFO = match TRACK.get_info().await {
            Ok(I) => I,
            Err(ERR) => {
                LogError("LOOP", &format!("Failed to get track info: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "LOOP", "Failed to read track state.").await;
                return;
            }
        };

        let ENABLED = match INFO.loops {
            LoopState::Infinite => {
                if let Err(ERR) = TRACK.disable_loop() {
                    LogError("LOOP", &format!("Failed to disable loop: {ERR:?}"));
                    ReplyError(CTX, INTERACTION, "LOOP", "Failed to disable loop.").await;
                    return;
                }
                false
            }
            _ => {
                if let Err(ERR) = TRACK.enable_loop() {
                    LogError("LOOP", &format!("Failed to enable loop: {ERR:?}"));
                    ReplyError(CTX, INTERACTION, "LOOP", "Failed to enable loop.").await;
                    return;
                }
                true
            }
        };

        let STATUS = if ENABLED { "enabled" } else { "disabled" };
        let EMBED = MusicEmbed(
            CTX,
            "Loop Toggled",
            format!("Track looping is now **{STATUS}**."),
        );
        ReplyEmbed(CTX, INTERACTION, "LOOP", EMBED).await;
    })
}
