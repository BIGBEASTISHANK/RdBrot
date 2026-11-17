use serenity::builder::{
    CreateCommand, CreateCommandOption, CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter,
    EditInteractionResponse,
};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::channel::{PermissionOverwrite, PermissionOverwriteType};
use serenity::model::id::RoleId;
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError, MakeEmbed, THEME_COLOR};

const EMBED_DIVIDER: &str = "────────────────────────────";

pub fn init() -> Command {
    Command {
        name: "Unlock",
        description: "Unlocks the current or specified channel for @everyone",
        callname: "unlock",
        category: "Moderation",
        permissions: Permissions::MANAGE_CHANNELS,
        slash_handler: RunSlash,
        register: Some(RegisterSlash),
    }
}

fn RegisterSlash(CMD: CreateCommand) -> CreateCommand {
    CMD.add_option(
        CreateCommandOption::new(
            CommandOptionType::Channel,
            "channel",
            "Channel to unlock (defaults to current channel)",
        )
        .required(false),
    )
}

async fn ReplyError(CTX: &Context, INTERACTION: &CommandInteraction, MSG: &str) {
    let EMBED = MakeEmbed(MSG).color(0xDC143C).timestamp(Timestamp::now());
    if let Err(ERR) = INTERACTION
        .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
        .await
    {
        LogError("UNLOCK", &format!("Error sending error response: {ERR:?}"));
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("UNLOCK", &format!("Failed to defer /unlock: {ERR:?}"));
            return;
        }

        let Some(GUILD_ID) = INTERACTION.guild_id else {
            ReplyError(CTX, INTERACTION, "This command can only be used in a server.").await;
            return;
        };

        let TARGET_CH = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "channel")
            .and_then(|OPT| OPT.value.as_channel_id())
            .unwrap_or(INTERACTION.channel_id);

        let OVERWRITE = PermissionOverwrite {
            allow: Permissions::SEND_MESSAGES,
            deny: Permissions::empty(),
            kind: PermissionOverwriteType::Role(RoleId::new(GUILD_ID.get())),
        };

        if let Err(ERR) = TARGET_CH.create_permission(&CTX.http, OVERWRITE).await {
            LogError("UNLOCK", &format!("Failed to unlock {TARGET_CH}: {ERR:?}"));
            ReplyError(CTX, INTERACTION, "Failed to unlock channel. Check my permissions.").await;
            return;
        }

        let (BOT_NAME, BOT_AVATAR) = {
            let BOT = CTX.cache.current_user();
            (BOT.name.clone(), BOT.face())
        };

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(format!("{BOT_NAME} Moderation")).icon_url(&BOT_AVATAR),
            )
            .title("Channel Unlocked")
            .description(format!(
                "🔓 <#{TARGET_CH}> has been unlocked for `@everyone`.\n{EMBED_DIVIDER}"
            ))
            .footer(CreateEmbedFooter::new(format!(
                "Moderator: {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        if let Err(ERR) = INTERACTION
            .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
            .await
        {
            LogError("UNLOCK", &format!("Error responding to /unlock: {ERR:?}"));
        }
    })
}
