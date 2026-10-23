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
        name: "PP",
        description: "Measures a user's pp size",
        callname: "pp",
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
            "User to measure (defaults to you)",
        )
        .required(false),
    )
}

fn RandomSize(SEED: u64) -> usize {
    let NANOS = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|D| D.as_nanos() as usize)
        .unwrap_or(0);
    (NANOS ^ (SEED as usize)) % 26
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

        let SIZE = RandomSize(INTERACTION.id.get());
        let PP_BAR = "=".repeat(SIZE);

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title("peepee size machine")
            .description(EMBED_DIVIDER)
            .field(format!("❯ {}'s pp", TARGET.name), format!("`8{PP_BAR}D`"), false)
            .footer(CreateEmbedFooter::new("yes, I stole this machine from Mito"))
            .timestamp(Timestamp::now());

        let RESPONSE = CreateInteractionResponse::Message(
            CreateInteractionResponseMessage::new().embed(EMBED),
        );

        if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
            LogError("PP", &format!("Error responding to /pp: {ERR:?}"));
        }
    })
}
