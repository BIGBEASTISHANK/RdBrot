use std::time::{SystemTime, UNIX_EPOCH};

use serenity::builder::{
    CreateCommand, CreateCommandOption, CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter,
    CreateInteractionResponse, CreateInteractionResponseMessage,
};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError, MakeEmbed, THEME_COLOR};

const EMBED_DIVIDER: &str = "────────────────────────────";
const CHOICES: &[(&str, &str)] = &[
    ("rock", "🗻 Rock"),
    ("paper", "📰 Paper"),
    ("scissors", "✂️ Scissors"),
];

pub fn init() -> Command {
    Command {
        name: "Rock Paper Scissors",
        description: "Play Rock Paper Scissors against the bot",
        callname: "rps",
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
            "choice",
            "Choose Rock, Paper, or Scissors",
        )
        .required(true)
        .add_string_choice("🗻 Rock", "rock")
        .add_string_choice("📰 Paper", "paper")
        .add_string_choice("✂️ Scissors", "scissors"),
    )
}

fn PickBotChoice(SEED: u64) -> (&'static str, &'static str) {
    let NANOS = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|D| D.as_nanos() as usize)
        .unwrap_or(0);
    let INDEX = (NANOS ^ (SEED as usize)) % CHOICES.len();
    CHOICES[INDEX]
}

fn LabelFor(KEY: &str) -> &'static str {
    CHOICES
        .iter()
        .find(|(K, _)| *K == KEY)
        .map(|(_, LABEL)| *LABEL)
        .unwrap_or("Unknown")
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        let Some(USER_KEY) = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "choice")
            .and_then(|OPT| OPT.value.as_str())
        else {
            let EMBED = MakeEmbed("Please choose rock, paper, or scissors.")
                .color(0xDC143C)
                .timestamp(Timestamp::now());
            let RESPONSE = CreateInteractionResponse::Message(
                CreateInteractionResponseMessage::new()
                    .embed(EMBED)
                    .ephemeral(true),
            );
            if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
                LogError("RPS", &format!("Error responding to /rps: {ERR:?}"));
            }
            return;
        };

        let (BOT_KEY, BOT_LABEL) = PickBotChoice(INTERACTION.id.get());
        let USER_LABEL = LabelFor(USER_KEY);

        let (OUTCOME, COLOR) = if USER_KEY == BOT_KEY {
            ("It's a tie!", THEME_COLOR)
        } else if (USER_KEY == "rock" && BOT_KEY == "scissors")
            || (USER_KEY == "paper" && BOT_KEY == "rock")
            || (USER_KEY == "scissors" && BOT_KEY == "paper")
        {
            ("You Won!", 0x33F304)
        } else {
            ("You Lost!", 0xDC143C)
        };

        let EMBED = CreateEmbed::new()
            .color(COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title("Rock Paper Scissors")
            .description(format!("**{OUTCOME}**\n{EMBED_DIVIDER}"))
            .field("❯ Your Choice", USER_LABEL, true)
            .field("❯ Bot's Choice", BOT_LABEL, true)
            .footer(CreateEmbedFooter::new("Rock Paper Scissors"))
            .timestamp(Timestamp::now());

        let RESPONSE = CreateInteractionResponse::Message(
            CreateInteractionResponseMessage::new().embed(EMBED),
        );

        if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
            LogError("RPS", &format!("Error responding to /rps: {ERR:?}"));
        }
    })
}
