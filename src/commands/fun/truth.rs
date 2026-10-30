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

const TRUTHS: &[&str] = &[
    "What is the most embarrassing thing you've ever done in public?",
    "What is a secret you've never told anyone in this server?",
    "Who was your first crush?",
    "What is the worst lie you've ever told?",
    "What is your biggest fear?",
    "Have you ever blamed someone else for something you did?",
    "What is the weirdest dream you've ever had?",
    "If you could switch lives with anyone for a day, who would it be?",
    "What is the longest you've gone without showering?",
    "What is one habit you wish you could break?",
    "Have you ever pretended to be sick to skip school or work?",
    "What is the most childish thing you still do?",
];

pub fn init() -> Command {
    Command {
        name: "Truth",
        description: "Gives a random Truth question",
        callname: "truth",
        category: "Fun",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: None,
    }
}

fn PickTruth(SEED: u64) -> &'static str {
    let NANOS = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|D| D.as_nanos() as usize)
        .unwrap_or(0);
    TRUTHS[(NANOS ^ (SEED as usize)) % TRUTHS.len()]
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        let QUESTION = PickTruth(INTERACTION.id.get());

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title("Truth")
            .description(format!("{EMBED_DIVIDER}\n{QUESTION}"))
            .footer(CreateEmbedFooter::new(format!(
                "Requested by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        let RESPONSE = CreateInteractionResponse::Message(
            CreateInteractionResponseMessage::new().embed(EMBED),
        );

        if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
            LogError("TRUTH", &format!("Error responding to /truth: {ERR:?}"));
        }
    })
}
