use serenity::builder::{
    CreateCommand, CreateCommandOption, CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter,
    CreateInteractionResponse, CreateInteractionResponseMessage,
};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError, THEME_COLOR};

const EMBED_DIVIDER: &str = "────────────────────────────";

pub fn init() -> Command {
    Command {
        name: "Hug",
        description: "Sends a warm hug to another user",
        callname: "hug",
        category: "Fun",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: Some(RegisterSlash),
    }
}

fn RegisterSlash(CMD: CreateCommand) -> CreateCommand {
    CMD.add_option(
        CreateCommandOption::new(
            CommandOptionType::User,
            "user",
            "User to hug",
        )
        .required(true),
    )
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        let TARGET_ID = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "user")
            .and_then(|OPT| OPT.value.as_user_id())
            .unwrap_or(INTERACTION.user.id);

        let TARGET = if TARGET_ID == INTERACTION.user.id {
            INTERACTION.user.clone()
        } else {
            TARGET_ID
                .to_user(&CTX.http)
                .await
                .unwrap_or_else(|_| INTERACTION.user.clone())
        };

        let DESC = if TARGET.id == INTERACTION.user.id {
            format!(
                "{EMBED_DIVIDER}\n🤗 **{}** hugged themselves!",
                INTERACTION.user.name
            )
        } else {
            format!(
                "{EMBED_DIVIDER}\n🤗 **{}** gave **{}** a big hug!",
                INTERACTION.user.name, TARGET.name
            )
        };

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title("Hug!")
            .description(DESC)
            .thumbnail(TARGET.face())
            .footer(CreateEmbedFooter::new(format!(
                "Requested by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        let RESPONSE = CreateInteractionResponse::Message(
            CreateInteractionResponseMessage::new().embed(EMBED),
        );

        if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
            LogError("HUG", &format!("Error responding to /hug: {ERR:?}"));
        }
    })
}
