use std::sync::OnceLock;
use std::time::Duration;

use serenity::builder::{CreateEmbed, EditInteractionResponse};
use serenity::model::application::CommandInteraction;
use serenity::model::id::{ChannelId, GuildId, UserId};
use serenity::model::Timestamp;
use serenity::prelude::Context;
use songbird::typemap::TypeMapKey;

use rdbrot::{LogError, MakeEmbed, THEME_COLOR};

pub const EMBED_DIVIDER: &str = "────────────────────────────";

static HTTP_CLIENT: OnceLock<reqwest::Client> = OnceLock::new();

pub struct TrackMeta {
    pub title: String,
    pub url: Option<String>,
    pub duration: Option<Duration>,
    pub requester: String,
}

impl TypeMapKey for TrackMeta {
    type Value = TrackMeta;
}

pub fn HttpClient() -> reqwest::Client {
    HTTP_CLIENT.get_or_init(reqwest::Client::new).clone()
}

pub fn UserVoiceChannel(CTX: &Context, GUILD_ID: GuildId, USER_ID: UserId) -> Option<ChannelId> {
    let GUILD = CTX.cache.guild(GUILD_ID)?;
    GUILD
        .voice_states
        .get(&USER_ID)
        .and_then(|VS| VS.channel_id)
}

pub fn FormatDuration(DUR: Option<Duration>) -> String {
    let Some(D) = DUR else {
        return String::from("Live / Unknown");
    };
    let TOTAL = D.as_secs();
    let HOURS = TOTAL / 3600;
    let MINS = (TOTAL % 3600) / 60;
    let SECS = TOTAL % 60;
    if HOURS > 0 {
        format!("{HOURS}:{MINS:02}:{SECS:02}")
    } else {
        format!("{MINS}:{SECS:02}")
    }
}

pub async fn ReplyError(CTX: &Context, INTERACTION: &CommandInteraction, TAG: &str, MSG: &str) {
    let EMBED = MakeEmbed(MSG).color(0xDC143C).timestamp(Timestamp::now());
    if let Err(ERR) = INTERACTION
        .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
        .await
    {
        LogError(TAG, &format!("Error sending error response: {ERR:?}"));
    }
}

pub async fn ReplyEmbed(
    CTX: &Context,
    INTERACTION: &CommandInteraction,
    TAG: &str,
    EMBED: CreateEmbed,
) {
    if let Err(ERR) = INTERACTION
        .edit_response(&CTX.http, EditInteractionResponse::new().embed(EMBED))
        .await
    {
        LogError(TAG, &format!("Error sending response: {ERR:?}"));
    }
}

pub fn MusicEmbed(CTX: &Context, TITLE: &str, DESC: String) -> CreateEmbed {
    let (BOT_NAME, BOT_AVATAR) = {
        let BOT = CTX.cache.current_user();
        (BOT.name.clone(), BOT.face())
    };
    CreateEmbed::new()
        .color(THEME_COLOR)
        .title(TITLE)
        .description(format!("{EMBED_DIVIDER}\n{DESC}"))
        .thumbnail(BOT_AVATAR)
        .footer(serenity::builder::CreateEmbedFooter::new(format!("{BOT_NAME} Music")))
        .timestamp(Timestamp::now())
}

macro_rules! RegisterCommands {
    ($($CMD:ident),* $(,)?) => {
        $(pub mod $CMD;)*

        pub fn AllCommands() -> Vec<rdbrot::Command> {
            vec![$($CMD::init()),*]
        }
    };
}

RegisterCommands!(
    join,
    leave,
    play,
    stop,
    skip,
    pause,
    resume,
    queue,
    volume,
    loop_cmd,
);
