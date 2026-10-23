use std::time::{SystemTime, UNIX_EPOCH};

use serenity::builder::{
    CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter, CreateInteractionResponse,
    CreateInteractionResponseMessage,
};
use serenity::model::application::CommandInteraction;
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError, THEME_COLOR};

const EMBED_DIVIDER: &str = "────────────────────────────";

pub fn init() -> Command {
    Command {
        name: "Dice",
        description: "Rolls two 6-sided dice",
        callname: "dice",
        category: "Fun",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: None,
    }
}

fn RollDie(SEED: u64, SALT: usize) -> u8 {
    let NANOS = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|D| D.as_nanos() as usize)
        .unwrap_or(0);
    (((NANOS ^ (SEED as usize)).wrapping_add(SALT)) % 6 + 1) as u8
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        let SEED = INTERACTION.id.get();
        let FIRST_DIE = RollDie(SEED, 17);
        let SECOND_DIE = RollDie(SEED.rotate_left(13), 53);
        let TOTAL = FIRST_DIE + SECOND_DIE;

        let (TITLE, DESC, COLOR) = if FIRST_DIE == 1 && SECOND_DIE == 1 {
            (
                "SNAKE EYES!",
                format!("YOU GOT SNAKE EYES!\n{EMBED_DIVIDER}"),
                0xDC143C,
            )
        } else {
            (
                "Here's your roll!",
                String::from(EMBED_DIVIDER),
                THEME_COLOR,
            )
        };

        let EMBED = CreateEmbed::new()
            .color(COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title(TITLE)
            .description(DESC)
            .field("❯ First Die", format!("🎲 **{FIRST_DIE}**"), true)
            .field("❯ Second Die", format!("🎲 **{SECOND_DIE}**"), true)
            .field("❯ Total", format!("**{TOTAL}**"), true)
            .footer(CreateEmbedFooter::new(format!(
                "Rolled by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        let RESPONSE = CreateInteractionResponse::Message(
            CreateInteractionResponseMessage::new().embed(EMBED),
        );

        if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
            LogError("DICE", &format!("Error responding to /dice: {ERR:?}"));
        }
    })
}
