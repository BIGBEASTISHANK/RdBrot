use serenity::builder::{
    CreateCommand, CreateCommandOption, CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter,
    EditInteractionResponse,
};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{
    Command, CommandFuture, LogError, MakeEmbed, THEME_COLOR, VerifyMemberHierarchy,
    VerifyRoleHierarchy,
};

const EMBED_DIVIDER: &str = "────────────────────────────";

pub fn init() -> Command {
    Command {
        name: "Role Remove",
        description: "Removes a role from a member",
        callname: "roledel",
        category: "Moderation",
        permissions: Permissions::MANAGE_ROLES,
        slash_handler: RunSlash,
        register: Some(RegisterSlash),
    }
}

fn RegisterSlash(CMD: CreateCommand) -> CreateCommand {
    CMD.add_option(
        CreateCommandOption::new(
            CommandOptionType::User,
            "user",
            "The member to remove the role from",
        )
        .required(true),
    )
    .add_option(
        CreateCommandOption::new(CommandOptionType::Role, "role", "The role to remove")
            .required(true),
    )
}

async fn ReplyError(CTX: &Context, INTERACTION: &CommandInteraction, MSG: &str) {
    let EMBED = MakeEmbed(MSG).color(0xDC143C).timestamp(Timestamp::now());
    if let Err(ERR) = INTERACTION
        .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
        .await
    {
        LogError("ROLEDEL", &format!("Error sending error response: {ERR:?}"));
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("ROLEDEL", &format!("Failed to defer /roledel: {ERR:?}"));
            return;
        }

        let Some(GUILD_ID) = INTERACTION.guild_id else {
            ReplyError(CTX, INTERACTION, "This command can only be used in a server.").await;
            return;
        };

        let Some(TARGET_ID) = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "user")
            .and_then(|OPT| OPT.value.as_user_id())
        else {
            ReplyError(CTX, INTERACTION, "Please specify a valid member.").await;
            return;
        };

        let Some(ROLE_ID) = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "role")
            .and_then(|OPT| OPT.value.as_role_id())
        else {
            ReplyError(CTX, INTERACTION, "Please specify a valid role.").await;
            return;
        };

        let TARGET_MEMBER = match GUILD_ID.member(&CTX.http, TARGET_ID).await {
            Ok(M) => M,
            Err(_) => {
                ReplyError(CTX, INTERACTION, "Could not find that member in this server.").await;
                return;
            }
        };

        let (BOT_NAME, BOT_AVATAR, BOT_ID) = {
            let BOT = CTX.cache.current_user();
            (BOT.name.clone(), BOT.face(), BOT.id)
        };

        if let Err(MSG) = VerifyMemberHierarchy(
            CTX,
            GUILD_ID,
            BOT_ID,
            INTERACTION.user.id,
            INTERACTION.member.as_deref(),
            &TARGET_MEMBER,
            "manage roles for",
        )
        .await
        {
            ReplyError(CTX, INTERACTION, &MSG).await;
            return;
        }

        if let Err(MSG) = VerifyRoleHierarchy(
            CTX,
            GUILD_ID,
            BOT_ID,
            INTERACTION.user.id,
            INTERACTION.member.as_deref(),
            ROLE_ID,
            "remove",
        )
        .await
        {
            ReplyError(CTX, INTERACTION, &MSG).await;
            return;
        }

        if let Err(ERR) = TARGET_MEMBER.remove_role(&CTX.http, ROLE_ID).await {
            LogError("ROLEDEL", &format!("Failed to remove role {ROLE_ID}: {ERR:?}"));
            ReplyError(
                CTX,
                INTERACTION,
                "Failed to remove role. Check my permissions and role hierarchy.",
            )
            .await;
            return;
        }

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(format!("{BOT_NAME} Moderation")).icon_url(&BOT_AVATAR),
            )
            .title("Role Removed")
            .description(format!(
                "Removed <@&{ROLE_ID}> from **{}**.\n{EMBED_DIVIDER}",
                TARGET_MEMBER.user.name
            ))
            .thumbnail(TARGET_MEMBER.user.face())
            .footer(CreateEmbedFooter::new(format!(
                "Moderator: {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        if let Err(ERR) = INTERACTION
            .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
            .await
        {
            LogError("ROLEDEL", &format!("Error responding to /roledel: {ERR:?}"));
        }
    })
}
