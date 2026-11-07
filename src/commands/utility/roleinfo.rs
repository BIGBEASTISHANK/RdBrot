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
        name: "Role Info",
        description: "Shows detailed information about a server role",
        callname: "roleinfo",
        category: "Utility",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: Some(RegisterSlash),
    }
}

fn RegisterSlash(CMD: CreateCommand) -> CreateCommand {
    CMD.add_option(
        CreateCommandOption::new(
            CommandOptionType::Role,
            "role",
            "The role to inspect",
        )
        .required(true),
    )
}

async fn ReplyError(CTX: &Context, INTERACTION: &CommandInteraction, MSG: &str) {
    let EMBED = MakeEmbed(MSG).color(0xDC143C).timestamp(Timestamp::now());
    if let Err(ERR) = INTERACTION
        .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
        .await
    {
        LogError("ROLEINFO", &format!("Error sending error response: {ERR:?}"));
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = INTERACTION.defer(&CTX.http).await {
            LogError("ROLEINFO", &format!("Failed to defer /roleinfo: {ERR:?}"));
            return;
        }

        let Some(GUILD_ID) = INTERACTION.guild_id else {
            ReplyError(CTX, INTERACTION, "This command can only be used in a server.").await;
            return;
        };

        let Some(ROLE_ID) = INTERACTION
            .data
            .options
            .iter()
            .find(|OPT| OPT.name == "role")
            .and_then(|OPT| OPT.value.as_role_id())
        else {
            ReplyError(CTX, INTERACTION, "Please specify a valid role.").await;
            return;
        };

        let ROLES = match GUILD_ID.roles(&CTX.http).await {
            Ok(R) => R,
            Err(ERR) => {
                LogError("ROLEINFO", &format!("Failed to fetch roles: {ERR:?}"));
                ReplyError(CTX, INTERACTION, "Could not fetch server roles.").await;
                return;
            }
        };

        let Some(ROLE) = ROLES.get(&ROLE_ID) else {
            ReplyError(CTX, INTERACTION, "Role not found in this server.").await;
            return;
        };

        let COLOR_VAL = if ROLE.colour.0 == 0 {
            THEME_COLOR
        } else {
            ROLE.colour.0
        };
        let HEX_COLOR = format!("#{:06X}", ROLE.colour.0);
        let HOIST = if ROLE.hoist { "Yes" } else { "No" };
        let MENTIONABLE = if ROLE.mentionable { "Yes" } else { "No" };
        let CREATED_TS = format!("<t:{}:D>", ROLE.id.created_at().unix_timestamp());

        let EMBED = CreateEmbed::new()
            .color(COLOR_VAL)
            .author(
                CreateEmbedAuthor::new(&INTERACTION.user.name)
                    .icon_url(INTERACTION.user.face()),
            )
            .title(format!("Role: {}", ROLE.name))
            .description(EMBED_DIVIDER)
            .field("❯ Role ID", ROLE.id.to_string(), true)
            .field("❯ Color", HEX_COLOR, true)
            .field("❯ Position", ROLE.position.to_string(), true)
            .field("❯ Hoisted", HOIST, true)
            .field("❯ Mentionable", MENTIONABLE, true)
            .field("❯ Created", CREATED_TS, true)
            .footer(CreateEmbedFooter::new(format!(
                "Requested by {}",
                INTERACTION.user.name
            )))
            .timestamp(Timestamp::now());

        if let Err(ERR) = INTERACTION
            .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
            .await
        {
            LogError("ROLEINFO", &format!("Error responding to /roleinfo: {ERR:?}"));
        }
    })
}
