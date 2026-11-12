use serenity::builder::{CreateCommand, CreateCommandOption};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::permissions::Permissions;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError};

use super::{MusicEmbed, ReplyEmbed, ReplyError};

pub fn init() -> Command {
    Command {
        name: "Volume",
        description: "Sets the playback volume (0-200%)",
        callname: "volume",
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
            "percent",
            "Volume percentage (0-200)",
        )
        .required(true)
        .min_int_value(0)
        .max_int_value(200),
    )
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("VOLUME", &format!("Failed to defer /volume: {ERR:?}"));
            return;
        }

        let Some(GUILD_ID) = INTERACTION.guild_id else {
            ReplyError(CTX, INTERACTION, "VOLUME", "This command can only be used in a server.").await;
            return;
        };

        let Some(PERCENT) = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "percent")
            .and_then(|OPT| OPT.value.as_i64())
            .filter(|&V| (0..=200).contains(&V))
        else {
            ReplyError(CTX, INTERACTION, "VOLUME", "Please enter a volume between 0 and 200.").await;
            return;
        };

        let Some(MANAGER) = songbird::get(CTX).await else {
            ReplyError(CTX, INTERACTION, "VOLUME", "Voice manager is not initialized.").await;
            return;
        };

        let Some(HANDLER_LOCK) = MANAGER.get(GUILD_ID) else {
            ReplyError(CTX, INTERACTION, "VOLUME", "I am not playing anything right now.").await;
            return;
        };

        let CURRENT = {
            let HANDLER = HANDLER_LOCK.lock().await;
            HANDLER.queue().current()
        };

        let Some(TRACK) = CURRENT else {
            ReplyError(CTX, INTERACTION, "VOLUME", "There is no track playing.").await;
            return;
        };

        if let Err(ERR) = TRACK.set_volume(PERCENT as f32 / 100.0) {
            LogError("VOLUME", &format!("Failed to set volume: {ERR:?}"));
            ReplyError(CTX, INTERACTION, "VOLUME", "Failed to update track volume.").await;
            return;
        }

        let EMBED = MusicEmbed(
            CTX,
            "Volume Updated",
            format!("Playback volume set to **{PERCENT}%**."),
        );
        ReplyEmbed(CTX, INTERACTION, "VOLUME", EMBED).await;
    })
}
