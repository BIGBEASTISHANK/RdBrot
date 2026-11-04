use std::time::{SystemTime, UNIX_EPOCH};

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
        name: "Choose",
        description: "Picks a random option from a comma-separated list",
        callname: "choose",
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
            "options",
            "Comma-separated choices (e.g. pizza, burger, tacos)",
        )
        .required(true)
        .max_length(500),
    )
}

fn PickIndex(LEN: usize, SEED: u64) -> usize {
    let NANOS = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|D| D.as_nanos() as usize)
        .unwrap_or(0);
    (NANOS ^ (SEED as usize)) % LEN
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        let RAW = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "options")
            .and_then(|OPT| OPT.value.as_str())
            .unwrap_or("");

        let ITEMS: Vec<&str> = RAW
            .split(',')
            .map(str::trim)
            .filter(|S| !S.is_empty())
            .collect();

        if ITEMS.len() < 2 {
            let EMBED = MakeEmbed("Please provide at least 2 comma-separated options!")
                .color(0xDC143C)
                .timestamp(Timestamp::now());
            let RESPONSE = CreateInteractionResponse::Message(
                CreateInteractionResponseMessage::new()
                    .embed(EMBED)
                    .ephemeral(true),
            );
            if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
                LogError("CHOOSE", &format!("Error responding to /choose: {ERR:?}"));
            }
            return;
        }

        let PICKED = ITEMS[PickIndex(ITEMS.len(), INTERACTION.id.get())];

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title("Random Choice")
            .description(EMBED_DIVIDER)
            .field("❯ Options", ITEMS.join(" | "), false)
            .field("❯ I Choose", format!("**{PICKED}**"), false)
            .footer(CreateEmbedFooter::new(format!(
                "Requested by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        let RESPONSE = CreateInteractionResponse::Message(
            CreateInteractionResponseMessage::new().embed(EMBED),
        );

        if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
            LogError("CHOOSE", &format!("Error responding to /choose: {ERR:?}"));
        }
    })
}
