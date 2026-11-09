use serenity::model::application::CommandInteraction;
use serenity::model::permissions::Permissions;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError};

use super::{MusicEmbed, ReplyEmbed, ReplyError};

pub fn init() -> Command {
    Command {
        name: "Leave",
        description: "Leaves the voice channel and clears the queue",
        callname: "leave",
        category: "Music",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: None,
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("LEAVE", &format!("Failed to defer /leave: {ERR:?}"));
            return;
        }

        let Some(GUILD_ID) = INTERACTION.guild_id else {
            ReplyError(CTX, INTERACTION, "LEAVE", "This command can only be used in a server.").await;
            return;
        };

        let Some(MANAGER) = songbird::get(CTX).await else {
            ReplyError(CTX, INTERACTION, "LEAVE", "Voice manager is not initialized.").await;
            return;
        };

        if MANAGER.get(GUILD_ID).is_none() {
            ReplyError(CTX, INTERACTION, "LEAVE", "I am not in a voice channel.").await;
            return;
        }

        if let Err(ERR) = MANAGER.remove(GUILD_ID).await {
            LogError("LEAVE", &format!("Failed to leave voice channel: {ERR:?}"));
            ReplyError(CTX, INTERACTION, "LEAVE", "Failed to leave the voice channel.").await;
            return;
        }

        let EMBED = MusicEmbed(
            CTX,
            "Disconnected",
            String::from("Left the voice channel and cleared the queue."),
        );
        ReplyEmbed(CTX, INTERACTION, "LEAVE", EMBED).await;
    })
}
