use serenity::builder::{
    CreateCommand, CreateCommandOption, CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter,
    CreateMessage, EditInteractionResponse,
};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::channel::ChannelType;
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError, MakeEmbed, THEME_COLOR};

const EMBED_DIVIDER: &str = "────────────────────────────";

pub fn init() -> Command {
    Command {
        name: "Suggest",
        description: "Posts a suggestion in the #suggestions channel with voting reactions",
        callname: "suggest",
        category: "General",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: Some(RegisterSlash),
    }
}

fn RegisterSlash(CMD: CreateCommand) -> CreateCommand {
    CMD.add_option(
        CreateCommandOption::new(
            CommandOptionType::String,
            "suggestion",
            "Your suggestion",
        )
        .required(true)
        .max_length(2000),
    )
}

async fn ReplyEphemeral(CTX: &Context, INTERACTION: &CommandInteraction, COLOR: u32, MSG: &str) {
    let EMBED = MakeEmbed(MSG).color(COLOR).timestamp(Timestamp::now());
    if let Err(ERR) = INTERACTION
        .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
        .await
    {
        LogError("SUGGEST", &format!("Error responding to /suggest: {ERR:?}"));
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer_ephemeral(&CTX.http).await {
            LogError("SUGGEST", &format!("Failed to defer /suggest: {ERR:?}"));
            return;
        }

        let Some(GUILD_ID) = INTERACTION.guild_id else {
            ReplyEphemeral(
                CTX,
                INTERACTION,
                0xDC143C,
                "This command can only be used in a server.",
            )
            .await;
            return;
        };

        let Some(SUGGESTION) = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "suggestion")
            .and_then(|OPT| OPT.value.as_str())
            .map(str::trim)
            .filter(|S| !S.is_empty())
        else {
            ReplyEphemeral(
                CTX,
                INTERACTION,
                0xDC143C,
                "Please provide a message to suggest!",
            )
            .await;
            return;
        };

        let CHANNELS = match GUILD_ID.channels(&CTX.http).await {
            Ok(C) => C,
            Err(ERR) => {
                LogError("SUGGEST", &format!("Failed to fetch channels: {ERR:?}"));
                ReplyEphemeral(
                    CTX,
                    INTERACTION,
                    0xDC143C,
                    "Could not fetch server channels.",
                )
                .await;
                return;
            }
        };

        let Some((SUGGESTIONS_ID, _)) = CHANNELS
            .into_iter()
            .find(|(_, CH)| CH.kind == ChannelType::Text && CH.name == "suggestions")
        else {
            ReplyEphemeral(
                CTX,
                INTERACTION,
                0xDC143C,
                "`suggestions` channel does not exist! Please create a text channel named `suggestions`.",
            )
            .await;
            return;
        };

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title("New Suggestion")
            .description(format!("{EMBED_DIVIDER}\n{SUGGESTION}"))
            .footer(CreateEmbedFooter::new(format!(
                "Suggested by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        let SENT_MSG = match SUGGESTIONS_ID
            .send_message(&CTX.http, CreateMessage::new().embed(EMBED))
            .await
        {
            Ok(M) => M,
            Err(ERR) => {
                LogError("SUGGEST", &format!("Failed to send suggestion: {ERR:?}"));
                ReplyEphemeral(
                    CTX,
                    INTERACTION,
                    0xDC143C,
                    "Failed to post suggestion in `#suggestions`.",
                )
                .await;
                return;
            }
        };

        let _ = SENT_MSG.react(&CTX.http, '✅').await;
        let _ = SENT_MSG.react(&CTX.http, '❎').await;

        ReplyEphemeral(
            CTX,
            INTERACTION,
            THEME_COLOR,
            &format!("Your suggestion has been posted in <#{SUGGESTIONS_ID}>!"),
        )
        .await;
    })
}
