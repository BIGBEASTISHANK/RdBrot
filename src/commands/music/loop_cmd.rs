use serenity::builder::{CreateCommand, CreateCommandOption};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::permissions::Permissions;
use serenity::prelude::Context;
use songbird::tracks::LoopState;

use rdbrot::{Command, CommandFuture, LogError};

use super::{IsQueueLooping, MusicEmbed, ReplyEmbed, ReplyError, SetQueueLoop};

pub fn init() -> Command {
    Command {
        name: "Loop",
        description: "Sets loop mode (current song, entire queue, or off)",
        callname: "loop",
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
            "mode",
            "Loop mode (omit to cycle: Off -> Track -> Queue)",
        )
        .required(false)
        .add_string_choice("🔂 Current Song", "track")
        .add_string_choice("🔁 Entire Queue", "queue")
        .add_string_choice("⏹️ Off", "off"),
    )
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

        let REQ_MODE = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "mode")
            .and_then(|OPT| OPT.value.as_str());

        let TARGET_MODE = match REQ_MODE {
            Some(M) => M,
            None => {
                let INFO = match TRACK.get_info().await {
                    Ok(I) => I,
                    Err(ERR) => {
                        LogError("LOOP", &format!("Failed to get track info: {ERR:?}"));
                        ReplyError(CTX, INTERACTION, "LOOP", "Failed to read track state.").await;
                        return;
                    }
                };
                if INFO.loops == LoopState::Infinite {
                    "queue"
                } else if IsQueueLooping(GUILD_ID) {
                    "off"
                } else {
                    "track"
                }
            }
        };

        let MSG = match TARGET_MODE {
            "track" => {
                SetQueueLoop(GUILD_ID, false);
                if let Err(ERR) = TRACK.enable_loop() {
                    LogError("LOOP", &format!("Failed to enable track loop: {ERR:?}"));
                    ReplyError(CTX, INTERACTION, "LOOP", "Failed to enable track loop.").await;
                    return;
                }
                "🔂 Loop mode set to **Current Song**."
            }
            "queue" => {
                if let Err(ERR) = TRACK.disable_loop() {
                    LogError("LOOP", &format!("Failed to disable track loop: {ERR:?}"));
                    ReplyError(CTX, INTERACTION, "LOOP", "Failed to switch to queue loop.").await;
                    return;
                }
                SetQueueLoop(GUILD_ID, true);
                "🔁 Loop mode set to **Entire Queue**."
            }
            _ => {
                SetQueueLoop(GUILD_ID, false);
                if let Err(ERR) = TRACK.disable_loop() {
                    LogError("LOOP", &format!("Failed to disable track loop: {ERR:?}"));
                    ReplyError(CTX, INTERACTION, "LOOP", "Failed to disable loop.").await;
                    return;
                }
                "⏹️ Loop mode set to **Off**."
            }
        };

        let EMBED = MusicEmbed(CTX, "Loop Mode Updated", String::from(MSG));
        ReplyEmbed(CTX, INTERACTION, "LOOP", EMBED).await;
    })
}
