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

const FACTS: &[&str] = &[
    "Honey never spoils. Archaeologists have found pots of honey in ancient Egyptian tombs that are over 3,000 years old and still edible.",
    "Octopuses have three hearts and blue blood.",
    "Bananas are berries, while strawberries are not.",
    "A day on Venus is longer than a year on Venus.",
    "Sharks existed before trees.",
    "The Eiffel Tower can grow up to 15 cm taller during hot summer days due to thermal expansion.",
    "Wombat poop is cube-shaped.",
    "There are more possible iterations of a game of chess than there are atoms in the observable universe.",
    "Sea otters hold hands while they sleep so they don't drift apart.",
    "Hot water freezes faster than cold water under certain conditions, known as the Mpemba effect.",
    "A group of flamingos is called a flamboyance.",
    "Oxford University is older than the Aztec Empire.",
];

pub fn init() -> Command {
    Command {
        name: "Fact",
        description: "Shares a random fun fact",
        callname: "fact",
        category: "Fun",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: None,
    }
}

fn PickFact(SEED: u64) -> &'static str {
    let NANOS = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|D| D.as_nanos() as usize)
        .unwrap_or(0);
    FACTS[(NANOS ^ (SEED as usize)) % FACTS.len()]
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        let FACT = PickFact(INTERACTION.id.get());

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title("Did You Know?")
            .description(format!("{EMBED_DIVIDER}\n{FACT}"))
            .footer(CreateEmbedFooter::new(format!(
                "Requested by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        let RESPONSE = CreateInteractionResponse::Message(
            CreateInteractionResponseMessage::new().embed(EMBED),
        );

        if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
            LogError("FACT", &format!("Error responding to /fact: {ERR:?}"));
        }
    })
}
