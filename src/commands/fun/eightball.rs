use std::time::{SystemTime, UNIX_EPOCH};

use serenity::builder::{
    CreateCommand, CreateCommandOption, CreateEmbed, CreateEmbedAuthor,
    CreateEmbedFooter, CreateInteractionResponse, CreateInteractionResponseMessage,
};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError, MakeEmbed, THEME_COLOR};

const EMBED_DIVIDER: &str = "────────────────────────────";

const REPLIES: &[&str] = &[
    "yes.",
    "Outlook seems good.",
    "yus",
    "of course.",
    "Yes - definitely.",
    "no.",
    "Better not tell you now.",
    "Outlook is not so good..",
    "nah",
    "never",
    "Cannot predict now.",
    "I dont know.",
    "I dont know *yet*...",
    "not a chance.",
    "I think so.",
    "only for today!",
    "not for today c:",
    "sadly yes..",
    "sadly no..",
    "maybe!",
    "ask again.. later..",
];

pub fn init() -> Command {
    Command {
        name: "8Ball",
        description: "Ask the magic 8-ball a question",
        callname: "8ball",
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
            "question",
            "The question to ask the magic 8-ball",
        )
        .required(true),
    )
}

fn PickReply(SEED: u64) -> &'static str {
    let NANOS = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|D| D.as_nanos() as usize)
        .unwrap_or(0);
    let INDEX = (NANOS ^ (SEED as usize)) % REPLIES.len();
    REPLIES[INDEX]
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        let Some(QUESTION) = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "question")
            .and_then(|OPT| OPT.value.as_str())
            .map(str::trim)
            .filter(|S| !S.is_empty())
        else {
            let EMBED = MakeEmbed("Please ask a full question!")
                .color(0xDC143C)
                .timestamp(Timestamp::now());
            let RESPONSE = CreateInteractionResponse::Message(
                CreateInteractionResponseMessage::new()
                    .embed(EMBED)
                    .ephemeral(true),
            );
            if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
                LogError("8BALL", &format!("Error responding to /8ball: {ERR:?}"));
            }
            return;
        };

        let ANSWER = PickReply(INTERACTION.id.get());

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(format!("🎱 {}", INTERACTION.user.name))
                    .icon_url(INTERACTION.user.face()),
            )
            .title("Magic 8-Ball")
            .description(EMBED_DIVIDER)
            .field("❯ Question", QUESTION, false)
            .field("❯ Answer", ANSWER, false)
            .footer(CreateEmbedFooter::new("Ask again anytime"))
            .timestamp(Timestamp::now());

        let RESPONSE = CreateInteractionResponse::Message(
            CreateInteractionResponseMessage::new().embed(EMBED),
        );

        if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
            LogError("8BALL", &format!("Error responding to /8ball: {ERR:?}"));
        }
    })
}
