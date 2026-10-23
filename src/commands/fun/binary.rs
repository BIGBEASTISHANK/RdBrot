use serenity::builder::{
    CreateCommand, CreateCommandOption, CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter,
    CreateInteractionResponse, CreateInteractionResponseMessage,
};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError, MakeEmbed, THEME_COLOR};

const EMBED_DIVIDER: &str = "────────────────────────────";

pub fn init() -> Command {
    Command {
        name: "Binary",
        description: "Converts text into binary code",
        callname: "binary",
        category: "Fun",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: Some(RegisterSlash),
    }
}

fn RegisterSlash(CMD: CreateCommand) -> CreateCommand {
    CMD.add_option(
        CreateCommandOption::new(
            CommandOptionType::String,
            "text",
            "Text to convert to binary",
        )
        .required(true)
        .max_length(100),
    )
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        let Some(TEXT) = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "text")
            .and_then(|OPT| OPT.value.as_str())
            .filter(|S| !S.is_empty())
        else {
            let EMBED = MakeEmbed("Please provide text to convert!")
                .color(0xDC143C)
                .timestamp(Timestamp::now());
            let RESPONSE = CreateInteractionResponse::Message(
                CreateInteractionResponseMessage::new()
                    .embed(EMBED)
                    .ephemeral(true),
            );
            if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
                LogError("BINARY", &format!("Error responding to /binary: {ERR:?}"));
            }
            return;
        };

        let BINARY = TEXT
            .bytes()
            .map(|B| format!("{B:08b}"))
            .collect::<Vec<String>>()
            .join(" ");

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title("Text to Binary")
            .description(EMBED_DIVIDER)
            .field("❯ Input", TEXT, false)
            .field("❯ Binary", format!("`{BINARY}`"), false)
            .footer(CreateEmbedFooter::new(format!(
                "Requested by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        let RESPONSE = CreateInteractionResponse::Message(
            CreateInteractionResponseMessage::new().embed(EMBED),
        );

        if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
            LogError("BINARY", &format!("Error responding to /binary: {ERR:?}"));
        }
    })
}
