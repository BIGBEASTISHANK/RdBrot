use serenity::builder::{
    CreateCommand, CreateCommandOption, CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter,
    EditInteractionResponse,
};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::channel::ChannelType;
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError, MakeEmbed, THEME_COLOR, VerifyMemberHierarchy};

const EMBED_DIVIDER: &str = "────────────────────────────";

pub fn init() -> Command {
    Command {
        name: "Move VC",
        description: "Moves a member to another voice channel",
        callname: "movevc",
        category: "Moderation",
        permissions: Permissions::MOVE_MEMBERS,
        slash_handler: RunSlash,
        register: Some(RegisterSlash),
    }
}

fn RegisterSlash(CMD: CreateCommand) -> CreateCommand {
    CMD.add_option(
        CreateCommandOption::new(CommandOptionType::User, "user", "The member to move")
            .required(true),
    )
    .add_option(
        CreateCommandOption::new(
            CommandOptionType::Channel,
            "channel",
            "Target voice channel",
        )
        .channel_types(vec![ChannelType::Voice, ChannelType::Stage])
        .required(true),
    )
}

async fn ReplyError(CTX: &Context, INTERACTION: &CommandInteraction, MSG: &str) {
    let EMBED = MakeEmbed(MSG).color(0xDC143C).timestamp(Timestamp::now());
    if let Err(ERR) = INTERACTION
        .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
        .await
    {
        LogError("MOVEVC", &format!("Error sending error response: {ERR:?}"));
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("MOVEVC", &format!("Failed to defer /movevc: {ERR:?}"));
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

        let Some(CHANNEL_ID) = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "channel")
            .and_then(|OPT| OPT.value.as_channel_id())
        else {
            ReplyError(CTX, INTERACTION, "Please specify a valid voice channel.").await;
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
            "move",
        )
        .await
        {
            ReplyError(CTX, INTERACTION, &MSG).await;
            return;
        }

        if let Err(ERR) = TARGET_MEMBER.move_to_voice_channel(&CTX.http, CHANNEL_ID).await {
            LogError("MOVEVC", &format!("Failed to move {TARGET_ID} to {CHANNEL_ID}: {ERR:?}"));
            ReplyError(
                CTX,
                INTERACTION,
                "Failed to move that member. Make sure they are in a voice channel.",
            )
            .await;
            return;
        }

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(format!("{BOT_NAME} Moderation")).icon_url(&BOT_AVATAR),
            )
            .title("Member Moved")
            .description(format!(
                "Moved **{}** to <#{CHANNEL_ID}>.\n{EMBED_DIVIDER}",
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
            LogError("MOVEVC", &format!("Error responding to /movevc: {ERR:?}"));
        }
    })
}
