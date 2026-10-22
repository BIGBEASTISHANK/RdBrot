use serenity::builder::{
    CreateCommand, CreateCommandOption, CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter,
    CreateInteractionResponse, CreateInteractionResponseMessage,
};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError, MakeEmbed, THEME_COLOR};

const EMBED_DIVIDER: &str = "────────────────────────────";

pub fn init() -> Command {
    Command {
        name: "Avatar",
        description: "Shows your avatar or another user's avatar",
        callname: "avatar",
        category: "Utility",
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
            "The user whose avatar to show",
        )
        .required(false),
    )
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        let TARGET_ID = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "user")
            .and_then(|OPT| OPT.value.as_user_id());

        let TARGET = match TARGET_ID {
            Some(ID) if ID != INTERACTION.user.id => match ID.to_user(&CTX.http).await {
                Ok(USER) => USER,
                Err(ERR) => {
                    LogError("AVATAR", &format!("Failed to fetch user {ID}: {ERR:?}"));
                    let EMBED = MakeEmbed("Could not fetch that user.")
                        .color(0xDC143C)
                        .timestamp(Timestamp::now());
                    let RESPONSE = CreateInteractionResponse::Message(
                        CreateInteractionResponseMessage::new()
                            .embed(EMBED)
                            .ephemeral(true),
                    );
                    if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
                        LogError("AVATAR", &format!("Error responding to /avatar: {ERR:?}"));
                    }
                    return;
                }
            },
            _ => INTERACTION.user.clone(),
        };

        let AVATAR_URL = TARGET.face();
        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title(format!("{}'s Avatar!", TARGET.name))
            .description(EMBED_DIVIDER)
            .field("❯ Link", format!("[Open Avatar]({AVATAR_URL})"), false)
            .image(AVATAR_URL)
            .footer(CreateEmbedFooter::new(format!(
                "Requested by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        let RESPONSE = CreateInteractionResponse::Message(
            CreateInteractionResponseMessage::new().embed(EMBED),
        );

        if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
            LogError("AVATAR", &format!("Error responding to /avatar: {ERR:?}"));
        }
    })
}
