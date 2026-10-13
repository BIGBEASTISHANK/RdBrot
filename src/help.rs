use serenity::builder::{
    CreateCommand, CreateCommandOption, CreateEmbed, CreateEmbedAuthor,
    CreateInteractionResponse, CreateInteractionResponseMessage, CreateMessage,
};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::channel::Message;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{
    Command, CommandFuture, FindCommand, GetCommands, GetSettings, LogError, MakeEmbed,
    THEME_COLOR,
};

pub fn init() -> Command {
    Command {
        name: "Help",
        description: "Shows all available commands or info about a specific command",
        callname: "help",
        handler: Run,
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

fn BuildHelpEmbed(CTX: &Context, TARGET: Option<&str>) -> CreateEmbed {
    let SETTINGS = GetSettings();
    let (BOT_NAME, BOT_AVATAR) = {
        let BOT = CTX.cache.current_user();
        (BOT.name.clone(), BOT.face())
    };

    if let Some(QUERY) = TARGET {
        let TRIMMED = QUERY.trim().trim_start_matches(&SETTINGS.prefix).trim_start_matches('/');
        if let Some(CMD) = FindCommand(TRIMMED) {
            return CreateEmbed::new()
                .color(THEME_COLOR)
                .author(CreateEmbedAuthor::new(format!("{BOT_NAME} Help")).icon_url(&BOT_AVATAR))
                .title(CMD.name)
                .description(CMD.description)
                .field(
                    "❯ Usage",
                    format!("`{}{}` | `/{}`", SETTINGS.prefix, CMD.callname, CMD.callname),
                    true,
                )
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
            .map(|CMD| format!("`{}` — {}", CMD.callname, CMD.description))
            .collect::<Vec<String>>()
            .join("\n")
    };

    let INLINE_NAMES = COMMANDS
        .iter()
        .map(|CMD| format!("`{}`", CMD.callname))
        .collect::<Vec<String>>()
        .join(" | ");

    CreateEmbed::new()
        .color(THEME_COLOR)
        .author(CreateEmbedAuthor::new(format!("{BOT_NAME} Help")).icon_url(&BOT_AVATAR))
        .title(format!("Guild Prefix: `{}`", SETTINGS.prefix))
        .description(format!(
            "Use `{}help <command>` or `/help <command>` for details.",
            SETTINGS.prefix
        ))
        .thumbnail(&BOT_AVATAR)
        .field("❯ Commands", INLINE_NAMES, false)
        .field("❯ Details", LIST, false)
        .timestamp(Timestamp::now())
}

fn Run<'a>(CTX: &'a Context, MSG: &'a Message) -> CommandFuture<'a> {
    Box::pin(async move {
        let TARGET = MSG
            .content
            .trim()
            .split_whitespace()
            .nth(1);
        let EMBED = BuildHelpEmbed(CTX, TARGET);

        if let Err(ERR) = MSG
            .channel_id
            .send_message(&CTX.http, CreateMessage::new().embed(EMBED))
            .await
        {
            LogError("HELP", &format!("Error sending help message: {ERR:?}"));
        }
    })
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
