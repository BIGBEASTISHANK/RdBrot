use std::time::Instant;

use serenity::builder::{
    CreateInteractionResponse, CreateInteractionResponseMessage, EditInteractionResponse,
};
use serenity::model::application::CommandInteraction;
use serenity::model::permissions::Permissions;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError, MakeEmbed};

pub fn init() -> Command {
    Command {
        name: "Ping",
        description: "Shows the server latency",
        callname: "ping",
        category: "Utility",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: None,
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        let START = Instant::now();
        let DATA = CreateInteractionResponseMessage::new()
            .embed(MakeEmbed("Finding Bot ping..."));
        let RESPONSE = CreateInteractionResponse::Message(DATA);

        if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
            LogError("PING", &format!("Error responding to slash command: {ERR:?}"));
            return;
        }

        let LATENCY_MS = START.elapsed().as_millis();
        let UPDATED = EditInteractionResponse::new()
            .embed(MakeEmbed(format!("Latency: {LATENCY_MS}ms")));
        if let Err(ERR) = INTERACTION.edit_response(&CTX.http, UPDATED).await {
            LogError("PING", &format!("Error editing slash response: {ERR:?}"));
        }
    })
}
