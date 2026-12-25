use serenity::builder::{CreateCommand, CreateCommandOption};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::permissions::Permissions;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError};

use super::{MusicEmbed, ReplyEmbed, ReplyError, TrackMeta};

pub fn init() -> Command {
    Command {
        name: "Remove",
        description: "Removes an upcoming song from the queue by its position",
        callname: "remove",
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
            "position",
            "Queue position of the song to remove (1 or higher)",
        )
        .required(true)
        .min_int_value(1),
    )
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("REMOVE", &format!("Failed to defer /remove: {ERR:?}"));
            return;
        }

        let Some(GUILD_ID) = INTERACTION.guild_id else {
            ReplyError(
                CTX,
                INTERACTION,
                "REMOVE",
                "This command can only be used in a server.",
            )
            .await;
            return;
        };

        let Some(POS) = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "position")
            .and_then(|OPT| OPT.value.as_i64())
            .filter(|&V| V >= 1)
            .map(|V| V as usize)
        else {
            ReplyError(
                CTX,
                INTERACTION,
                "REMOVE",
                "Please provide a valid queue position (1 or higher).",
            )
            .await;
            return;
        };

        let Some(MANAGER) = songbird::get(CTX).await else {
            ReplyError(CTX, INTERACTION, "REMOVE", "Voice manager is not initialized.").await;
            return;
        };

        let Some(HANDLER_LOCK) = MANAGER.get(GUILD_ID) else {
            ReplyError(CTX, INTERACTION, "REMOVE", "The queue is empty.").await;
            return;
        };

        let REMOVED_TITLE = {
            let HANDLER = HANDLER_LOCK.lock().await;
            let QUEUE_LEN = HANDLER.queue().len();
            if QUEUE_LEN <= 1 {
                ReplyError(
                    CTX,
                    INTERACTION,
                    "REMOVE",
                    "There are no upcoming songs in the queue to remove.",
                )
                .await;
                return;
            }
            if POS >= QUEUE_LEN {
                ReplyError(
                    CTX,
                    INTERACTION,
                    "REMOVE",
                    &format!("Position must be between 1 and {}.", QUEUE_LEN - 1),
                )
                .await;
                return;
            }

            let mut removedTitle = None;
            HANDLER.queue().modify_queue(|Q| {
                if let Some(TRACK) = Q.remove(POS) {
                    removedTitle = Some(TRACK.data::<TrackMeta>().title.clone());
                }
            });
            removedTitle
        };

        let Some(TITLE) = REMOVED_TITLE else {
            ReplyError(CTX, INTERACTION, "REMOVE", "Failed to remove that song.").await;
            return;
        };

        let EMBED = MusicEmbed(
            CTX,
            "Song Removed",
            format!("Removed **#{POS}**: **{TITLE}** from the queue."),
        );
        ReplyEmbed(CTX, INTERACTION, "REMOVE", EMBED).await;
    })
}
