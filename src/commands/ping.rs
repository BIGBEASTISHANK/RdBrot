use std::time::Instant;

use serenity::builder::{
    CreateInteractionResponse, CreateInteractionResponseMessage, EditInteractionResponse,
    EditMessage,
};
use serenity::model::application::CommandInteraction;
use serenity::model::channel::Message;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture};

pub fn init() -> Command {
    Command {
        name: "Ping",
        description: "Shows the server latency",
        callname: "ping",
        handler: Run,
        slash_handler: RunSlash,
    }
}

fn Run<'a>(CTX: &'a Context, MSG: &'a Message) -> CommandFuture<'a> {
    Box::pin(async move {
        let START = Instant::now();
        let mut sentMsg = match MSG.channel_id.say(&CTX.http, "Pinging...").await {
            Ok(M) => M,
            Err(ERR) => {
                eprintln!("Error sending message: {ERR:?}");
                return;
            }
        };

        let LATENCY_MS = START.elapsed().as_millis();
        if let Err(ERR) = sentMsg
            .edit(
                &CTX.http,
                EditMessage::new().content(format!("Latency: {LATENCY_MS}ms")),
            )
            .await
        {
            eprintln!("Error editing message: {ERR:?}");
        }
    })
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        let START = Instant::now();
        let DATA = CreateInteractionResponseMessage::new().content("Pinging...");
        let RESPONSE = CreateInteractionResponse::Message(DATA);

        if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
            eprintln!("Error responding to slash command: {ERR:?}");
            return;
        }

        let LATENCY_MS = START.elapsed().as_millis();
        if let Err(ERR) = INTERACTION
            .edit_response(
                &CTX.http,
                EditInteractionResponse::new().content(format!("Latency: {LATENCY_MS}ms")),
            )
            .await
        {
            eprintln!("Error editing slash response: {ERR:?}");
        }
    })
}
