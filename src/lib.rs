#![allow(non_snake_case)]

use std::env;
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::OnceLock;

use colorized::{Color, Colors};
use serenity::builder::{CreateCommand, CreateEmbed};
use serenity::model::application::CommandInteraction;
use serenity::model::channel::Message;
use serenity::model::id::{ApplicationId, ChannelId, UserId};
use serenity::prelude::{Context, GatewayIntents};

pub const DEFAULT_PREFIX: &str = "!";
pub const THEME_COLOR: u32 = 0x00f2ff;
const LOG_DIVIDER: &str = "──────────────────────────────────────────────────";

pub type CommandFuture<'a> = Pin<Box<dyn Future<Output = ()> + Send + 'a>>;
pub type CommandHandler = for<'a> fn(&'a Context, &'a Message) -> CommandFuture<'a>;
pub type SlashHandler = for<'a> fn(&'a Context, &'a CommandInteraction) -> CommandFuture<'a>;

#[derive(Clone, Copy)]
pub struct Command {
    pub name: &'static str,
    pub description: &'static str,
    pub callname: &'static str,
    pub handler: CommandHandler,
    pub slash_handler: SlashHandler,
    pub register: Option<fn(CreateCommand) -> CreateCommand>,
}

static GLOBAL_SETTINGS: OnceLock<Settings> = OnceLock::new();
static GLOBAL_COMMANDS: OnceLock<Vec<Command>> = OnceLock::new();

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsError {
    MissingToken,
    InvalidEnv { name: &'static str, value: String },
    InvalidArg(&'static str),
    AlreadyInitialized,
}

impl fmt::Display for SettingsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingToken => {
                write!(f, "missing bot token: pass --token \"<TOKEN>\" or set DISCORD_TOKEN")
            }
            Self::InvalidEnv {
                name: NAME,
                value: VALUE,
            } => write!(f, "invalid value for environment variable {NAME}: {VALUE:?}"),
            Self::InvalidArg(MSG) => write!(f, "invalid argument: {MSG}"),
            Self::AlreadyInitialized => write!(f, "global state has already been initialized"),
        }
    }
}

impl std::error::Error for SettingsError {}

#[derive(Debug, Clone)]
pub struct Settings {
    pub token: String,
    pub prefix: String,
    pub application_id: Option<ApplicationId>,
    pub owner_id: Option<UserId>,
    pub intents: GatewayIntents,
}

impl Settings {
    pub fn FromEnv() -> Result<Self, SettingsError> {
        let TOKEN = ParseTokenFromArgs(env::args().skip(1))?
            .or_else(|| env::var("DISCORD_TOKEN").ok().filter(|V| !V.trim().is_empty()))
            .ok_or(SettingsError::MissingToken)?;

        let PREFIX = env::var("COMMAND_PREFIX")
            .ok()
            .filter(|V| !V.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_PREFIX.to_owned());

        let APPLICATION_ID =
            ParseOptionalU64(env::var("APPLICATION_ID").ok(), "APPLICATION_ID")?
                .map(ApplicationId::new);

        let OWNER_ID =
            ParseOptionalU64(env::var("OWNER_ID").ok(), "OWNER_ID")?.map(UserId::new);

        let INTENTS = GatewayIntents::GUILD_MESSAGES
            | GatewayIntents::DIRECT_MESSAGES
            | GatewayIntents::MESSAGE_CONTENT;

        Ok(Self {
            token: TOKEN,
            prefix: PREFIX,
            application_id: APPLICATION_ID,
            owner_id: OWNER_ID,
            intents: INTENTS,
        })
    }
}

fn ParseTokenFromArgs<I>(ARGS: I) -> Result<Option<String>, SettingsError>
where
    I: IntoIterator<Item = String>,
{
    let mut iter = ARGS.into_iter();
    while let Some(ARG) = iter.next() {
        if ARG == "--token" {
            let VALUE = iter
                .next()
                .filter(|V| !V.trim().is_empty())
                .ok_or(SettingsError::InvalidArg("--token requires a non-empty value"))?;
            return Ok(Some(VALUE));
        }
        if let Some(VALUE) = ARG.strip_prefix("--token=") {
            if VALUE.trim().is_empty() {
                return Err(SettingsError::InvalidArg("--token requires a non-empty value"));
            }
            return Ok(Some(VALUE.to_owned()));
        }
    }
    Ok(None)
}

fn ParseOptionalU64(RAW: Option<String>, NAME: &'static str) -> Result<Option<u64>, SettingsError> {
    match RAW {
        Some(VALUE) if !VALUE.trim().is_empty() => VALUE
            .trim()
            .parse::<u64>()
            .map(Some)
            .map_err(|_| SettingsError::InvalidEnv {
                name: NAME,
                value: VALUE,
            }),
        _ => Ok(None),
    }
}

pub fn InitSettings() -> Result<&'static Settings, SettingsError> {
    let SETTINGS = Settings::FromEnv()?;
    GLOBAL_SETTINGS
        .set(SETTINGS)
        .map_err(|_| SettingsError::AlreadyInitialized)?;
    Ok(GLOBAL_SETTINGS.get().expect("global settings just initialized"))
}

pub fn GetSettings() -> &'static Settings {
    GLOBAL_SETTINGS
        .get()
        .expect("global settings must be initialized with InitSettings() first")
}

pub fn InitCommands(COMMANDS: Vec<Command>) -> Result<&'static [Command], SettingsError> {
    GLOBAL_COMMANDS
        .set(COMMANDS)
        .map_err(|_| SettingsError::AlreadyInitialized)?;
    Ok(GetCommands())
}

pub fn GetCommands() -> &'static [Command] {
    GLOBAL_COMMANDS
        .get()
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

pub fn FindCommand(CALLNAME: &str) -> Option<&'static Command> {
    GetCommands()
        .iter()
        .find(|CMD| CMD.callname.eq_ignore_ascii_case(CALLNAME))
}

pub fn MakeEmbed(DESCRIPTION: impl Into<String>) -> CreateEmbed {
    CreateEmbed::new().color(THEME_COLOR).description(DESCRIPTION)
}

pub fn LogDivider() {
    println!("{}", LOG_DIVIDER.color(Colors::BrightBlackFg));
}

pub fn LogCommand(
    KIND: &str,
    COMMAND: &str,
    USER: &str,
    USER_ID: UserId,
    CHANNEL_ID: ChannelId,
) {
    let TAG = format!("[{KIND}]").color(Colors::BrightCyanFg);
    let CMD_STR = COMMAND.color(Colors::BrightGreenFg);
    let USER_STR = format!("{USER} ({USER_ID})").color(Colors::BrightYellowFg);
    let CHAN_STR = format!("{CHANNEL_ID}").color(Colors::BrightBlackFg);
    println!("{TAG} {CMD_STR} executed by {USER_STR} in channel {CHAN_STR}");
    LogDivider();
}

pub fn LogInfo(TAG: &str, MSG: &str) {
    println!("{} {}", format!("[{TAG}]").color(Colors::BrightGreenFg), MSG);
    LogDivider();
}

pub fn LogError(TAG: &str, MSG: &str) {
    eprintln!(
        "{} {}",
        format!("[{TAG}]").color(Colors::BrightRedFg),
        MSG.color(Colors::RedFg)
    );
    LogDivider();
}
