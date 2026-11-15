use serenity::builder::{
    CreateActionRow, CreateButton, CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter,
    CreateInteractionResponse, CreateInteractionResponseMessage, EditInteractionResponse,
};
use serenity::model::application::{ButtonStyle, CommandInteraction, ComponentInteraction};
use serenity::model::id::GuildId;
use serenity::model::permissions::Permissions;
use serenity::model::user::User;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError, MakeEmbed, THEME_COLOR};

use super::{EMBED_DIVIDER, FormatDuration, ReplyError, TrackMeta};

const PAGE_SIZE: usize = 10;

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

async fn BuildQueuePage(
    CTX: &Context,
    GUILD_ID: GuildId,
    USER: &User,
    PAGE: usize,
) -> Result<(CreateEmbed, Vec<CreateActionRow>), &'static str> {
    let MANAGER = songbird::get(CTX)
        .await
        .ok_or("Voice manager is not initialized.")?;
    let HANDLER_LOCK = MANAGER.get(GUILD_ID).ok_or("The queue is empty.")?;

    let TRACKS = {
        let HANDLER = HANDLER_LOCK.lock().await;
        HANDLER.queue().current_queue()
    };

    if TRACKS.is_empty() {
        return Err("The queue is currently empty.");
    }

    let TOTAL = TRACKS.len();
    let TOTAL_PAGES = TOTAL.div_ceil(PAGE_SIZE).max(1);
    let CURRENT_PAGE = PAGE.min(TOTAL_PAGES - 1);
    let START = CURRENT_PAGE * PAGE_SIZE;
    let END = (START + PAGE_SIZE).min(TOTAL);

    let mut lines = Vec::new();
    for (OFFSET, HANDLE) in TRACKS[START..END].iter().enumerate() {
        let IDX = START + OFFSET;
        let META = HANDLE.data::<TrackMeta>();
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
    }

    let EMBED = CreateEmbed::new()
        .color(THEME_COLOR)
        .author(CreateEmbedAuthor::new(&USER.name).icon_url(USER.face()))
        .title("Music Queue")
        .description(format!("{EMBED_DIVIDER}\n{}", lines.join("\n")))
        .footer(CreateEmbedFooter::new(format!(
            "Page {}/{} | {} track(s) in queue",
            CURRENT_PAGE + 1,
            TOTAL_PAGES,
            TOTAL
        )))
        .timestamp(Timestamp::now());

    let COMPONENTS = if TOTAL_PAGES > 1 {
        let PREV_BTN = CreateButton::new(format!("queue_prev:{}", CURRENT_PAGE.saturating_sub(1)))
            .label("◀ Previous")
            .style(ButtonStyle::Secondary)
            .disabled(CURRENT_PAGE == 0);

        let NEXT_BTN = CreateButton::new(format!("queue_next:{}", CURRENT_PAGE + 1))
            .label("Next ▶")
            .style(ButtonStyle::Secondary)
            .disabled(CURRENT_PAGE + 1 >= TOTAL_PAGES);

        vec![CreateActionRow::Buttons(vec![PREV_BTN, NEXT_BTN])]
    } else {
        Vec::new()
    };

    Ok((EMBED, COMPONENTS))
}

pub async fn HandlePagination(CTX: &Context, INTERACTION: &ComponentInteraction, PAGE: usize) {
    let Some(GUILD_ID) = INTERACTION.guild_id else {
        return;
    };

    let RESPONSE = match BuildQueuePage(CTX, GUILD_ID, &INTERACTION.user, PAGE).await {
        Ok((EMBED, COMPONENTS)) => CreateInteractionResponse::UpdateMessage(
            CreateInteractionResponseMessage::new()
                .embed(EMBED)
                .components(COMPONENTS),
        ),
        Err(MSG) => CreateInteractionResponse::UpdateMessage(
            CreateInteractionResponseMessage::new()
                .embed(MakeEmbed(MSG).color(0xDC143C).timestamp(Timestamp::now()))
                .components(Vec::new()),
        ),
    };

    if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
        LogError("QUEUE", &format!("Error updating queue page: {ERR:?}"));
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

        match BuildQueuePage(CTX, GUILD_ID, &INTERACTION.user, 0).await {
            Ok((EMBED, COMPONENTS)) => {
                if let Err(ERR) = INTERACTION
                    .edit_response(
                        &CTX.http,
                        EditInteractionResponse::new()
                            .embed(EMBED)
                            .components(COMPONENTS),
                    )
                    .await
                {
                    LogError("QUEUE", &format!("Error responding to /queue: {ERR:?}"));
                }
            }
            Err(MSG) => {
                ReplyError(CTX, INTERACTION, "QUEUE", MSG).await;
            }
        }
    })
}
