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
        name: "Rate",
        description: "Rates anything out of 100%",
        callname: "rate",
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
            "thing",
            "What do you want me to rate?",
        )
        .required(true)
        .max_length(200),
    )
}

fn RandomScore(SEED: u64) -> usize {
    let NANOS = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|D| D.as_nanos() as usize)
        .unwrap_or(0);
    (NANOS ^ (SEED as usize)) % 101
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        let Some(THING) = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "thing")
            .and_then(|OPT| OPT.value.as_str())
            .map(str::trim)
            .filter(|S| !S.is_empty())
        else {
            let EMBED = MakeEmbed("Please provide something to rate!")
                .color(0xDC143C)
                .timestamp(Timestamp::now());
            let RESPONSE = CreateInteractionResponse::Message(
                CreateInteractionResponseMessage::new()
                    .embed(EMBED)
                    .ephemeral(true),
            );
            if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
                LogError("RATE", &format!("Error responding to /rate: {ERR:?}"));
            }
            return;
        };

        let SCORE = RandomScore(INTERACTION.id.get());

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title("Rating Machine")
            .description(format!(
                "{EMBED_DIVIDER}\nI give **{THING}** a **{SCORE}/100**!"
            ))
            .footer(CreateEmbedFooter::new(format!(
                "Requested by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        let RESPONSE = CreateInteractionResponse::Message(
            CreateInteractionResponseMessage::new().embed(EMBED),
        );

        if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
            LogError("RATE", &format!("Error responding to /rate: {ERR:?}"));
        }
    })
}
