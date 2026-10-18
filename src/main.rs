#![allow(non_snake_case)]

mod commands;
mod help;

use serenity::all::Command as SerenityCommand;
use serenity::async_trait;
use serenity::builder::CreateCommand;
use serenity::model::application::Interaction;
use serenity::model::gateway::Ready;
use serenity::prelude::*;

use rdbrot::{
    FindCommand, GetCommands, GetSettings, InitCommands, InitSettings, LogCommand, LogError,
    LogInfo, PrintCliHelp, PrintCliVersion, SettingsError,
};

struct BotHandler;

#[async_trait]
impl EventHandler for BotHandler {
    async fn interaction_create(&self, CTX: Context, INTERACTION: Interaction) {
        if let Interaction::Command(CMD_INTERACTION) = INTERACTION {
            if let Some(CMD) = FindCommand(&CMD_INTERACTION.data.name) {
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
    }

    async fn ready(&self, CTX: Context, READY: Ready) {
        LogInfo("READY", &format!("{} is connected!", READY.user.name));

        let SLASH_COMMANDS: Vec<CreateCommand> = GetCommands()
            .iter()
            .map(|CMD| {
                let BASE = CreateCommand::new(CMD.callname).description(CMD.description);
                match CMD.register {
                    Some(REGISTER) => REGISTER(BASE),
                    None => BASE,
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

async fn BuildClient() -> Result<Client, serenity::Error> {
    let SETTINGS = GetSettings();
    let mut clientBuilder = Client::builder(&SETTINGS.token, SETTINGS.intents)
        .event_handler(BotHandler);

    if let Some(APP_ID) = SETTINGS.application_id {
        clientBuilder = clientBuilder.application_id(APP_ID);
    }

    clientBuilder.await
}

#[tokio::main]
async fn main() {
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
