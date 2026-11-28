use serenity::builder::{
    CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter, EditInteractionResponse,
};
use serenity::model::application::CommandInteraction;
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError, MakeEmbed, THEME_COLOR};

const EMBED_DIVIDER: &str = "────────────────────────────";

pub fn init() -> Command {
    Command {
        name: "Emoji List",
        description: "Lists custom emojis in the current server",
        callname: "emojilist",
        category: "Utility",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: None,
    }
}

async fn ReplyError(CTX: &Context, INTERACTION: &CommandInteraction, MSG: &str) {
    let EMBED = MakeEmbed(MSG).color(0xDC143C).timestamp(Timestamp::now());
    if let Err(ERR) = INTERACTION
        .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
        .await
    {
        LogError("EMOJILIST", &format!("Error sending error response: {ERR:?}"));
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("EMOJILIST", &format!("Failed to defer /emojilist: {ERR:?}"));
            return;
        }

        let Some(GUILD_ID) = INTERACTION.guild_id else {
            ReplyError(CTX, INTERACTION, "This command can only be used in a server.").await;
            return;
        };

        let EMOJIS = match GUILD_ID.emojis(&CTX.http).await {
            Ok(E) => E,
            Err(ERR) => {
                LogError("EMOJILIST", &format!("Failed to fetch emojis: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "Could not fetch server emojis.").await;
                return;
            }
        };

        if EMOJIS.is_empty() {
            ReplyError(CTX, INTERACTION, "This server has no custom emojis.").await;
            return;
        }

        let mut staticList = Vec::new();
        let mut animatedList = Vec::new();
        for E in &EMOJIS {
            let TAG = if E.animated {
                format!("<a:{}:{}>", E.name, E.id)
            } else {
                format!("<:{}:{}>", E.name, E.id)
            };
            if E.animated {
                animatedList.push(TAG);
            } else {
                staticList.push(TAG);
            }
        }

        let STATIC_STR = if staticList.is_empty() {
            String::from("None")
        } else {
            let mut s = staticList.into_iter().take(30).collect::<Vec<_>>().join(" ");
            if s.len() > 1000 {
                s.truncate(1000);
            }
            s
        };

        let ANIMATED_STR = if animatedList.is_empty() {
            String::from("None")
        } else {
            let mut s = animatedList.into_iter().take(30).collect::<Vec<_>>().join(" ");
            if s.len() > 1000 {
                s.truncate(1000);
            }
            s
        };

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title(format!("Server Emojis ({})", EMOJIS.len()))
            .description(EMBED_DIVIDER)
            .field("❯ Static", STATIC_STR, false)
            .field("❯ Animated", ANIMATED_STR, false)
            .footer(CreateEmbedFooter::new(format!(
                "Requested by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        if let Err(ERR) = INTERACTION
            .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
            .await
        {
            LogError("EMOJILIST", &format!("Error responding to /emojilist: {ERR:?}"));
        }
    })
}
