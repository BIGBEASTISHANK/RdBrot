use serenity::builder::{
    CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter, CreateInteractionResponse,
    CreateInteractionResponseMessage,
};
use serenity::model::application::CommandInteraction;
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{BOT_VERSION, Command, CommandFuture, LogError, THEME_COLOR};

const EMBED_DIVIDER: &str = "────────────────────────────";

pub fn init() -> Command {
    Command {
        name: "Invite Bot",
        description: "Generates the bot invite link",
        callname: "invitebot",
        category: "Utility",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: None,
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        let (BOT_NAME, BOT_AVATAR, BOT_ID) = {
            let BOT = CTX.cache.current_user();
            (BOT.name.clone(), BOT.face(), BOT.id)
        };

        let INVITE_URL = format!(
            "https://discord.com/oauth2/authorize?client_id={BOT_ID}&permissions=8&scope=bot%20applications.commands"
        );

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(CreateEmbedAuthor::new(&BOT_NAME).icon_url(&BOT_AVATAR))
            .title(format!("Invite {BOT_NAME}"))
            .description(format!(
                "{EMBED_DIVIDER}\n[Click here to invite **{BOT_NAME}** to your server]({INVITE_URL})"
            ))
            .thumbnail(&BOT_AVATAR)
            .footer(CreateEmbedFooter::new(format!("v{BOT_VERSION}")))
            .timestamp(Timestamp::now());

        let RESPONSE = CreateInteractionResponse::Message(
            CreateInteractionResponseMessage::new().embed(EMBED),
        );

        if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
            LogError("INVITEBOT", &format!("Error responding to /invitebot: {ERR:?}"));
        }
    })
}
