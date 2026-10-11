#![allow(non_snake_case)]

mod commands;

use serenity::async_trait;
use serenity::model::channel::Message;
use serenity::model::gateway::Ready;
use serenity::prelude::*;

use rdbrot::{FindCommand, GetSettings, InitCommands, InitSettings};

struct BotHandler;

#[async_trait]
impl EventHandler for BotHandler {
    async fn message(&self, CTX: Context, MSG: Message) {
        if MSG.author.bot {
            return;
        }

        let SETTINGS = GetSettings();
        let CONTENT = MSG.content.trim();

        let Some(REST) = CONTENT.strip_prefix(&SETTINGS.prefix) else {
            return;
        };

        let Some(CALLNAME) = REST.split_whitespace().next() else {
            return;
        };

        if let Some(CMD) = FindCommand(CALLNAME) {
            (CMD.handler)(&CTX, &MSG).await;
        }
    }

    async fn ready(&self, _: Context, READY: Ready) {
        println!("{} is connected!", READY.user.name);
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
        eprintln!("Failed to initialize settings: {ERR}");
        std::process::exit(1);
    }

    if let Err(ERR) = InitCommands(commands::AllCommands()) {
        eprintln!("Failed to initialize commands: {ERR}");
        std::process::exit(1);
    }

    let mut client = match BuildClient().await {
        Ok(CLIENT) => CLIENT,
        Err(ERR) => {
            eprintln!("Error creating client: {ERR:?}");
            std::process::exit(1);
        }
    };

    if let Err(ERR) = client.start().await {
        eprintln!("Client error: {ERR:?}");
        std::process::exit(1);
    }
}
