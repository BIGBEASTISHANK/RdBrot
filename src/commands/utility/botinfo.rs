use serenity::builder::{
    CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter, EditInteractionResponse,
};
use serenity::model::application::CommandInteraction;
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{
    BOT_VERSION, Command, CommandFuture, GetCommands, GetSettings, GetUptime, LogError,
    THEME_COLOR,
};

const EMBED_DIVIDER: &str = "────────────────────────────";

pub fn init() -> Command {
    Command {
        name: "Bot Info",
        description: "Shows information and stats about the bot",
        callname: "botinfo",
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
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("BOTINFO", &format!("Failed to defer /botinfo: {ERR:?}"));
            return;
        }

        let (BOT_NAME, BOT_AVATAR, BOT_ID) = {
            let BOT = CTX.cache.current_user();
            (BOT.name.clone(), BOT.face(), BOT.id)
        };

        let SERVERS = CTX.cache.guild_count();
        let COMMAND_COUNT = GetCommands().len();
        let UPTIME = FormatDuration(GetUptime().as_secs());
        let OWNER = GetSettings()
            .owner_id
            .map(|ID| format!("<@{ID}>"))
            .unwrap_or_else(|| String::from("Not configured"));

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(CreateEmbedAuthor::new(&BOT_NAME).icon_url(&BOT_AVATAR))
            .title(format!("{BOT_NAME} Info"))
            .description(format!(
                "General-purpose Discord bot built in Rust.\n{EMBED_DIVIDER}"
            ))
            .thumbnail(&BOT_AVATAR)
            .field("❯ Bot ID", BOT_ID.to_string(), true)
            .field("❯ Version", format!("v{BOT_VERSION}"), true)
            .field("❯ Uptime", UPTIME, true)
            .field("❯ Servers", SERVERS.to_string(), true)
            .field("❯ Commands", COMMAND_COUNT.to_string(), true)
            .field("❯ Owner", OWNER, true)
            .field("❯ Stack", "Rust + Serenity 0.12 + Songbird 0.6", false)
            .footer(CreateEmbedFooter::new(format!(
                "Requested by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        if let Err(ERR) = INTERACTION
            .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
            .await
        {
            LogError("BOTINFO", &format!("Error responding to /botinfo: {ERR:?}"));
        }
    })
}
