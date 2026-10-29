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

const JOKES: &[(&str, &str)] = &[
    ("Why do programmers prefer dark mode?", "Because light attracts bugs."),
    ("Why do Java developers wear glasses?", "Because they don't C#."),
    ("How many programmers does it take to change a light bulb?", "None, that's a hardware problem."),
    ("Why was the JavaScript developer sad?", "Because he didn't Node how to Express himself."),
    ("What is a programmer's favorite hangout place?", "Foo Bar."),
    ("Why did the developer go broke?", "Because he used up all his cache."),
    ("What do you call a fake noodle?", "An impasta."),
    ("Why don't scientists trust atoms?", "Because they make up everything."),
    ("What did the ocean say to the beach?", "Nothing, it just waved."),
    ("Why did the scarecrow win an award?", "Because he was outstanding in his field."),
    ("What do you call a bear with no teeth?", "A gummy bear."),
    ("Why don't skeletons fight each other?", "They don't have the guts."),
];

pub fn init() -> Command {
    Command {
        name: "Joke",
        description: "Tells a random joke",
        callname: "joke",
        category: "Fun",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: None,
    }
}

fn PickJoke(SEED: u64) -> (&'static str, &'static str) {
    let NANOS = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|D| D.as_nanos() as usize)
        .unwrap_or(0);
    JOKES[(NANOS ^ (SEED as usize)) % JOKES.len()]
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        let (SETUP, PUNCHLINE) = PickJoke(INTERACTION.id.get());

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title("Random Joke")
            .description(EMBED_DIVIDER)
            .field("❯ Setup", SETUP, false)
            .field("❯ Punchline", PUNCHLINE, false)
            .footer(CreateEmbedFooter::new(format!(
                "Requested by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        let RESPONSE = CreateInteractionResponse::Message(
            CreateInteractionResponseMessage::new().embed(EMBED),
        );

        if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
            LogError("JOKE", &format!("Error responding to /joke: {ERR:?}"));
        }
    })
}
