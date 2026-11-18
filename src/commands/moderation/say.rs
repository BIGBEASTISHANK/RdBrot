use serenity::builder::{
    CreateCommand, CreateCommandOption, CreateMessage, EditInteractionResponse,
};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError, MakeEmbed};

pub fn init() -> Command {
    Command {
        name: "Say",
        description: "Makes the bot send a message in the current or specified channel",
        callname: "say",
        category: "Moderation",
        permissions: Permissions::MANAGE_MESSAGES,
        slash_handler: RunSlash,
        register: Some(RegisterSlash),
    }
}

fn RegisterSlash(CMD: CreateCommand) -> CreateCommand {
    CMD.add_option(
        CreateCommandOption::new(CommandOptionType::String, "message", "Message to send")
            .required(true)
            .max_length(2000),
    )
    .add_option(
        CreateCommandOption::new(
            CommandOptionType::Channel,
            "channel",
            "Target channel (defaults to current channel)",
        )
        .required(false),
    )
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer_ephemeral(&CTX.http).await {
            LogError("SAY", &format!("Failed to defer /say: {ERR:?}"));
            return;
        }

        let Some(TEXT) = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "message")
            .and_then(|OPT| OPT.value.as_str())
            .map(str::trim)
            .filter(|S| !S.is_empty())
        else {
            let EMBED = MakeEmbed("Please provide a message to send.")
                .color(0xDC143C)
                .timestamp(Timestamp::now());
            let _ = INTERACTION
                .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
                .await;
            return;
        };

        let TARGET_CH = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "channel")
            .and_then(|OPT| OPT.value.as_channel_id())
            .unwrap_or(INTERACTION.channel_id);

        if let Err(ERR) = TARGET_CH
            .send_message(&CTX.http, CreateMessage::new().content(TEXT))
            .await
        {
            LogError("SAY", &format!("Failed to send message: {ERR:?}"));
            let EMBED = MakeEmbed("Failed to send message in that channel.")
                .color(0xDC143C)
                .timestamp(Timestamp::now());
            let _ = INTERACTION
                .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
                .await;
            return;
        }

        let EMBED = MakeEmbed(format!("Message sent to <#{TARGET_CH}>."))
            .timestamp(Timestamp::now());
        if let Err(ERR) = INTERACTION
            .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
            .await
        {
            LogError("SAY", &format!("Error responding to /say: {ERR:?}"));
        }
    })
}
