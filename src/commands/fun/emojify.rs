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
        name: "Emojify",
        description: "Converts text into Discord regional indicator emojis",
        callname: "emojify",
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
            "Text to emojify",
        )
        .required(true)
        .max_length(100),
    )
}

fn ToEmojiText(INPUT: &str) -> String {
    let mut out = String::new();
    for CH in INPUT.chars() {
        let LOWER = CH.to_ascii_lowercase();
        match LOWER {
            'a'..='z' => {
                out.push_str(&format!(":regional_indicator_{LOWER}: "));
            }
            '0' => out.push_str(":zero: "),
            '1' => out.push_str(":one: "),
            '2' => out.push_str(":two: "),
            '3' => out.push_str(":three: "),
            '4' => out.push_str(":four: "),
            '5' => out.push_str(":five: "),
            '6' => out.push_str(":six: "),
            '7' => out.push_str(":seven: "),
            '8' => out.push_str(":eight: "),
            '9' => out.push_str(":nine: "),
            '!' => out.push_str(":exclamation: "),
            '?' => out.push_str(":question: "),
            ' ' => out.push_str("  "),
            _ => {
                out.push(CH);
                out.push(' ');
            }
        }
    }
    out.trim().to_owned()
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        let Some(TEXT) = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "text")
            .and_then(|OPT| OPT.value.as_str())
            .map(str::trim)
            .filter(|S| !S.is_empty())
        else {
            let EMBED = MakeEmbed("Please provide text to emojify!")
                .color(0xDC143C)
                .timestamp(Timestamp::now());
            let RESPONSE = CreateInteractionResponse::Message(
                CreateInteractionResponseMessage::new()
                    .embed(EMBED)
                    .ephemeral(true),
            );
            if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
                LogError("EMOJIFY", &format!("Error responding to /emojify: {ERR:?}"));
            }
            return;
        };

        let EMOJIFIED = ToEmojiText(TEXT);

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title("Emojify")
            .description(format!("{EMBED_DIVIDER}\n{EMOJIFIED}"))
            .footer(CreateEmbedFooter::new(format!(
                "Requested by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        let RESPONSE = CreateInteractionResponse::Message(
            CreateInteractionResponseMessage::new().embed(EMBED),
        );

        if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
            LogError("EMOJIFY", &format!("Error responding to /emojify: {ERR:?}"));
        }
    })
}
