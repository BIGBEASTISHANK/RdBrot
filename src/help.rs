use serenity::builder::{
    CreateCommand, CreateCommandOption, CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter,
    CreateInteractionResponse, CreateInteractionResponseMessage,
};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{
    Command, CommandFuture, FindCommand, GetCommands, LogError, MakeEmbed, THEME_COLOR,
};

pub fn init() -> Command {
    Command {
        name: "Help",
        description: "Shows all available commands or info about a specific command",
        callname: "help",
        slash_handler: RunSlash,
        register: Some(RegisterSlash),
    }
}

fn RegisterSlash(CMD: CreateCommand) -> CreateCommand {
    CMD.add_option(
        CreateCommandOption::new(
            CommandOptionType::String,
            "command",
            "Specific command name to inspect",
        )
        .required(false),
    )
}

const EMBED_DIVIDER: &str = "────────────────────────────";

fn BuildHelpEmbed(CTX: &Context, TARGET: Option<&str>) -> CreateEmbed {
    let (BOT_NAME, BOT_AVATAR) = {
        let BOT = CTX.cache.current_user();
        (BOT.name.clone(), BOT.face())
    };

    if let Some(QUERY) = TARGET {
        let TRIMMED = QUERY.trim().trim_start_matches('/');
        if let Some(CMD) = FindCommand(TRIMMED) {
            return CreateEmbed::new()
                .color(THEME_COLOR)
                .author(CreateEmbedAuthor::new(format!("{BOT_NAME} Help")).icon_url(&BOT_AVATAR))
                .title(CMD.name)
                .description(format!("{}\n{EMBED_DIVIDER}", CMD.description))
                .field("❯ Usage", format!("`/{}`", CMD.callname), true)
                .field("❯ Command", format!("`{}`", CMD.callname), true)
                .thumbnail(&BOT_AVATAR)
                .timestamp(Timestamp::now());
        }

        return MakeEmbed(format!("Command `{TRIMMED}` not found."))
            .color(0xDC143C)
            .timestamp(Timestamp::now());
    }

    let COMMANDS = GetCommands();
    let LIST = if COMMANDS.is_empty() {
        String::from("No commands registered.")
    } else {
        COMMANDS
            .iter()
            .map(|CMD| format!("• **`/{}`** — {}", CMD.callname, CMD.description))
            .collect::<Vec<String>>()
            .join("\n")
    };

    CreateEmbed::new()
        .color(THEME_COLOR)
        .author(CreateEmbedAuthor::new(format!("{BOT_NAME} Help")).icon_url(&BOT_AVATAR))
        .title(format!("{BOT_NAME} Commands"))
        .description(format!(
            "Use `/help <command>` for details on a specific command.\n{EMBED_DIVIDER}"
        ))
        .thumbnail(&BOT_AVATAR)
        .field("❯ Commands", format!("{LIST}\n{EMBED_DIVIDER}"), false)
        .footer(CreateEmbedFooter::new(format!(
            "{} commands available",
            COMMANDS.len()
        )))
        .timestamp(Timestamp::now())
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        let TARGET = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "command")
            .and_then(|OPT| OPT.value.as_str());

        let EMBED = BuildHelpEmbed(CTX, TARGET);
        let RESPONSE = CreateInteractionResponse::Message(
            CreateInteractionResponseMessage::new().embed(EMBED),
        );

        if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
            LogError("HELP", &format!("Error responding to /help: {ERR:?}"));
        }
    })
}
