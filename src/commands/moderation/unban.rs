use serenity::builder::{
    CreateCommand, CreateCommandOption, CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter,
    EditInteractionResponse,
};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::id::UserId;
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError, MakeEmbed, THEME_COLOR};

const EMBED_DIVIDER: &str = "────────────────────────────";

pub fn init() -> Command {
    Command {
        name: "Unban",
        description: "Unbans a user from the server by their User ID",
        callname: "unban",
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
                CommandOptionType::String,
                "user",
                "The User ID (or mention) of the user to unban",
            )
            .required(true),
        )
        .add_option(
            CreateCommandOption::new(
                CommandOptionType::String,
                "reason",
                "Reason for unbanning the user",
            )
            .required(false),
        )
}

fn ParseUserId(RAW: &str) -> Option<UserId> {
    let CLEANED = RAW
        .trim()
        .trim_start_matches("<@!")
        .trim_start_matches("<@")
        .trim_end_matches('>');
    CLEANED.parse::<u64>().ok().map(UserId::new)
}

async fn ReplyError(CTX: &Context, INTERACTION: &CommandInteraction, MSG: &str) {
    let EMBED = MakeEmbed(MSG).color(0xDC143C).timestamp(Timestamp::now());
    if let Err(ERR) = INTERACTION
        .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
        .await
    {
        LogError("UNBAN", &format!("Error sending error response: {ERR:?}"));
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("UNBAN", &format!("Failed to defer /unban: {ERR:?}"));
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
            ReplyError(CTX, INTERACTION, "You do not have permission to unban members.").await;
            return;
        }

        let Some(TARGET_ID) = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "user")
            .and_then(|OPT| OPT.value.as_str())
            .and_then(ParseUserId)
        else {
            ReplyError(CTX, INTERACTION, "Please provide a valid User ID.").await;
            return;
        };

        let REASON = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "reason")
            .and_then(|OPT| OPT.value.as_str())
            .map(str::trim)
            .filter(|S| !S.is_empty())
            .unwrap_or("No reason provided");

        if let Err(ERR) = GUILD_ID.unban(&CTX.http, TARGET_ID).await {
            LogError("UNBAN", &format!("Failed to unban {TARGET_ID}: {ERR:?}"));
            ReplyError(
                CTX,
                INTERACTION,
                "Failed to unban that user. Make sure they are banned and I have permission.",
            )
            .await;
            return;
        }

        let (BOT_NAME, BOT_AVATAR) = {
            let BOT = CTX.cache.current_user();
            (BOT.name.clone(), BOT.face())
        };

        let (TARGET_NAME, TARGET_AVATAR) = match TARGET_ID.to_user(&CTX.http).await {
            Ok(U) => (U.name.clone(), Some(U.face())),
            Err(_) => (TARGET_ID.to_string(), None),
        };

        let mut replyEmbed = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(format!("{BOT_NAME} Moderation")).icon_url(&BOT_AVATAR),
            )
            .title("Member Unbanned")
            .description(format!(
                "**{TARGET_NAME}** has been unbanned.\n{EMBED_DIVIDER}"
            ))
            .field("❯ User ID", TARGET_ID.to_string(), true)
            .field("❯ Reason", REASON, true)
            .footer(CreateEmbedFooter::new(format!(
                "Moderator: {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        if let Some(AVATAR) = TARGET_AVATAR {
            replyEmbed = replyEmbed.thumbnail(AVATAR);
        }

        if let Err(ERR) = INTERACTION
            .edit_response(&CTX.http, EditInteractionResponse::new().embed(replyEmbed))
            .await
        {
            LogError("UNBAN", &format!("Error responding to /unban: {ERR:?}"));
        }
    })
}
