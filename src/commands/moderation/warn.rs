use serenity::builder::{
    CreateCommand, CreateCommandOption, CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter,
    CreateMessage, EditInteractionResponse,
};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{CheckHierarchy, Command, CommandFuture, LogError, MakeEmbed, THEME_COLOR};

const EMBED_DIVIDER: &str = "────────────────────────────";

pub fn init() -> Command {
    Command {
        name: "Warn",
        description: "Warns a member and sends them the warning in DM",
        callname: "warn",
        category: "Moderation",
        permissions: Permissions::MANAGE_MESSAGES,
        slash_handler: RunSlash,
        register: Some(RegisterSlash),
    }
}

fn RegisterSlash(CMD: CreateCommand) -> CreateCommand {
    CMD.add_option(
        CreateCommandOption::new(CommandOptionType::User, "user", "The member to warn")
            .required(true),
    )
    .add_option(
        CreateCommandOption::new(CommandOptionType::String, "reason", "Reason for warning")
            .required(true)
            .max_length(500),
    )
}

async fn ReplyError(CTX: &Context, INTERACTION: &CommandInteraction, MSG: &str) {
    let EMBED = MakeEmbed(MSG).color(0xDC143C).timestamp(Timestamp::now());
    if let Err(ERR) = INTERACTION
        .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
        .await
    {
        LogError("WARN", &format!("Error sending error response: {ERR:?}"));
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("WARN", &format!("Failed to defer /warn: {ERR:?}"));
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

        let Some(REASON) = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "reason")
            .and_then(|OPT| OPT.value.as_str())
            .map(str::trim)
            .filter(|S| !S.is_empty())
        else {
            ReplyError(CTX, INTERACTION, "Please provide a reason for the warning.").await;
            return;
        };

        if TARGET_ID == INTERACTION.user.id {
            ReplyError(CTX, INTERACTION, "You cannot warn yourself.").await;
            return;
        }

        let (BOT_NAME, BOT_AVATAR, BOT_ID) = {
            let BOT = CTX.cache.current_user();
            (BOT.name.clone(), BOT.face(), BOT.id)
        };

        if TARGET_ID == BOT_ID {
            ReplyError(CTX, INTERACTION, "I cannot warn myself.").await;
            return;
        }

        let TARGET_MEMBER = match GUILD_ID.member(&CTX.http, TARGET_ID).await {
            Ok(M) => M,
            Err(_) => {
                ReplyError(CTX, INTERACTION, "Could not find that member in this server.").await;
                return;
            }
        };

        let GUILD = match GUILD_ID.to_partial_guild(&CTX.http).await {
            Ok(G) => G,
            Err(_) => {
                ReplyError(CTX, INTERACTION, "Could not fetch server information.").await;
                return;
            }
        };

        let BOT_MEMBER = match GUILD_ID.member(&CTX.http, BOT_ID).await {
            Ok(M) => M,
            Err(_) => {
                ReplyError(CTX, INTERACTION, "Could not verify my server permissions.").await;
                return;
            }
        };

        if let Err(MSG) = CheckHierarchy(
            &GUILD,
            &BOT_MEMBER,
            INTERACTION.user.id,
            INTERACTION.member.as_deref(),
            &TARGET_MEMBER,
            "warn",
        ) {
            ReplyError(CTX, INTERACTION, &MSG).await;
            return;
        }

        let mut dmAuthor = CreateEmbedAuthor::new(format!("{} Moderation", GUILD.name));
        if let Some(ref ICON) = GUILD.icon_url() {
            dmAuthor = dmAuthor.icon_url(ICON);
        }

        let mut dmEmbed = CreateEmbed::new()
            .color(0xDC143C)
            .author(dmAuthor)
            .title("New Warning!")
            .description(format!("You received a warning in **{}**.\n{EMBED_DIVIDER}", GUILD.name))
            .field("❯ Reason", REASON, true)
            .field("❯ Moderator", &INTERACTION.user.name, true)
            .footer(CreateEmbedFooter::new("Moderation Notice"))
            .timestamp(Timestamp::now());

        if let Some(ICON) = GUILD.icon_url() {
            dmEmbed = dmEmbed.thumbnail(ICON);
        }

        let DM_SENT = TARGET_MEMBER
            .user
            .direct_message(&CTX.http, CreateMessage::new().embed(dmEmbed))
            .await
            .is_ok();

        let DM_STATUS = if DM_SENT {
            "DM sent with warning."
        } else {
            "Could not DM user (DMs disabled)."
        };

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(format!("{BOT_NAME} Moderation")).icon_url(&BOT_AVATAR),
            )
            .title("Member Warned")
            .description(format!(
                "**{}** has been warned.\n{EMBED_DIVIDER}",
                TARGET_MEMBER.user.name
            ))
            .thumbnail(TARGET_MEMBER.user.face())
            .field("❯ Reason", REASON, true)
            .field("❯ DM Status", DM_STATUS, true)
            .footer(CreateEmbedFooter::new(format!(
                "Moderator: {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        if let Err(ERR) = INTERACTION
            .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
            .await
        {
            LogError("WARN", &format!("Error responding to /warn: {ERR:?}"));
        }
    })
}
