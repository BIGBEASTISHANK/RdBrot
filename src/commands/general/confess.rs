use serenity::builder::{
    CreateCommand, CreateCommandOption, CreateEmbed, CreateEmbedFooter,
    CreateInteractionResponse, CreateInteractionResponseMessage, CreateMessage,
};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError, MakeEmbed, THEME_COLOR};

const EMBED_DIVIDER: &str = "────────────────────────────";

pub fn init() -> Command {
    Command {
        name: "Confess",
        description: "Posts an anonymous confession in the current channel",
        callname: "confess",
        category: "General",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: Some(RegisterSlash),
    }
}

fn RegisterSlash(CMD: CreateCommand) -> CreateCommand {
    CMD.add_option(
        CreateCommandOption::new(
            CommandOptionType::String,
            "message",
            "Your anonymous confession",
        )
        .required(true)
        .max_length(2000),
    )
}

async fn ReplyEphemeral(CTX: &Context, INTERACTION: &CommandInteraction, COLOR: u32, MSG: &str) {
    let EMBED = MakeEmbed(MSG).color(COLOR).timestamp(Timestamp::now());
    let RESPONSE = CreateInteractionResponse::Message(
        CreateInteractionResponseMessage::new()
            .embed(EMBED)
            .ephemeral(true),
    );
    if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
        LogError("CONFESS", &format!("Error responding to /confess: {ERR:?}"));
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        let Some(CONFESSION) = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "message")
            .and_then(|OPT| OPT.value.as_str())
            .map(str::trim)
            .filter(|S| !S.is_empty())
        else {
            ReplyEphemeral(CTX, INTERACTION, 0xDC143C, "Please provide a message to confess!").await;
            return;
        };

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .title("Anonymous Confession!")
            .description(format!("{EMBED_DIVIDER}\n{CONFESSION}"))
            .footer(CreateEmbedFooter::new("Anonymous"))
            .timestamp(Timestamp::now());

        if let Err(ERR) = INTERACTION
            .channel_id
            .send_message(&CTX.http, CreateMessage::new().embed(EMBED))
            .await
        {
            LogError("CONFESS", &format!("Failed to post confession: {ERR:?}"));
            ReplyEphemeral(
                CTX,
                INTERACTION,
                0xDC143C,
                "Failed to post confession in this channel.",
            )
            .await;
            return;
        }

        ReplyEphemeral(
            CTX,
            INTERACTION,
            THEME_COLOR,
            "Your anonymous confession has been posted.",
        )
        .await;
    })
}
