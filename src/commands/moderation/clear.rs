use serenity::builder::{
    CreateCommand, CreateCommandOption, CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter,
    EditInteractionResponse, GetMessages,
};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::id::MessageId;
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError, MakeEmbed, THEME_COLOR};

const EMBED_DIVIDER: &str = "────────────────────────────";

pub fn init() -> Command {
    Command {
        name: "Clear",
        description: "Bulk deletes between 1 and 100 recent messages in this channel",
        callname: "clear",
        category: "Moderation",
        slash_handler: RunSlash,
        register: Some(RegisterSlash),
    }
}

fn RegisterSlash(CMD: CreateCommand) -> CreateCommand {
    CMD.default_member_permissions(Permissions::MANAGE_MESSAGES)
        .dm_permission(false)
        .add_option(
            CreateCommandOption::new(
                CommandOptionType::Integer,
                "amount",
                "Number of messages to delete (1-100)",
            )
            .required(true)
            .min_int_value(1)
            .max_int_value(100),
        )
}

async fn ReplyError(CTX: &Context, INTERACTION: &CommandInteraction, MSG: &str) {
    let EMBED = MakeEmbed(MSG).color(0xDC143C).timestamp(Timestamp::now());
    if let Err(ERR) = INTERACTION
        .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
        .await
    {
        LogError("CLEAR", &format!("Error sending error response: {ERR:?}"));
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer_ephemeral(&CTX.http).await {
            LogError("CLEAR", &format!("Failed to defer /clear: {ERR:?}"));
            return;
        }

        if INTERACTION.guild_id.is_none() {
            ReplyError(CTX, INTERACTION, "This command can only be used in a server.").await;
            return;
        }

        let HAS_PERM = INTERACTION
            .member
            .as_ref()
            .and_then(|M| M.permissions)
            .is_some_and(|P| P.manage_messages());

        if !HAS_PERM {
            ReplyError(
                CTX,
                INTERACTION,
                "You do not have permission to manage messages.",
            )
            .await;
            return;
        }

        let Some(AMOUNT) = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "amount")
            .and_then(|OPT| OPT.value.as_i64())
        else {
            ReplyError(CTX, INTERACTION, "Please enter a valid number between 1 and 100.").await;
            return;
        };

        if !(1..=100).contains(&AMOUNT) {
            ReplyError(CTX, INTERACTION, "Amount must be between 1 and 100.").await;
            return;
        }

        let MESSAGES = match INTERACTION
            .channel_id
            .messages(&CTX.http, GetMessages::new().limit(AMOUNT as u8))
            .await
        {
            Ok(MSGS) => MSGS,
            Err(ERR) => {
                LogError("CLEAR", &format!("Failed to fetch messages: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "Failed to fetch messages in this channel.").await;
                return;
            }
        };

        let IDS: Vec<MessageId> = MESSAGES.into_iter().map(|M| M.id).collect();
        let DELETED_COUNT = IDS.len();

        if DELETED_COUNT == 0 {
            ReplyError(CTX, INTERACTION, "No messages found to delete.").await;
            return;
        }

        let DELETE_RES = if DELETED_COUNT == 1 {
            INTERACTION.channel_id.delete_message(&CTX.http, IDS[0]).await
        } else {
            INTERACTION.channel_id.delete_messages(&CTX.http, IDS).await
        };

        if let Err(ERR) = DELETE_RES {
            LogError("CLEAR", &format!("Failed to delete messages: {ERR:?}"));
            ReplyError(
                CTX,
                INTERACTION,
                "Failed to delete messages. Messages older than 14 days cannot be bulk deleted.",
            )
            .await;
            return;
        }

        let (BOT_NAME, BOT_AVATAR) = {
            let BOT = CTX.cache.current_user();
            (BOT.name.clone(), BOT.face())
        };

        let REPLY_EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(format!("{BOT_NAME} Moderation")).icon_url(&BOT_AVATAR),
            )
            .title("Messages Cleared")
            .description(format!(
                "Successfully deleted **{DELETED_COUNT}** message(s).\n{EMBED_DIVIDER}"
            ))
            .footer(CreateEmbedFooter::new(format!(
                "Moderator: {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        if let Err(ERR) = INTERACTION
            .edit_response(&CTX.http, EditInteractionResponse::new().embed(REPLY_EMBED))
            .await
        {
            LogError("CLEAR", &format!("Error responding to /clear: {ERR:?}"));
        }
    })
}
