use serenity::builder::{CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter};
use serenity::model::application::CommandInteraction;
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError, THEME_COLOR};

use super::{EMBED_DIVIDER, FormatDuration, ReplyEmbed, ReplyError, TrackMeta};

pub fn init() -> Command {
    Command {
        name: "Queue",
        description: "Shows the currently playing track and upcoming queue",
        callname: "queue",
        category: "Music",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: None,
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("QUEUE", &format!("Failed to defer /queue: {ERR:?}"));
            return;
        }

        let Some(GUILD_ID) = INTERACTION.guild_id else {
            ReplyError(CTX, INTERACTION, "QUEUE", "This command can only be used in a server.").await;
            return;
        };

        let Some(MANAGER) = songbird::get(CTX).await else {
            ReplyError(CTX, INTERACTION, "QUEUE", "Voice manager is not initialized.").await;
            return;
        };

        let Some(HANDLER_LOCK) = MANAGER.get(GUILD_ID) else {
            ReplyError(CTX, INTERACTION, "QUEUE", "The queue is empty.").await;
            return;
        };

        let TRACKS = {
            let HANDLER = HANDLER_LOCK.lock().await;
            HANDLER.queue().current_queue()
        };

        if TRACKS.is_empty() {
            ReplyError(CTX, INTERACTION, "QUEUE", "The queue is currently empty.").await;
            return;
        }

        let mut lines = Vec::new();
        for (IDX, HANDLE) in TRACKS.iter().take(10).enumerate() {
            let DATA = HANDLE.typemap().read().await;
            if let Some(META) = DATA.get::<TrackMeta>() {
                let DUR = FormatDuration(META.duration);
                let TITLE_LINK = match META.url {
                    Some(ref URL) => format!("[{}]({URL})", META.title),
                    None => META.title.clone(),
                };
                if IDX == 0 {
                    lines.push(format!(
                        "**Now Playing:** {TITLE_LINK} (`{DUR}`) - *{}*",
                        META.requester
                    ));
                } else {
                    lines.push(format!(
                        "`{IDX}.` {TITLE_LINK} (`{DUR}`) - *{}*",
                        META.requester
                    ));
                }
            } else if IDX == 0 {
                lines.push(String::from("**Now Playing:** Unknown track"));
            } else {
                lines.push(format!("`{IDX}.` Unknown track"));
            }
        }

        let TOTAL = TRACKS.len();
        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title("Music Queue")
            .description(format!("{EMBED_DIVIDER}\n{}", lines.join("\n")))
            .footer(CreateEmbedFooter::new(format!("{TOTAL} track(s) in queue")))
            .timestamp(Timestamp::now());

        ReplyEmbed(CTX, INTERACTION, "QUEUE", EMBED).await;
    })
}
