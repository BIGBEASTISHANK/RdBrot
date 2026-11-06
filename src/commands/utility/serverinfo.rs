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
        name: "Server Info",
        description: "Shows detailed information about the current server",
        callname: "serverinfo",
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
        LogError("SERVERINFO", &format!("Error sending error response: {ERR:?}"));
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("SERVERINFO", &format!("Failed to defer /serverinfo: {ERR:?}"));
            return;
        }

        let Some(GUILD_ID) = INTERACTION.guild_id else {
            ReplyError(CTX, INTERACTION, "This command can only be used in a server.").await;
            return;
        };

        let GUILD = match GUILD_ID.to_partial_guild_with_counts(&CTX.http).await {
            Ok(G) => G,
            Err(ERR) => {
                LogError("SERVERINFO", &format!("Failed to fetch guild {GUILD_ID}: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "Could not fetch server information.").await;
                return;
            }
        };

        let TOTAL_MEMBERS = GUILD.approximate_member_count.unwrap_or(0);
        let ONLINE_MEMBERS = GUILD.approximate_presence_count.unwrap_or(0);
        let ROLES_COUNT = GUILD.roles.len();
        let EMOJIS_COUNT = GUILD.emojis.len();
        let CREATED_TS = format!("<t:{}:D>", GUILD_ID.created_at().unix_timestamp());

        let mut embed = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title(GUILD.name.clone())
            .description(EMBED_DIVIDER)
            .field("❯ Server ID", GUILD.id.to_string(), true)
            .field("❯ Owner", format!("<@{}>", GUILD.owner_id), true)
            .field("❯ Created", CREATED_TS, true)
            .field("❯ Members", format!("{TOTAL_MEMBERS} ({ONLINE_MEMBERS} online)"), true)
            .field("❯ Roles", ROLES_COUNT.to_string(), true)
            .field("❯ Emojis", EMOJIS_COUNT.to_string(), true)
            .footer(CreateEmbedFooter::new(format!(
                "Requested by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        if let Some(ICON) = GUILD.icon_url() {
            embed = embed.thumbnail(ICON);
        }

        if let Err(ERR) = INTERACTION
            .edit_response(&CTX.http, EditInteractionResponse::new().embed(embed))
            .await
        {
            LogError("SERVERINFO", &format!("Error responding to /serverinfo: {ERR:?}"));
        }
    })
}
