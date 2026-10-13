use std::time::Instant;

use serenity::builder::{
    CreateInteractionResponse, CreateInteractionResponseMessage, CreateMessage,
    EditInteractionResponse, EditMessage,
};
use serenity::model::application::CommandInteraction;
use serenity::model::channel::Message;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture, LogError, MakeEmbed};

pub fn init() -> Command {
    Command {
        name: "Ping",
        description: "Shows the server latency",
        callname: "ping",
        handler: Run,
        slash_handler: RunSlash,
        register: None,
    }
}

fn Run<'a>(CTX: &'a Context, MSG: &'a Message) -> CommandFuture<'a> {
    Box::pin(async move {
        let START = Instant::now();
        let INITIAL = CreateMessage::new().embed(MakeEmbed("Finding Bot ping..."));
        let mut sentMsg = match MSG.channel_id.send_message(&CTX.http, INITIAL).await {
            Ok(M) => M,
            Err(ERR) => {
                LogError("PING", &format!("Error sending message: {ERR:?}"));
                return;
            }
        };

        let LATENCY_MS = START.elapsed().as_millis();
        let UPDATED = EditMessage::new().embed(MakeEmbed(format!("Latency: {LATENCY_MS}ms")));
        if let Err(ERR) = sentMsg.edit(&CTX.http, UPDATED).await {
            LogError("PING", &format!("Error editing message: {ERR:?}"));
        }
    })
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
