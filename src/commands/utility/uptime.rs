use serenity::builder::{
    CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter, CreateInteractionResponse,
    CreateInteractionResponseMessage,
};
use serenity::model::application::CommandInteraction;
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, GetUptime, LogError, THEME_COLOR};

const EMBED_DIVIDER: &str = "────────────────────────────";

pub fn init() -> Command {
    Command {
        name: "Uptime",
        description: "Shows how long the bot has been online",
        callname: "uptime",
        category: "Utility",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: None,
    }
}

fn FormatDuration(TOTAL_SECS: u64) -> String {
    let DAYS = TOTAL_SECS / 86_400;
    let HOURS = (TOTAL_SECS % 86_400) / 3_600;
    let MINUTES = (TOTAL_SECS % 3_600) / 60;
    let SECONDS = TOTAL_SECS % 60;

    let mut parts = Vec::new();
    if DAYS > 0 {
        parts.push(format!("{DAYS}d"));
    }
    if HOURS > 0 {
        parts.push(format!("{HOURS}h"));
    }
    if MINUTES > 0 {
        parts.push(format!("{MINUTES}m"));
    }
    parts.push(format!("{SECONDS}s"));
    parts.join(" ")
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        let ELAPSED = FormatDuration(GetUptime().as_secs());
        let (BOT_NAME, BOT_AVATAR) = {
            let BOT = CTX.cache.current_user();
            (BOT.name.clone(), BOT.face())
        };

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(format!("{BOT_NAME} Utility")).icon_url(&BOT_AVATAR),
            )
            .title("Bot Uptime")
            .description(format!(
                "I have been online for **{ELAPSED}**.\n{EMBED_DIVIDER}"
            ))
            .footer(CreateEmbedFooter::new(format!(
                "Requested by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        let RESPONSE = CreateInteractionResponse::Message(
            CreateInteractionResponseMessage::new().embed(EMBED),
        );

        if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
            LogError("UPTIME", &format!("Error responding to /uptime: {ERR:?}"));
        }
    })
}
