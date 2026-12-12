#![allow(non_snake_case)]

mod commands;
mod help;

use serenity::all::Command as SerenityCommand;
use serenity::async_trait;
use serenity::builder::{
    CreateCommand, CreateInteractionResponse, CreateInteractionResponseMessage,
};
use serenity::model::application::{CommandInteraction, Interaction};
use serenity::model::gateway::Ready;
use serenity::model::Timestamp;
use serenity::prelude::*;
use songbird::SerenityInit;

use rdbrot::{
    Command, FindCommand, GetCommands, GetSettings, InitCommands, InitSettings, InitUptime,
    LogCommand, LogError, LogInfo, MakeEmbed, PrintCliHelp, PrintCliVersion, SettingsError,
};

struct BotHandler;

#[async_trait]
impl EventHandler for BotHandler {
    async fn interaction_create(&self, CTX: Context, INTERACTION: Interaction) {
        match INTERACTION {
            Interaction::Command(CMD_INTERACTION) => {
                if let Some(CMD) = FindCommand(&CMD_INTERACTION.data.name) {
                    if !CheckCommandPermissions(&CTX, &CMD_INTERACTION, CMD).await {
                        return;
                    }
                    LogCommand(
                        "SLASH",
                        &format!("/{}", CMD.callname),
                        &CMD_INTERACTION.user.name,
                        CMD_INTERACTION.user.id,
                        CMD_INTERACTION.channel_id,
                    );
                    (CMD.slash_handler)(&CTX, &CMD_INTERACTION).await;
                }
            }
            Interaction::Component(COMP_INTERACTION) => {
                let CUSTOM_ID = COMP_INTERACTION.data.custom_id.as_str();
                if let Some(PAGE_STR) = CUSTOM_ID
                    .strip_prefix("queue_prev:")
                    .or_else(|| CUSTOM_ID.strip_prefix("queue_next:"))
                {
                    if let Ok(PAGE) = PAGE_STR.parse::<usize>() {
                        commands::music::queue::HandlePagination(&CTX, &COMP_INTERACTION, PAGE)
                            .await;
                    }
                }
            }
            _ => {}
        }
    }

    async fn ready(&self, CTX: Context, READY: Ready) {
        LogInfo("READY", &format!("{} is connected!", READY.user.name));

        let SLASH_COMMANDS: Vec<CreateCommand> = GetCommands()
            .iter()
            .map(|CMD| {
                let mut base = CreateCommand::new(CMD.callname).description(CMD.description);
                if !CMD.permissions.is_empty() {
                    base = base
                        .default_member_permissions(CMD.permissions)
                        .dm_permission(false);
                }
                match CMD.register {
                    Some(REGISTER) => REGISTER(base),
                    None => base,
                }
            })
            .collect();
        let COUNT = SLASH_COMMANDS.len();

        if let Err(ERR) = SerenityCommand::set_global_commands(&CTX.http, SLASH_COMMANDS).await {
            LogError("SLASH", &format!("Failed to register slash commands: {ERR:?}"));
        } else {
            LogInfo("SLASH", &format!("Registered {COUNT} global command(s)"));
        }
    }
}

async fn CheckCommandPermissions(
    CTX: &Context,
    INTERACTION: &CommandInteraction,
    CMD: &Command,
) -> bool {
    if CMD.permissions.is_empty() {
        return true;
    }

    if INTERACTION.guild_id.is_none() {
        SendPermissionDenied(CTX, INTERACTION, "This command can only be used in a server.").await;
        return false;
    }

    let HAS_PERM = INTERACTION
        .member
        .as_ref()
        .and_then(|M| M.permissions)
        .is_some_and(|P| P.contains(CMD.permissions));

    if !HAS_PERM {
        SendPermissionDenied(
            CTX,
            INTERACTION,
            "You do not have permission to use this command.",
        )
        .await;
        return false;
    }

    let BOT_HAS_PERM = INTERACTION
        .app_permissions
        .is_none_or(|P| P.contains(CMD.permissions));

    if !BOT_HAS_PERM {
        SendPermissionDenied(
            CTX,
            INTERACTION,
            "I do not have the required permissions to run this command.",
        )
        .await;
        return false;
    }

    true
}

async fn SendPermissionDenied(CTX: &Context, INTERACTION: &CommandInteraction, MSG: &str) {
    let EMBED = MakeEmbed(MSG).color(0xDC143C).timestamp(Timestamp::now());
    let RESPONSE = CreateInteractionResponse::Message(
        CreateInteractionResponseMessage::new()
            .embed(EMBED)
            .ephemeral(true),
    );
    if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
        LogError("PERM", &format!("Error sending permission error: {ERR:?}"));
    }
}

async fn BuildClient() -> Result<Client, serenity::Error> {
    let SETTINGS = GetSettings();
    let mut clientBuilder = Client::builder(&SETTINGS.token, SETTINGS.intents)
        .event_handler(BotHandler)
        .register_songbird();

    if let Some(APP_ID) = SETTINGS.application_id {
        clientBuilder = clientBuilder.application_id(APP_ID);
    }

    clientBuilder.await
}

#[tokio::main]
async fn main() {
    InitUptime();

    if let Err(ERR) = InitSettings() {
        if ERR == SettingsError::HelpRequested {
            PrintCliHelp();
            return;
        }
        if ERR == SettingsError::VersionRequested {
            PrintCliVersion();
            return;
        }
        LogError("INIT", &format!("Failed to initialize settings: {ERR}"));
        std::process::exit(1);
    }

    let mut allCommands = vec![help::init()];
    allCommands.extend(commands::AllCommands());

    if let Err(ERR) = InitCommands(allCommands) {
        LogError("INIT", &format!("Failed to initialize commands: {ERR}"));
        std::process::exit(1);
    }

    let mut client = match BuildClient().await {
        Ok(CLIENT) => CLIENT,
        Err(ERR) => {
            LogError("CLIENT", &format!("Error creating client: {ERR:?}"));
            std::process::exit(1);
        }
    };

    if let Err(ERR) = client.start().await {
        LogError("CLIENT", &format!("Client error: {ERR:?}"));
        std::process::exit(1);
    }
}
