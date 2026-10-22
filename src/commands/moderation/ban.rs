use serenity::builder::{
    CreateCommand, CreateCommandOption, CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter,
    CreateMessage, EditInteractionResponse,
};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError, MakeEmbed, THEME_COLOR};

const EMBED_DIVIDER: &str = "────────────────────────────";

pub fn init() -> Command {
    Command {
        name: "Ban",
        description: "Bans a user from the server and sends them the reason in DM",
        callname: "ban",
        category: "Moderation",
        slash_handler: RunSlash,
        register: Some(RegisterSlash),
    }
}

fn RegisterSlash(CMD: CreateCommand) -> CreateCommand {
    CMD.default_member_permissions(Permissions::BAN_MEMBERS)
        .dm_permission(false)
        .add_option(
            CreateCommandOption::new(
                CommandOptionType::User,
                "user",
                "The user to ban",
            )
            .required(true),
        )
        .add_option(
            CreateCommandOption::new(
                CommandOptionType::String,
                "reason",
                "Reason for banning the user",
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
        LogError("BAN", &format!("Error sending error response: {ERR:?}"));
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("BAN", &format!("Failed to defer /ban: {ERR:?}"));
            return;
        }

        let Some(GUILD_ID) = INTERACTION.guild_id else {
            ReplyError(CTX, INTERACTION, "This command can only be used in a server.").await;
            return;
        };

        let HAS_PERM = INTERACTION
            .member
            .as_ref()
            .and_then(|M| M.permissions)
            .is_some_and(|P| P.ban_members());

        if !HAS_PERM {
            ReplyError(CTX, INTERACTION, "You do not have permission to ban members.").await;
            return;
        }

        let Some(TARGET_ID) = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "user")
            .and_then(|OPT| OPT.value.as_user_id())
        else {
            ReplyError(CTX, INTERACTION, "Please specify a valid user to ban.").await;
            return;
        };

        if TARGET_ID == INTERACTION.user.id {
            ReplyError(CTX, INTERACTION, "You cannot ban yourself.").await;
            return;
        }

        let (BOT_NAME, BOT_AVATAR, BOT_ID) = {
            let BOT = CTX.cache.current_user();
            (BOT.name.clone(), BOT.face(), BOT.id)
        };

        if TARGET_ID == BOT_ID {
            ReplyError(CTX, INTERACTION, "I cannot ban myself.").await;
            return;
        }

        let REASON = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "reason")
            .and_then(|OPT| OPT.value.as_str())
            .map(str::trim)
            .filter(|S| !S.is_empty())
            .unwrap_or("No reason provided");

        let TARGET_USER = match TARGET_ID.to_user(&CTX.http).await {
            Ok(U) => U,
            Err(ERR) => {
                LogError("BAN", &format!("Failed to fetch user {TARGET_ID}: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "Could not find that user.").await;
                return;
            }
        };

        let (GUILD_NAME, GUILD_ICON) = match GUILD_ID.to_partial_guild(&CTX.http).await {
            Ok(G) => (G.name.clone(), G.icon_url()),
            Err(_) => (String::from("this server"), None),
        };

        let mut dmAuthor = CreateEmbedAuthor::new(format!("{GUILD_NAME} Moderation"));
        if let Some(ref ICON) = GUILD_ICON {
            dmAuthor = dmAuthor.icon_url(ICON);
        }

        let mut dmEmbed = CreateEmbed::new()
            .color(0xDC143C)
            .author(dmAuthor)
            .title("You Have Been Banned")
            .description(format!("You were banned from **{GUILD_NAME}**.\n{EMBED_DIVIDER}"))
            .field("❯ Reason", REASON, true)
            .field("❯ Moderator", &INTERACTION.user.name, true)
            .footer(CreateEmbedFooter::new("Moderation Notice"))
            .timestamp(Timestamp::now());

        if let Some(ICON) = GUILD_ICON {
            dmEmbed = dmEmbed.thumbnail(ICON);
        }

        let DM_SENT = TARGET_USER
            .direct_message(&CTX.http, CreateMessage::new().embed(dmEmbed))
            .await
            .is_ok();

        if let Err(ERR) = GUILD_ID.ban_with_reason(&CTX.http, TARGET_ID, 0, REASON).await {
            LogError("BAN", &format!("Failed to ban {TARGET_ID}: {ERR:?}"));
            ReplyError(
                CTX,
                INTERACTION,
                "Failed to ban that user. Check my permissions and role hierarchy.",
            )
            .await;
            return;
        }

        let DM_STATUS = if DM_SENT {
            "DM sent with reason."
        } else {
            "Could not DM user (DMs disabled)."
        };

        let REPLY_EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(format!("{BOT_NAME} Moderation")).icon_url(&BOT_AVATAR),
            )
            .title("Member Banned")
            .description(format!(
                "**{}** has been banned.\n{EMBED_DIVIDER}",
                TARGET_USER.name
            ))
            .thumbnail(TARGET_USER.face())
            .field("❯ Reason", REASON, true)
            .field("❯ DM Status", DM_STATUS, true)
            .footer(CreateEmbedFooter::new(format!(
                "Moderator: {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        if let Err(ERR) = INTERACTION
            .edit_response(&CTX.http, EditInteractionResponse::new().embed(REPLY_EMBED))
            .await
        {
            LogError("BAN", &format!("Error responding to /ban: {ERR:?}"));
        }
    })
}
