use serenity::builder::{
    CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter, EditInteractionResponse,
};
use serenity::model::application::CommandInteraction;
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, GetSettings, LogError, MakeEmbed, THEME_COLOR};

const EMBED_DIVIDER: &str = "────────────────────────────";

pub fn init() -> Command {
    Command {
        name: "Bot Server List",
        description: "Lists the servers the bot is currently in (owner only)",
        callname: "botserverlist",
        category: "Owner",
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
        LogError("BOTSERVERLIST", &format!("Error sending error response: {ERR:?}"));
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer_ephemeral(&CTX.http).await {
            LogError("BOTSERVERLIST", &format!("Failed to defer /botserverlist: {ERR:?}"));
            return;
        }

        let Some(OWNER_ID) = GetSettings().owner_id else {
            ReplyError(
                CTX,
                INTERACTION,
                "Bot owner ID is not configured (set `OWNER_ID` or `--owner-id`).",
            )
            .await;
            return;
        };

        if INTERACTION.user.id != OWNER_ID {
            ReplyError(
                CTX,
                INTERACTION,
                "This command can only be used by the bot owner.",
            )
            .await;
            return;
        }

        let GUILDS = match CTX.http.get_guilds(None, Some(100)).await {
            Ok(G) => G,
            Err(ERR) => {
                LogError("BOTSERVERLIST", &format!("Failed to fetch guilds: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "Failed to fetch server list.").await;
                return;
            }
        };

        let TOTAL = GUILDS.len();
        let LIST = if GUILDS.is_empty() {
            String::from("Not in any servers.")
        } else {
            GUILDS
                .iter()
                .take(25)
                .enumerate()
                .map(|(IDX, G)| format!("`{}.` **{}** (`{}`)", IDX + 1, G.name, G.id))
                .collect::<Vec<String>>()
                .join("\n")
        };

        let (BOT_NAME, BOT_AVATAR) = {
            let BOT = CTX.cache.current_user();
            (BOT.name.clone(), BOT.face())
        };

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(CreateEmbedAuthor::new(&BOT_NAME).icon_url(&BOT_AVATAR))
            .title(format!("Servers ({TOTAL})"))
            .description(format!("{EMBED_DIVIDER}\n{LIST}"))
            .thumbnail(&BOT_AVATAR)
            .footer(CreateEmbedFooter::new(format!("Showing up to 25 of {TOTAL} server(s)")))
            .timestamp(Timestamp::now());

        if let Err(ERR) = INTERACTION
            .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
            .await
        {
            LogError("BOTSERVERLIST", &format!("Error responding to /botserverlist: {ERR:?}"));
        }
    })
}
