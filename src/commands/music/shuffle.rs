use std::time::{SystemTime, UNIX_EPOCH};

use serenity::model::application::CommandInteraction;
use serenity::model::permissions::Permissions;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError};

use super::{MusicEmbed, ReplyEmbed, ReplyError};

pub fn init() -> Command {
    Command {
        name: "Shuffle",
        description: "Shuffles the upcoming tracks in the music queue",
        callname: "shuffle",
        category: "Music",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: None,
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("SHUFFLE", &format!("Failed to defer /shuffle: {ERR:?}"));
            return;
        }

        let Some(GUILD_ID) = INTERACTION.guild_id else {
            ReplyError(CTX, INTERACTION, "SHUFFLE", "This command can only be used in a server.").await;
            return;
        };

        let Some(MANAGER) = songbird::get(CTX).await else {
            ReplyError(CTX, INTERACTION, "SHUFFLE", "Voice manager is not initialized.").await;
            return;
        };

        let Some(HANDLER_LOCK) = MANAGER.get(GUILD_ID) else {
            ReplyError(CTX, INTERACTION, "SHUFFLE", "I am not playing anything right now.").await;
            return;
        };

        let NANOS = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|D| D.as_nanos() as u64)
            .unwrap_or(0);
        let SEED = INTERACTION.id.get();

        let SHUFFLED_COUNT = {
            let HANDLER = HANDLER_LOCK.lock().await;
            let LEN = HANDLER.queue().len();
            if LEN < 3 {
                ReplyError(
                    CTX,
                    INTERACTION,
                    "SHUFFLE",
                    "Need at least 2 upcoming tracks in the queue to shuffle.",
                )
                .await;
                return;
            }

            HANDLER.queue().modify_queue(|Q| {
                let Q_LEN = Q.len();
                let mut state = (NANOS ^ SEED).max(1);
                for I in (2..Q_LEN).rev() {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    let J = 1 + ((state as usize) % I);
                    Q.swap(I, J);
                }
            });

            LEN - 1
        };

        let EMBED = MusicEmbed(
            CTX,
            "Queue Shuffled",
            format!("🔀 Shuffled **{SHUFFLED_COUNT}** upcoming track(s) in the queue."),
        );
        ReplyEmbed(CTX, INTERACTION, "SHUFFLE", EMBED).await;
    })
}
