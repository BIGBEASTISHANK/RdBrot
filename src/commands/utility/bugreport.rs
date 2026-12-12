use serenity::builder::{
    CreateCommand, CreateCommandOption, CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter,
    CreateMessage, EditInteractionResponse,
};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, GetSettings, LogError, MakeEmbed, THEME_COLOR};

const EMBED_DIVIDER: &str = "────────────────────────────";

pub fn init() -> Command {
    Command {
        name: "Bug Report",
        description: "Submits a bug report to the bot owner",
        callname: "bugreport",
        category: "Utility",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: Some(RegisterSlash),
    }
}

fn RegisterSlash(CMD: CreateCommand) -> CreateCommand {
    CMD.add_option(
        CreateCommandOption::new(
            CommandOptionType::String,
            "bug",
            "Describe the bug you found",
        )
        .required(true)
        .max_length(1500),
    )
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer_ephemeral(&CTX.http).await {
            LogError("BUGREPORT", &format!("Failed to defer /bugreport: {ERR:?}"));
            return;
        }

        let Some(BUG_TEXT) = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "bug")
            .and_then(|OPT| OPT.value.as_str())
            .map(str::trim)
            .filter(|S| !S.is_empty())
        else {
            let EMBED = MakeEmbed("Please describe the bug you want to report.")
                .color(0xDC143C)
                .timestamp(Timestamp::now());
            let _ = INTERACTION
                .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
                .await;
            return;
        };

        let SERVER_STR = match INTERACTION.guild_id {
            Some(GUILD_ID) => match GUILD_ID.to_partial_guild(&CTX.http).await {
                Ok(G) => format!("{} ({GUILD_ID})", G.name),
                Err(_) => GUILD_ID.to_string(),
            },
            None => String::from("DM"),
        };

        let REPORT_EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title("Bug Report")
            .description(format!("{EMBED_DIVIDER}\n{BUG_TEXT}"))
            .thumbnail(INTERACTION.user.face())
            .field("❯ Reporter", format!("<@{}>", INTERACTION.user.id), true)
            .field("❯ Server", SERVER_STR, true)
            .footer(CreateEmbedFooter::new("RdBrot Bug Tracker"))
            .timestamp(Timestamp::now());

        let SETTINGS = GetSettings();
        let mut sentToChannel = false;
        if let Some(CHANNEL_ID) = SETTINGS.bug_report_channel_id {
            sentToChannel = CHANNEL_ID
                .send_message(&CTX.http, CreateMessage::new().embed(REPORT_EMBED.clone()))
                .await
                .is_ok();
        }

        let mut sentToOwner = false;
        if let Some(OWNER_ID) = SETTINGS.owner_id {
            if let Ok(OWNER) = OWNER_ID.to_user(&CTX.http).await {
                sentToOwner = OWNER
                    .direct_message(&CTX.http, CreateMessage::new().embed(REPORT_EMBED.clone()))
                    .await
                    .is_ok();
            }
        }

        LogError(
            "BUGREPORT",
            &format!("{} ({}): {BUG_TEXT}", INTERACTION.user.name, INTERACTION.user.id),
        );

        let CONFIRM_MSG = if sentToChannel || sentToOwner {
            "Thank you! Your bug report has been submitted."
        } else {
            "Thank you! Your bug report has been logged."
        };

        let EMBED = MakeEmbed(CONFIRM_MSG).timestamp(Timestamp::now());
        if let Err(ERR) = INTERACTION
            .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
            .await
        {
            LogError("BUGREPORT", &format!("Error responding to /bugreport: {ERR:?}"));
        }
    })
}
