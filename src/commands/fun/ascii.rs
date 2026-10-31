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

pub fn init() -> Command {
    Command {
        name: "ASCII",
        description: "Converts short text into ASCII block art",
        callname: "ascii",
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
            "text",
            "Text to render as ASCII art (max 12 chars)",
        )
        .required(true)
        .max_length(12),
    )
}

fn Glyph(CH: char) -> [&'static str; 5] {
    match CH.to_ascii_uppercase() {
        'A' => [" ███ ", "█   █", "█████", "█   █", "█   █"],
        'B' => ["████ ", "█   █", "████ ", "█   █", "████ "],
        'C' => [" ████", "█    ", "█    ", "█    ", " ████"],
        'D' => ["████ ", "█   █", "█   █", "█   █", "████ "],
        'E' => ["█████", "█    ", "████ ", "█    ", "█████"],
        'F' => ["█████", "█    ", "████ ", "█    ", "█    "],
        'G' => [" ████", "█    ", "█  ██", "█   █", " ████"],
        'H' => ["█   █", "█   █", "█████", "█   █", "█   █"],
        'I' => ["█████", "  █  ", "  █  ", "  █  ", "█████"],
        'J' => ["█████", "   █ ", "   █ ", "█  █ ", " ██  "],
        'K' => ["█   █", "█  █ ", "███  ", "█  █ ", "█   █"],
        'L' => ["█    ", "█    ", "█    ", "█    ", "█████"],
        'M' => ["█   █", "██ ██", "█ █ █", "█   █", "█   █"],
        'N' => ["█   █", "██  █", "█ █ █", "█  ██", "█   █"],
        'O' => [" ███ ", "█   █", "█   █", "█   █", " ███ "],
        'P' => ["████ ", "█   █", "████ ", "█    ", "█    "],
        'Q' => [" ███ ", "█   █", "█   █", "█  █ ", " ██ █"],
        'R' => ["████ ", "█   █", "████ ", "█  █ ", "█   █"],
        'S' => [" ████", "█    ", " ███ ", "    █", "████ "],
        'T' => ["█████", "  █  ", "  █  ", "  █  ", "  █  "],
        'U' => ["█   █", "█   █", "█   █", "█   █", " ███ "],
        'V' => ["█   █", "█   █", "█   █", " █ █ ", "  █  "],
        'W' => ["█   █", "█   █", "█ █ █", "██ ██", "█   █"],
        'X' => ["█   █", " █ █ ", "  █  ", " █ █ ", "█   █"],
        'Y' => ["█   █", " █ █ ", "  █  ", "  █  ", "  █  "],
        'Z' => ["█████", "   █ ", "  █  ", " █   ", "█████"],
        '0' => [" ███ ", "█  ██", "█ █ █", "██  █", " ███ "],
        '1' => ["  █  ", " ██  ", "  █  ", "  █  ", "█████"],
        '2' => ["████ ", "    █", " ███ ", "█    ", "█████"],
        '3' => ["████ ", "    █", " ███ ", "    █", "████ "],
        '4' => ["█   █", "█   █", "█████", "    █", "    █"],
        '5' => ["█████", "█    ", "████ ", "    █", "████ "],
        '6' => [" ████", "█    ", "████ ", "█   █", " ███ "],
        '7' => ["█████", "    █", "   █ ", "  █  ", "  █  "],
        '8' => [" ███ ", "█   █", " ███ ", "█   █", " ███ "],
        '9' => [" ███ ", "█   █", " ████", "    █", "████ "],
        '!' => ["  █  ", "  █  ", "  █  ", "     ", "  █  "],
        '?' => [" ███ ", "█   █", "  ██ ", "     ", "  █  "],
        '-' => ["     ", "     ", "█████", "     ", "     "],
        ' ' => ["   ", "   ", "   ", "   ", "   "],
        _ => ["  █  ", " █ █ ", "█   █", " █ █ ", "  █  "],
    }
}

fn RenderAscii(TEXT: &str) -> String {
    let mut rows = [String::new(), String::new(), String::new(), String::new(), String::new()];
    for (IDX, CH) in TEXT.chars().enumerate() {
        let G = Glyph(CH);
        for R in 0..5 {
            if IDX > 0 {
                rows[R].push(' ');
            }
            rows[R].push_str(G[R]);
        }
    }
    rows.join("\n")
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        let Some(TEXT) = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "text")
            .and_then(|OPT| OPT.value.as_str())
            .map(str::trim)
            .filter(|S| !S.is_empty())
        else {
            let EMBED = MakeEmbed("Please provide text to convert!")
                .color(0xDC143C)
                .timestamp(Timestamp::now());
            let RESPONSE = CreateInteractionResponse::Message(
                CreateInteractionResponseMessage::new()
                    .embed(EMBED)
                    .ephemeral(true),
            );
            if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
                LogError("ASCII", &format!("Error responding to /ascii: {ERR:?}"));
            }
            return;
        };

        let ART = RenderAscii(TEXT);
        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title("ASCII Art")
            .description(format!("{EMBED_DIVIDER}\n```\n{ART}\n```"))
            .footer(CreateEmbedFooter::new(format!(
                "Requested by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        let RESPONSE = CreateInteractionResponse::Message(
            CreateInteractionResponseMessage::new().embed(EMBED),
        );

        if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
            LogError("ASCII", &format!("Error responding to /ascii: {ERR:?}"));
        }
    })
}
