use serenity::builder::{
    CreateCommand, CreateCommandOption, CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter,
    EditInteractionResponse,
};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::channel::{ChannelType, PermissionOverwrite, PermissionOverwriteType};
use serenity::model::id::RoleId;
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError, MakeEmbed, THEME_COLOR};

const EMBED_DIVIDER: &str = "────────────────────────────";

pub fn init() -> Command {
    Command {
        name: "Lockdown",
        description: "Locks or unlocks all channels in the server for @everyone",
        callname: "lockdown",
        category: "Moderation",
        permissions: Permissions::MANAGE_CHANNELS | Permissions::MANAGE_GUILD,
        slash_handler: RunSlash,
        register: Some(RegisterSlash),
    }
}

fn RegisterSlash(CMD: CreateCommand) -> CreateCommand {
    CMD.add_option(
        CreateCommandOption::new(
            CommandOptionType::String,
            "state",
            "Turn server lockdown on or off",
        )
        .required(true)
        .add_string_choice("🔒 On (Lock Server)", "on")
        .add_string_choice("🔓 Off (Unlock Server)", "off"),
    )
}

async fn ReplyError(CTX: &Context, INTERACTION: &CommandInteraction, MSG: &str) {
    let EMBED = MakeEmbed(MSG).color(0xDC143C).timestamp(Timestamp::now());
    if let Err(ERR) = INTERACTION
        .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
        .await
    {
        LogError("LOCKDOWN", &format!("Error sending error response: {ERR:?}"));
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("LOCKDOWN", &format!("Failed to defer /lockdown: {ERR:?}"));
            return;
        }

        let Some(GUILD_ID) = INTERACTION.guild_id else {
            ReplyError(CTX, INTERACTION, "This command can only be used in a server.").await;
            return;
        };

        let Some(STATE) = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "state")
            .and_then(|OPT| OPT.value.as_str())
        else {
            ReplyError(CTX, INTERACTION, "Please choose `on` or `off`.").await;
            return;
        };

        let LOCK_ON = STATE == "on";
        let CHANNELS = match GUILD_ID.channels(&CTX.http).await {
            Ok(C) => C,
            Err(ERR) => {
                LogError("LOCKDOWN", &format!("Failed to fetch channels: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "Could not fetch server channels.").await;
                return;
            }
        };

        let OVERWRITE = if LOCK_ON {
            PermissionOverwrite {
                allow: Permissions::empty(),
                deny: Permissions::SEND_MESSAGES,
                kind: PermissionOverwriteType::Role(RoleId::new(GUILD_ID.get())),
            }
        } else {
            PermissionOverwrite {
                allow: Permissions::SEND_MESSAGES,
                deny: Permissions::empty(),
                kind: PermissionOverwriteType::Role(RoleId::new(GUILD_ID.get())),
            }
        };

        let mut updated: usize = 0;
        let mut failed: usize = 0;

        for (CH_ID, CH) in CHANNELS {
            if CH.kind == ChannelType::Category {
                continue;
            }
            if CH_ID.create_permission(&CTX.http, OVERWRITE.clone()).await.is_ok() {
                updated += 1;
            } else {
                failed += 1;
            }
        }

        let (BOT_NAME, BOT_AVATAR) = {
            let BOT = CTX.cache.current_user();
            (BOT.name.clone(), BOT.face())
        };

        let (TITLE, DESC) = if LOCK_ON {
            (
                "Server Lockdown Enabled",
                format!("🔒 Server locked across **{updated}** channel(s).\n{EMBED_DIVIDER}"),
            )
        } else {
            (
                "Server Lockdown Lifted",
                format!("🔓 Server unlocked across **{updated}** channel(s).\n{EMBED_DIVIDER}"),
            )
        };

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(format!("{BOT_NAME} Moderation")).icon_url(&BOT_AVATAR),
            )
            .title(TITLE)
            .description(DESC)
            .field("❯ Updated", updated.to_string(), true)
            .field("❯ Skipped / Failed", failed.to_string(), true)
            .footer(CreateEmbedFooter::new(format!(
                "Moderator: {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        if let Err(ERR) = INTERACTION
            .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
            .await
        {
            LogError("LOCKDOWN", &format!("Error responding to /lockdown: {ERR:?}"));
        }
    })
}
