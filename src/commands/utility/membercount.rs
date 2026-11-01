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
        name: "Member Count",
        description: "Shows the server's total and online member counts",
        callname: "membercount",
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
        LogError("MEMBERCOUNT", &format!("Error sending error response: {ERR:?}"));
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("MEMBERCOUNT", &format!("Failed to defer /membercount: {ERR:?}"));
            return;
        }

        let Some(GUILD_ID) = INTERACTION.guild_id else {
            ReplyError(CTX, INTERACTION, "This command can only be used in a server.").await;
            return;
        };

        let GUILD = match GUILD_ID.to_partial_guild_with_counts(&CTX.http).await {
            Ok(G) => G,
            Err(ERR) => {
                LogError("MEMBERCOUNT", &format!("Failed to fetch guild counts: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "Could not fetch server member counts.").await;
                return;
            }
        };

        let TOTAL = GUILD.approximate_member_count.unwrap_or(0);
        let ONLINE = GUILD.approximate_presence_count.unwrap_or(0);

        let mut embed = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title(format!("{} Members", GUILD.name))
            .description(EMBED_DIVIDER)
            .field("❯ Total Members", format!("**{TOTAL}**"), true)
            .field("❯ Online", format!("🟢 **{ONLINE}**"), true)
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
            LogError("MEMBERCOUNT", &format!("Error responding to /membercount: {ERR:?}"));
        }
    })
}
