use serenity::model::application::CommandInteraction;
use serenity::model::permissions::Permissions;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError};

use super::{MusicEmbed, ReplyEmbed, ReplyError, SetQueueLoop};

pub fn init() -> Command {
    Command {
        name: "Disconnect",
        description: "Disconnects the bot from the voice channel",
        callname: "disconnect",
        category: "Music",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: None,
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("DISCONNECT", &format!("Failed to defer /disconnect: {ERR:?}"));
            return;
        }

        let Some(GUILD_ID) = INTERACTION.guild_id else {
            ReplyError(
                CTX,
                INTERACTION,
                "DISCONNECT",
                "This command can only be used in a server.",
            )
            .await;
            return;
        };

        let Some(MANAGER) = songbird::get(CTX).await else {
            ReplyError(CTX, INTERACTION, "DISCONNECT", "Voice manager is not initialized.").await;
            return;
        };

        let Some(HANDLER_LOCK) = MANAGER.get(GUILD_ID) else {
            ReplyError(
                CTX,
                INTERACTION,
                "DISCONNECT",
                "I am not connected to a voice channel.",
            )
            .await;
            return;
        };

        SetQueueLoop(GUILD_ID, false);
        {
            let HANDLER = HANDLER_LOCK.lock().await;
            HANDLER.queue().stop();
        }

        if let Err(ERR) = MANAGER.remove(GUILD_ID).await {
            LogError("DISCONNECT", &format!("Failed to disconnect: {ERR:?}"));
            ReplyError(
                CTX,
                INTERACTION,
                "DISCONNECT",
                "Failed to disconnect from the voice channel.",
            )
            .await;
            return;
        }

        let EMBED = MusicEmbed(
            CTX,
            "Disconnected",
            String::from("Disconnected from the voice channel."),
        );
        ReplyEmbed(CTX, INTERACTION, "DISCONNECT", EMBED).await;
    })
}
