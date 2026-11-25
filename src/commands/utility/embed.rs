use serenity::builder::{
    CreateCommand, CreateCommandOption, CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter,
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
        name: "Embed",
        description: "Creates and posts a custom embed in the current channel",
        callname: "embed",
        category: "Utility",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: Some(RegisterSlash),
    }
}

fn RegisterSlash(CMD: CreateCommand) -> CreateCommand {
    CMD.add_option(
        CreateCommandOption::new(CommandOptionType::String, "title", "Embed title")
            .required(true)
            .max_length(256),
    )
    .add_option(
        CreateCommandOption::new(
            CommandOptionType::String,
            "description",
            "Embed description",
        )
        .required(true)
        .max_length(2000),
    )
    .add_option(
        CreateCommandOption::new(
            CommandOptionType::String,
            "color",
            "Optional hex color (e.g. #00f2ff or ff0000)",
        )
        .required(false)
        .max_length(7),
    )
}

fn ParseHexColor(RAW: &str) -> Option<u32> {
    let CLEANED = RAW.trim().trim_start_matches('#');
    if CLEANED.len() != 6 {
        return None;
    }
    u32::from_str_radix(CLEANED, 16).ok()
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        let TITLE = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "title")
            .and_then(|OPT| OPT.value.as_str())
            .unwrap_or("Embed");

        let DESC = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "description")
            .and_then(|OPT| OPT.value.as_str())
            .unwrap_or("");

        let COLOR = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "color")
            .and_then(|OPT| OPT.value.as_str())
            .and_then(ParseHexColor)
            .unwrap_or(THEME_COLOR);

        let EMBED = CreateEmbed::new()
            .color(COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title(TITLE)
            .description(format!("{EMBED_DIVIDER}\n{DESC}"))
            .footer(CreateEmbedFooter::new(format!(
                "Created by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        if let Err(ERR) = INTERACTION
            .channel_id
            .send_message(&CTX.http, CreateMessage::new().embed(EMBED))
            .await
        {
            LogError("EMBED", &format!("Failed to post embed: {ERR:?}"));
            let ERR_EMBED = MakeEmbed("Failed to send embed in this channel.")
                .color(0xDC143C)
                .timestamp(Timestamp::now());
            let _ = INTERACTION
                .create_response(
                    &CTX.http,
                    CreateInteractionResponse::Message(
                        CreateInteractionResponseMessage::new()
                            .embed(ERR_EMBED)
                            .ephemeral(true),
                    ),
                )
                .await;
            return;
        }

        let ACK = CreateInteractionResponse::Message(
            CreateInteractionResponseMessage::new()
                .embed(MakeEmbed("Embed posted!").timestamp(Timestamp::now()))
                .ephemeral(true),
        );
        if let Err(ERR) = INTERACTION.create_response(&CTX.http, ACK).await {
            LogError("EMBED", &format!("Error responding to /embed: {ERR:?}"));
        }
    })
}
