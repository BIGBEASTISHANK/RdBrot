use serenity::builder::{
    CreateCommand, CreateCommandOption, CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter,
    EditInteractionResponse, EditMember,
};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{CheckHierarchy, Command, CommandFuture, LogError, MakeEmbed, THEME_COLOR};

const EMBED_DIVIDER: &str = "────────────────────────────";

pub fn init() -> Command {
    Command {
        name: "Nickname",
        description: "Changes or resets a member's nickname in the server",
        callname: "nickname",
        category: "Moderation",
        permissions: Permissions::MANAGE_NICKNAMES,
        slash_handler: RunSlash,
        register: Some(RegisterSlash),
    }
}

fn RegisterSlash(CMD: CreateCommand) -> CreateCommand {
    CMD.add_option(
        CreateCommandOption::new(
            CommandOptionType::User,
            "user",
            "The member whose nickname to change",
        )
        .required(true),
    )
    .add_option(
        CreateCommandOption::new(
            CommandOptionType::String,
            "name",
            "New nickname (leave empty to reset)",
        )
        .required(false)
        .max_length(32),
    )
}

async fn ReplyError(CTX: &Context, INTERACTION: &CommandInteraction, MSG: &str) {
    let EMBED = MakeEmbed(MSG).color(0xDC143C).timestamp(Timestamp::now());
    if let Err(ERR) = INTERACTION
        .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
        .await
    {
        LogError("NICKNAME", &format!("Error sending error response: {ERR:?}"));
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("NICKNAME", &format!("Failed to defer /nickname: {ERR:?}"));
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

        let NEW_NICK = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "name")
            .and_then(|OPT| OPT.value.as_str())
            .map(str::trim)
            .filter(|S| !S.is_empty())
            .unwrap_or("");

        let TARGET_MEMBER = match GUILD_ID.member(&CTX.http, TARGET_ID).await {
            Ok(M) => M,
            Err(ERR) => {
                LogError("NICKNAME", &format!("Failed to fetch member {TARGET_ID}: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "Could not find that member in this server.").await;
                return;
            }
        };

        let (BOT_NAME, BOT_AVATAR, BOT_ID) = {
            let BOT = CTX.cache.current_user();
            (BOT.name.clone(), BOT.face(), BOT.id)
        };

        if TARGET_ID != INTERACTION.user.id {
            let GUILD = match GUILD_ID.to_partial_guild(&CTX.http).await {
                Ok(G) => G,
                Err(ERR) => {
                    LogError("NICKNAME", &format!("Failed to fetch guild {GUILD_ID}: {ERR:?}"));
                    ReplyError(CTX, INTERACTION, "Could not fetch server information.").await;
                    return;
                }
            };

            let BOT_MEMBER = match GUILD_ID.member(&CTX.http, BOT_ID).await {
                Ok(M) => M,
                Err(ERR) => {
                    LogError("NICKNAME", &format!("Failed to fetch bot member: {ERR:?}"));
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
                "change the nickname of",
            ) {
                ReplyError(CTX, INTERACTION, &MSG).await;
                return;
            }
        }

        if let Err(ERR) = GUILD_ID
            .edit_member(&CTX.http, TARGET_ID, EditMember::new().nickname(NEW_NICK))
            .await
        {
            LogError("NICKNAME", &format!("Failed to edit nickname: {ERR:?}"));
            ReplyError(
                CTX,
                INTERACTION,
                "Failed to update nickname. Check my permissions and role hierarchy.",
            )
            .await;
            return;
        }

        let DISPLAY_NICK = if NEW_NICK.is_empty() {
            "Reset to default"
        } else {
            NEW_NICK
        };

        let REPLY_EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(format!("{BOT_NAME} Moderation")).icon_url(&BOT_AVATAR),
            )
            .title("Nickname Updated")
            .description(format!(
                "Updated nickname for **{}**.\n{EMBED_DIVIDER}",
                TARGET_MEMBER.user.name
            ))
            .thumbnail(TARGET_MEMBER.user.face())
            .field("❯ Member", TARGET_MEMBER.user.name.clone(), true)
            .field("❯ Nickname", DISPLAY_NICK, true)
            .footer(CreateEmbedFooter::new(format!(
                "Moderator: {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        if let Err(ERR) = INTERACTION
            .edit_response(&CTX.http, EditInteractionResponse::new().embed(REPLY_EMBED))
            .await
        {
            LogError("NICKNAME", &format!("Error responding to /nickname: {ERR:?}"));
        }
    })
}
