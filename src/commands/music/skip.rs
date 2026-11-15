use serenity::builder::{CreateCommand, CreateCommandOption};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::permissions::Permissions;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError};

use super::{MusicEmbed, ReplyEmbed, ReplyError};

pub fn init() -> Command {
    Command {
        name: "Skip",
        description: "Skips the current track or a specified number of tracks",
        callname: "skip",
        category: "Music",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: Some(RegisterSlash),
    }
}

fn RegisterSlash(CMD: CreateCommand) -> CreateCommand {
    CMD.add_option(
        CreateCommandOption::new(
            CommandOptionType::Integer,
            "count",
            "Number of tracks to skip (default 1)",
        )
        .required(false)
        .min_int_value(1)
        .max_int_value(100),
    )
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

        let COUNT = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "count")
            .and_then(|OPT| OPT.value.as_i64())
            .unwrap_or(1);

        if COUNT < 1 {
            ReplyError(CTX, INTERACTION, "SKIP", "Skip count must be at least 1.").await;
            return;
        }

        let Some(MANAGER) = songbird::get(CTX).await else {
            ReplyError(CTX, INTERACTION, "SKIP", "Voice manager is not initialized.").await;
            return;
        };

        let Some(HANDLER_LOCK) = MANAGER.get(GUILD_ID) else {
            ReplyError(CTX, INTERACTION, "SKIP", "I am not playing anything right now.").await;
            return;
        };

        let (SKIPPED, REMAINING) = {
            let HANDLER = HANDLER_LOCK.lock().await;
            let QUEUE_LEN = HANDLER.queue().len();
            if QUEUE_LEN == 0 {
                ReplyError(CTX, INTERACTION, "SKIP", "There is no track to skip.").await;
                return;
            }

            let TO_SKIP = (COUNT as usize).min(QUEUE_LEN);
            if TO_SKIP > 1 {
                HANDLER.queue().modify_queue(|Q| {
                    for _ in 1..TO_SKIP {
                        if Q.len() > 1 {
                            let _ = Q.remove(1);
                        }
                    }
                });
            }

            if let Err(ERR) = HANDLER.queue().skip() {
                LogError("SKIP", &format!("Failed to skip track: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "SKIP", "Failed to skip track(s).").await;
                return;
            }

            (TO_SKIP, QUEUE_LEN.saturating_sub(TO_SKIP))
        };

        let EMBED = MusicEmbed(
            CTX,
            "Track Skipped",
            format!("Skipped **{SKIPPED}** track(s). **{REMAINING}** track(s) remaining in queue."),
        );
        ReplyEmbed(CTX, INTERACTION, "SKIP", EMBED).await;
    })
}
