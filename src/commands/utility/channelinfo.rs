use serenity::builder::{
    CreateCommand, CreateCommandOption, CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter,
    EditInteractionResponse,
};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::channel::Channel;
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError, MakeEmbed, THEME_COLOR};

const EMBED_DIVIDER: &str = "────────────────────────────";

pub fn init() -> Command {
    Command {
        name: "Channel Info",
        description: "Shows information about the current or specified channel",
        callname: "channelinfo",
        category: "Utility",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: Some(RegisterSlash),
    }
}

fn RegisterSlash(CMD: CreateCommand) -> CreateCommand {
    CMD.add_option(
        CreateCommandOption::new(
            CommandOptionType::Channel,
            "channel",
            "Channel to inspect (defaults to current channel)",
        )
        .required(false),
    )
}

async fn ReplyError(CTX: &Context, INTERACTION: &CommandInteraction, MSG: &str) {
    let EMBED = MakeEmbed(MSG).color(0xDC143C).timestamp(Timestamp::now());
    if let Err(ERR) = INTERACTION
        .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
        .await
    {
        LogError("CHANNELINFO", &format!("Error sending error response: {ERR:?}"));
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("CHANNELINFO", &format!("Failed to defer /channelinfo: {ERR:?}"));
            return;
        }

        let TARGET_ID = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "channel")
            .and_then(|OPT| OPT.value.as_channel_id())
            .unwrap_or(INTERACTION.channel_id);

        let Channel::Guild(CH) = (match TARGET_ID.to_channel(&CTX.http).await {
            Ok(C) => C,
            Err(ERR) => {
                LogError("CHANNELINFO", &format!("Failed to fetch channel {TARGET_ID}: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "Could not fetch channel information.").await;
                return;
            }
        }) else {
            ReplyError(CTX, INTERACTION, "This command only supports server channels.").await;
            return;
        };

        let TOPIC = CH
            .topic
            .as_deref()
            .filter(|T| !T.trim().is_empty())
            .unwrap_or("None");
        let SLOWMODE = CH
            .rate_limit_per_user
            .filter(|&S| S > 0)
            .map(|S| format!("{S}s"))
            .unwrap_or_else(|| String::from("Off"));
        let NSFW = if CH.nsfw { "Yes" } else { "No" };
        let CREATED_TS = format!("<t:{}:D>", CH.id.created_at().unix_timestamp());

        let EMBED = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title(format!("#{}", CH.name))
            .description(EMBED_DIVIDER)
            .field("❯ Channel ID", CH.id.to_string(), true)
            .field("❯ Type", format!("{:?}", CH.kind), true)
            .field("❯ Created", CREATED_TS, true)
            .field("❯ Slowmode", SLOWMODE, true)
            .field("❯ NSFW", NSFW, true)
            .field("❯ Topic", TOPIC, false)
            .footer(CreateEmbedFooter::new(format!(
                "Requested by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        if let Err(ERR) = INTERACTION
            .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
            .await
        {
            LogError("CHANNELINFO", &format!("Error responding to /channelinfo: {ERR:?}"));
        }
    })
}
