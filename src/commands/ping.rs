use serenity::model::channel::Message;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture};

pub fn init() -> Command {
    Command {
        name: "Ping",
        description: "Replies with Pong!",
        callname: "ping",
        handler: Run,
    }
}

fn Run<'a>(CTX: &'a Context, MSG: &'a Message) -> CommandFuture<'a> {
    Box::pin(async move {
        if let Err(ERR) = MSG.channel_id.say(&CTX.http, "Pong!").await {
            eprintln!("Error sending message: {ERR:?}");
        }
    })
}
