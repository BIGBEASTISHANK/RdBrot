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

const DARES: &[&str] = &[
    "Send a message in general chat using only emojis.",
    "Change your nickname to something silly for the next 10 minutes.",
    "Type your next 5 messages with your eyes closed.",
    "Send the last meme saved on your device.",
    "Compliment the person above you in chat.",
    "Speak only in rhymes for the next 3 minutes.",
    "Say 'banana' at the end of every sentence for the next 5 minutes.",
    "Post an embarrassing autocorrect fail.",
    "Share the most recent song you listened to.",
    "React to the next 5 messages in chat with random emojis.",
    "Tell a bad joke and act like it's the funniest thing ever.",
    "Use ALL CAPS for your next 3 messages.",
];

pub fn init() -> Command {
    Command {
        name: "Dare",
        description: "Gives a random Dare challenge",
        callname: "dare",
        category: "Fun",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: None,
    }
}

fn PickDare(SEED: u64) -> &'static str {
    let NANOS = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|D| D.as_nanos() as usize)
        .unwrap_or(0);
    DARES[(NANOS ^ (SEED as usize)) % DARES.len()]
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        let CHALLENGE = PickDare(INTERACTION.id.get());

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title("Dare")
            .description(format!("{EMBED_DIVIDER}\n{CHALLENGE}"))
            .footer(CreateEmbedFooter::new(format!(
                "Requested by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        let RESPONSE = CreateInteractionResponse::Message(
            CreateInteractionResponseMessage::new().embed(EMBED),
        );

        if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
            LogError("DARE", &format!("Error responding to /dare: {ERR:?}"));
        }
    })
}
