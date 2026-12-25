use std::collections::HashSet;
use std::process::{Command as StdCommand, Stdio};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use serenity::async_trait;
use serenity::builder::{CreateEmbed, EditInteractionResponse};
use serenity::model::application::CommandInteraction;
use serenity::model::id::{ChannelId, GuildId, UserId};
use serenity::model::Timestamp;
use serenity::prelude::Context;
use songbird::events::{Event, EventContext, EventHandler as VoiceEventHandler, TrackEvent};
use songbird::input::{AudioStream, AudioStreamError, ChildContainer, Compose, Input, LiveInput};
use songbird::tracks::{PlayMode, Track};
use songbird::{Call, Songbird};
use symphonia::core::io::MediaSource;

use rdbrot::{LogError, MakeEmbed, THEME_COLOR};

pub const EMBED_DIVIDER: &str = "────────────────────────────";

static HTTP_CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
static QUEUE_LOOP_GUILDS: OnceLock<Mutex<HashSet<GuildId>>> = OnceLock::new();

#[derive(Clone)]
pub struct TrackMeta {
    pub title: String,
    pub url: Option<String>,
    pub duration: Option<Duration>,
    pub requester: String,
    pub stream_target: String,
}

pub struct YtDlpPipeSource {
    pub target: String,
}

#[async_trait]
impl Compose for YtDlpPipeSource {
    fn create(&mut self) -> Result<AudioStream<Box<dyn MediaSource>>, AudioStreamError> {
        let CHILD = StdCommand::new("yt-dlp")
            .args([
                "-f",
                "bestaudio",
                "--no-playlist",
                "--quiet",
                "--no-warnings",
                "-o",
                "-",
                &self.target,
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|E| AudioStreamError::Fail(Box::new(E)))?;

        match Input::from(ChildContainer::from(CHILD)) {
            Input::Live(LiveInput::Raw(STREAM), _) => Ok(STREAM),
            _ => Err(AudioStreamError::Unsupported),
        }
    }

    async fn create_async(
        &mut self,
    ) -> Result<AudioStream<Box<dyn MediaSource>>, AudioStreamError> {
        Err(AudioStreamError::Unsupported)
    }

    fn should_create_async(&self) -> bool {
        false
    }
}

struct TrackErrorNotifier;

#[async_trait]
impl VoiceEventHandler for TrackErrorNotifier {
    async fn act(&self, CTX: &EventContext<'_>) -> Option<Event> {
        if let EventContext::Track(TRACK_LIST) = CTX {
            for (STATE, HANDLE) in *TRACK_LIST {
                LogError(
                    "TRACK",
                    &format!("Track {:?} encountered error: {:?}", HANDLE.uuid(), STATE.playing),
                );
            }
        }
        None
    }
}

struct QueueLoopHandler {
    guild_id: GuildId,
    manager: Arc<Songbird>,
}

#[async_trait]
impl VoiceEventHandler for QueueLoopHandler {
    async fn act(&self, CTX: &EventContext<'_>) -> Option<Event> {
        if !IsQueueLooping(self.guild_id) {
            return None;
        }
        if let EventContext::Track(TRACK_LIST) = CTX {
            for (STATE, HANDLE) in *TRACK_LIST {
                if STATE.playing != PlayMode::End {
                    continue;
                }
                let Some(HANDLER_LOCK) = self.manager.get(self.guild_id) else {
                    continue;
                };
                let META = (*HANDLE.data::<TrackMeta>()).clone();
                let mut handler = HANDLER_LOCK.lock().await;
                let _ = EnqueueLazyTrack(
                    &mut handler,
                    self.guild_id,
                    Arc::clone(&self.manager),
                    META,
                )
                .await;
            }
        }
        None
    }
}

pub fn IsQueueLooping(GUILD_ID: GuildId) -> bool {
    let SET = QUEUE_LOOP_GUILDS.get_or_init(|| Mutex::new(HashSet::new()));
    SET.lock()
        .map(|GUARD| GUARD.contains(&GUILD_ID))
        .unwrap_or(false)
}

pub fn SetQueueLoop(GUILD_ID: GuildId, ENABLED: bool) {
    let SET = QUEUE_LOOP_GUILDS.get_or_init(|| Mutex::new(HashSet::new()));
    if let Ok(mut guard) = SET.lock() {
        if ENABLED {
            guard.insert(GUILD_ID);
        } else {
            guard.remove(&GUILD_ID);
        }
    }
}

pub async fn EnqueueLazyTrack(
    HANDLER: &mut Call,
    GUILD_ID: GuildId,
    MANAGER: Arc<Songbird>,
    META: TrackMeta,
) -> usize {
    let SOURCE = YtDlpPipeSource {
        target: META.stream_target.clone(),
    };
    let TRACK = Track::new_with_data(Input::Lazy(Box::new(SOURCE)), Arc::new(META));
    let HANDLE = HANDLER.enqueue(TRACK).await;
    let _ = HANDLE.add_event(Event::Track(TrackEvent::Error), TrackErrorNotifier);
    let _ = HANDLE.add_event(
        Event::Track(TrackEvent::End),
        QueueLoopHandler {
            guild_id: GUILD_ID,
            manager: MANAGER,
        },
    );
    HANDLER.queue().len()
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
    play,
    stop,
    skip,
    pause,
    resume,
    queue,
    volume,
    loop_cmd,
    disconnect,
    nowplaying,
    shuffle,
    lyrics,
    remove,
);
