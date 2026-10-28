use serenity::builder::{
    CreateCommand, CreateCommandOption, CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter,
    EditInteractionResponse,
};
use serenity::model::application::{CommandInteraction, CommandOptionType};
use serenity::model::permissions::Permissions;
use serenity::model::Timestamp;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError, MakeEmbed, THEME_COLOR};

const EMBED_DIVIDER: &str = "────────────────────────────";

pub fn init() -> Command {
    Command {
        name: "Whois",
        description: "Shows detailed information about a user",
        callname: "whois",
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
            "User to inspect (defaults to you)",
        )
        .required(false),
    )
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("WHOIS", &format!("Failed to defer /whois: {ERR:?}"));
            return;
        }

        let TARGET_ID = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "user")
            .and_then(|OPT| OPT.value.as_user_id())
            .unwrap_or(INTERACTION.user.id);

        let MEMBER = match INTERACTION.guild_id {
            Some(GUILD_ID) => GUILD_ID.member(&CTX.http, TARGET_ID).await.ok(),
            None => None,
        };

        let TARGET_USER = if let Some(ref M) = MEMBER {
            M.user.clone()
        } else if TARGET_ID == INTERACTION.user.id {
            INTERACTION.user.clone()
        } else {
            match TARGET_ID.to_user(&CTX.http).await {
                Ok(U) => U,
                Err(ERR) => {
                    LogError("WHOIS", &format!("Failed to fetch user {TARGET_ID}: {ERR:?}"));
                    let EMBED = MakeEmbed("Could not find that user.")
                        .color(0xDC143C)
                        .timestamp(Timestamp::now());
                    if let Err(ERR) = INTERACTION
                        .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
                        .await
                    {
                        LogError("WHOIS", &format!("Error responding to /whois: {ERR:?}"));
                    }
                    return;
                }
            }
        };

        let ACCOUNT_TYPE = if TARGET_USER.bot { "Bot" } else { "Human" };
        let CREATED_TS = format!("<t:{}:D>", TARGET_USER.created_at().unix_timestamp());

        let mut embed = CreateEmbed::new()
            .color(THEME_COLOR)
            .author(
                CreateEmbedAuthor::new(&TARGET_USER.name).icon_url(TARGET_USER.face()),
            )
            .title("User Information")
            .description(EMBED_DIVIDER)
            .thumbnail(TARGET_USER.face())
            .field("❯ User ID", TARGET_USER.id.to_string(), true)
            .field("❯ Account Type", ACCOUNT_TYPE, true)
            .field("❯ Created", CREATED_TS, true);

        if let Some(ref M) = MEMBER {
            if let Some(JOINED) = M.joined_at {
                embed = embed.field(
                    "❯ Joined Server",
                    format!("<t:{}:D>", JOINED.unix_timestamp()),
                    true,
                );
            }

            let NICKNAME = M.nick.as_deref().unwrap_or("None");
            embed = embed.field("❯ Nickname", NICKNAME, true);

            let ROLES = if M.roles.is_empty() {
                String::from("None")
            } else {
                M.roles
                    .iter()
                    .take(20)
                    .map(|R| format!("<@&{R}>"))
                    .collect::<Vec<String>>()
                    .join(" | ")
            };
            embed = embed.field("❯ Roles", ROLES, false);
        }

        embed = embed
            .footer(CreateEmbedFooter::new(format!(
                "Requested by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        if let Err(ERR) = INTERACTION
            .edit_response(&CTX.http, EditInteractionResponse::new().embed(embed))
            .await
        {
            LogError("WHOIS", &format!("Error responding to /whois: {ERR:?}"));
        }
    })
}
