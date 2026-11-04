use std::time::{SystemTime, UNIX_EPOCH};

use serenity::builder::{
    CreateCommand, CreateCommandOption, CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter,
    CreateInteractionResponse, CreateInteractionResponseMessage,
};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError, THEME_COLOR};

const EMBED_DIVIDER: &str = "────────────────────────────";

pub fn init() -> Command {
    Command {
        name: "Roll",
        description: "Rolls a random number between 1 and the given max (default 100)",
        callname: "roll",
        category: "Fun",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: Some(RegisterSlash),
    }
}

fn RegisterSlash(CMD: CreateCommand) -> CreateCommand {
    CMD.add_option(
        CreateCommandOption::new(
            CommandOptionType::Integer,
            "sides",
            "Maximum value to roll (2-1000000, default 100)",
        )
        .required(false)
        .min_int_value(2)
        .max_int_value(1_000_000),
    )
}

fn RollNumber(MAX: u64, SEED: u64) -> u64 {
    let NANOS = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|D| D.as_nanos() as u64)
        .unwrap_or(0);
    ((NANOS ^ SEED) % MAX) + 1
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        let MAX = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "sides")
            .and_then(|OPT| OPT.value.as_i64())
            .filter(|&V| (2..=1_000_000).contains(&V))
            .unwrap_or(100) as u64;

        let VALUE = RollNumber(MAX, INTERACTION.id.get());

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title(format!("Roll (1-{MAX})"))
            .description(format!("{EMBED_DIVIDER}\n🎲 You rolled **{VALUE}**!"))
            .footer(CreateEmbedFooter::new(format!(
                "Rolled by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        let RESPONSE = CreateInteractionResponse::Message(
            CreateInteractionResponseMessage::new().embed(EMBED),
        );

        if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
            LogError("ROLL", &format!("Error responding to /roll: {ERR:?}"));
        }
    })
}
