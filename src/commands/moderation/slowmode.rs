use serenity::builder::{
    CreateCommand, CreateCommandOption, CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter,
    CreateInteractionResponse, CreateInteractionResponseMessage, EditChannel,
};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError, MakeEmbed, THEME_COLOR};

const EMBED_DIVIDER: &str = "────────────────────────────";

pub fn init() -> Command {
    Command {
        name: "Slowmode",
        description: "Sets slowmode delay in seconds for the current channel (0 to disable)",
        callname: "slowmode",
        category: "Moderation",
        permissions: Permissions::MANAGE_CHANNELS,
        slash_handler: RunSlash,
        register: Some(RegisterSlash),
    }
}

fn RegisterSlash(CMD: CreateCommand) -> CreateCommand {
    CMD.add_option(
        CreateCommandOption::new(
            CommandOptionType::Integer,
            "seconds",
            "Slowmode delay in seconds (0-21600, 0 disables)",
        )
        .required(true)
        .min_int_value(0)
        .max_int_value(21600),
    )
}

async fn ReplyError(CTX: &Context, INTERACTION: &CommandInteraction, MSG: &str) {
    let EMBED = MakeEmbed(MSG).color(0xDC143C).timestamp(Timestamp::now());
    let RESPONSE = CreateInteractionResponse::Message(
        CreateInteractionResponseMessage::new()
            .embed(EMBED)
            .ephemeral(true),
    );
    if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
        LogError("SLOWMODE", &format!("Error sending error response: {ERR:?}"));
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        let Some(SECONDS) = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "seconds")
            .and_then(|OPT| OPT.value.as_i64())
        else {
            ReplyError(CTX, INTERACTION, "Please enter a valid number of seconds.").await;
            return;
        };

        if !(0..=21600).contains(&SECONDS) {
            ReplyError(
                CTX,
                INTERACTION,
                "Slowmode must be between 0 and 21600 seconds (6 hours).",
            )
            .await;
            return;
        }

        if let Err(ERR) = INTERACTION
            .channel_id
            .edit(&CTX.http, EditChannel::new().rate_limit_per_user(SECONDS as u16))
            .await
        {
            LogError("SLOWMODE", &format!("Failed to set slowmode: {ERR:?}"));
            ReplyError(
                CTX,
                INTERACTION,
                "Failed to update slowmode. Check that I have Manage Channels permission.",
            )
            .await;
            return;
        }

        let (BOT_NAME, BOT_AVATAR) = {
            let BOT = CTX.cache.current_user();
            (BOT.name.clone(), BOT.face())
        };

        let STATUS = if SECONDS == 0 {
            format!("Slowmode has been **disabled** in this channel.\n{EMBED_DIVIDER}")
        } else {
            format!("Slowmode set to **{SECONDS} second(s)** in this channel.\n{EMBED_DIVIDER}")
        };

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(format!("{BOT_NAME} Moderation")).icon_url(&BOT_AVATAR),
            )
            .title("Slowmode Updated")
            .description(STATUS)
            .footer(CreateEmbedFooter::new(format!(
                "Moderator: {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        let RESPONSE = CreateInteractionResponse::Message(
            CreateInteractionResponseMessage::new().embed(EMBED),
        );

        if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
            LogError("SLOWMODE", &format!("Error responding to /slowmode: {ERR:?}"));
        }
    })
}
