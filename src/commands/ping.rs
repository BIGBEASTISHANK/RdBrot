use serenity::builder::{CreateInteractionResponse, CreateInteractionResponseMessage};
use serenity::model::application::CommandInteraction;
use serenity::model::channel::Message;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture};

pub fn init() -> Command {
    Command {
        name: "Ping",
        description: "Replies with Pong!",
        callname: "ping",
        handler: Run,
        slash_handler: RunSlash,
    }
}

fn Run<'a>(CTX: &'a Context, MSG: &'a Message) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = MSG.channel_id.say(&CTX.http, "Pong!").await {
            eprintln!("Error sending message: {ERR:?}");
        }
    })
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        let DATA = CreateInteractionResponseMessage::new().content("Pong!");
        let RESPONSE = CreateInteractionResponse::Message(DATA);
        if let Err(ERR) = INTERACTION.create_response(&CTX.http, RESPONSE).await {
            eprintln!("Error responding to slash command: {ERR:?}");
        }
    })
}
