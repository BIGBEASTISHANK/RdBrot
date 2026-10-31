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
        name: "Coinflip",
        description: "Flips a coin and returns Heads or Tails",
        callname: "coinflip",
        category: "Fun",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: None,
    }
}

fn FlipCoin(SEED: u64) -> &'static str {
    let NANOS = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|D| D.as_nanos() as usize)
        .unwrap_or(0);
    if (NANOS ^ (SEED as usize)) % 2 == 0 {
        "Heads"
    } else {
        "Tails"
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        let RESULT = FlipCoin(INTERACTION.id.get());

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title("Coin Flip")
            .description(format!("{EMBED_DIVIDER}\n🪙 The coin landed on **{RESULT}**!"))
            .footer(CreateEmbedFooter::new(format!(
                "Flipped by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        let RESPONSE = CreateInteractionResponse::Message(
            CreateInteractionResponseMessage::new().embed(EMBED),
        );

        if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
            LogError("COINFLIP", &format!("Error responding to /coinflip: {ERR:?}"));
        }
    })
}
