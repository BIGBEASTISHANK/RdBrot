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
        name: "Mute",
        description: "Times out a member for a given number of minutes",
        callname: "mute",
        category: "Moderation",
        permissions: Permissions::MODERATE_MEMBERS,
        slash_handler: RunSlash,
        register: Some(RegisterSlash),
    }
}

fn RegisterSlash(CMD: CreateCommand) -> CreateCommand {
    CMD.add_option(
        CreateCommandOption::new(CommandOptionType::User, "user", "The member to mute")
            .required(true),
    )
    .add_option(
        CreateCommandOption::new(
            CommandOptionType::Integer,
            "minutes",
            "Duration in minutes (1-40320)",
        )
        .required(true)
        .min_int_value(1)
        .max_int_value(40320),
    )
    .add_option(
        CreateCommandOption::new(CommandOptionType::String, "reason", "Reason for mute")
            .required(false),
    )
}

async fn ReplyError(CTX: &Context, INTERACTION: &CommandInteraction, MSG: &str) {
    let EMBED = MakeEmbed(MSG).color(0xDC143C).timestamp(Timestamp::now());
    if let Err(ERR) = INTERACTION
        .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
        .await
    {
        LogError("MUTE", &format!("Error sending error response: {ERR:?}"));
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("MUTE", &format!("Failed to defer /mute: {ERR:?}"));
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

        let MINUTES = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "minutes")
            .and_then(|OPT| OPT.value.as_i64())
            .unwrap_or(10)
            .clamp(1, 40320);

        let REASON = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "reason")
            .and_then(|OPT| OPT.value.as_str())
            .map(str::trim)
            .filter(|S| !S.is_empty())
            .unwrap_or("No reason provided");

        if TARGET_ID == INTERACTION.user.id {
            ReplyError(CTX, INTERACTION, "You cannot mute yourself.").await;
            return;
        }

        let (BOT_NAME, BOT_AVATAR, BOT_ID) = {
            let BOT = CTX.cache.current_user();
            (BOT.name.clone(), BOT.face(), BOT.id)
        };

        if TARGET_ID == BOT_ID {
            ReplyError(CTX, INTERACTION, "I cannot mute myself.").await;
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
            "mute",
        ) {
            ReplyError(CTX, INTERACTION, &MSG).await;
            return;
        }

        let Ok(UNTIL) =
            Timestamp::from_unix_timestamp(Timestamp::now().unix_timestamp() + MINUTES * 60)
        else {
            ReplyError(CTX, INTERACTION, "Invalid mute duration.").await;
            return;
        };

        if let Err(ERR) = GUILD_ID
            .edit_member(
                &CTX.http,
                TARGET_ID,
                EditMember::new().disable_communication_until_datetime(UNTIL),
            )
            .await
        {
            LogError("MUTE", &format!("Failed to mute {TARGET_ID}: {ERR:?}"));
            ReplyError(CTX, INTERACTION, "Failed to mute that member.").await;
            return;
        }

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(format!("{BOT_NAME} Moderation")).icon_url(&BOT_AVATAR),
            )
            .title("Member Muted")
            .description(format!(
                "**{}** has been muted for **{MINUTES} minute(s)**.\n{EMBED_DIVIDER}",
                TARGET_MEMBER.user.name
            ))
            .thumbnail(TARGET_MEMBER.user.face())
            .field("❯ Reason", REASON, true)
            .field("❯ Expires", format!("<t:{}:R>", UNTIL.unix_timestamp()), true)
            .footer(CreateEmbedFooter::new(format!(
                "Moderator: {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        if let Err(ERR) = INTERACTION
            .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
            .await
        {
            LogError("MUTE", &format!("Error responding to /mute: {ERR:?}"));
        }
    })
}
