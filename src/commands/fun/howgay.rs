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
        name: "HowGay",
        description: "Calculates how gay a user is",
        callname: "howgay",
        category: "Fun",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: Some(RegisterSlash),
    }
}

fn RegisterSlash(CMD: CreateCommand) -> CreateCommand {
    CMD.add_option(
        CreateCommandOption::new(
            CommandOptionType::User,
            "user",
            "User to check (defaults to you)",
        )
        .required(false),
    )
}

fn RandomPercent(SEED: u64) -> usize {
    let NANOS = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|D| D.as_nanos() as usize)
        .unwrap_or(0);
    (NANOS ^ (SEED as usize)) % 101
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        let TARGET_ID = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "user")
            .and_then(|OPT| OPT.value.as_user_id());

        let TARGET = match TARGET_ID {
            Some(ID) if ID != INTERACTION.user.id => ID
                .to_user(&CTX.http)
                .await
                .unwrap_or_else(|_| INTERACTION.user.clone()),
            _ => INTERACTION.user.clone(),
        };

        let PERCENT = RandomPercent(INTERACTION.id.get());

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title("Gay Machine Calculator")
            .description(format!(
                "{EMBED_DIVIDER}\n**{}** is **{PERCENT}%** Gay 🌈",
                TARGET.name
            ))
            .thumbnail(TARGET.face())
            .footer(CreateEmbedFooter::new(format!(
                "Requested by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        let RESPONSE = CreateInteractionResponse::Message(
            CreateInteractionResponseMessage::new().embed(EMBED),
        );

        if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
            LogError("HOWGAY", &format!("Error responding to /howgay: {ERR:?}"));
        }
    })
}
