use serenity::builder::{
    CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter, CreateInteractionResponse,
    CreateInteractionResponseMessage,
};
use serenity::model::application::CommandInteraction;
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError, MakeEmbed, THEME_COLOR};

const EMBED_DIVIDER: &str = "────────────────────────────";

pub fn init() -> Command {
    Command {
        name: "Server Icon",
        description: "Shows the current server's icon",
        callname: "servericon",
        category: "Utility",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: None,
    }
}

async fn ReplyError(CTX: &Context, INTERACTION: &CommandInteraction, MSG: &str) {
    let EMBED = MakeEmbed(MSG).color(0xDC143C).timestamp(Timestamp::now());
    let RESPONSE = CreateInteractionResponse::Message(
        CreateInteractionResponseMessage::new()
            .embed(EMBED)
            .ephemeral(true),
    );
    if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
        LogError("SERVERICON", &format!("Error responding to /servericon: {ERR:?}"));
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        let Some(GUILD_ID) = INTERACTION.guild_id else {
            ReplyError(CTX, INTERACTION, "This command can only be used in a server.").await;
            return;
        };

        let GUILD = match GUILD_ID.to_partial_guild(&CTX.http).await {
            Ok(G) => G,
            Err(ERR) => {
                LogError("SERVERICON", &format!("Failed to fetch guild {GUILD_ID}: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "Could not fetch server information.").await;
                return;
            }
        };

        let Some(ICON_URL) = GUILD.icon_url() else {
            ReplyError(CTX, INTERACTION, "This server does not have an icon set.").await;
            return;
        };

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title(format!("{}'s Icon", GUILD.name))
            .description(EMBED_DIVIDER)
            .field("❯ Link", format!("[Download]({ICON_URL})"), false)
            .image(ICON_URL)
            .footer(CreateEmbedFooter::new(format!(
                "Requested by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        let RESPONSE = CreateInteractionResponse::Message(
            CreateInteractionResponseMessage::new().embed(EMBED),
        );

        if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
            LogError("SERVERICON", &format!("Error responding to /servericon: {ERR:?}"));
        }
    })
}
