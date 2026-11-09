use serenity::model::application::CommandInteraction;
use serenity::model::permissions::Permissions;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError};

use super::{MusicEmbed, ReplyEmbed, ReplyError, UserVoiceChannel};

pub fn init() -> Command {
    Command {
        name: "Join",
        description: "Joins your current voice channel",
        callname: "join",
        category: "Music",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: None,
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("JOIN", &format!("Failed to defer /join: {ERR:?}"));
            return;
        }

        let Some(GUILD_ID) = INTERACTION.guild_id else {
            ReplyError(CTX, INTERACTION, "JOIN", "This command can only be used in a server.").await;
            return;
        };

        let Some(CHANNEL_ID) = UserVoiceChannel(CTX, GUILD_ID, INTERACTION.user.id) else {
            ReplyError(CTX, INTERACTION, "JOIN", "You must be in a voice channel first.").await;
            return;
        };

        let Some(MANAGER) = songbird::get(CTX).await else {
            ReplyError(CTX, INTERACTION, "JOIN", "Voice manager is not initialized.").await;
            return;
        };

        if let Err(ERR) = MANAGER.join(GUILD_ID, CHANNEL_ID).await {
            LogError("JOIN", &format!("Failed to join voice channel: {ERR:?}"));
            ReplyError(CTX, INTERACTION, "JOIN", "Failed to join your voice channel.").await;
            return;
        }

        let EMBED = MusicEmbed(CTX, "Joined Voice Channel", format!("Connected to <#{CHANNEL_ID}>."));
        ReplyEmbed(CTX, INTERACTION, "JOIN", EMBED).await;
    })
}
