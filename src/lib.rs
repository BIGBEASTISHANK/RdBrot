#![allow(non_snake_case)]

use std::collections::HashMap;
use std::env;
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use colorized::{Color, Colors};
use serenity::builder::{CreateCommand, CreateEmbed};
use serenity::model::application::CommandInteraction;
use serenity::model::guild::{Member, PartialGuild, Role};
use serenity::model::id::{ApplicationId, ChannelId, RoleId, UserId};
use serenity::model::permissions::Permissions;
use serenity::prelude::{Context, GatewayIntents};

pub const BOT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const THEME_COLOR: u32 = 0x00f2ff;
const LOG_DIVIDER: &str = "──────────────────────────────────────────────────";

pub type CommandFuture<'a> = Pin<Box<dyn Future<Output = ()> + Send + 'a>>;
pub type SlashHandler = for<'a> fn(&'a Context, &'a CommandInteraction) -> CommandFuture<'a>;

#[derive(Clone, Copy)]
pub struct Command {
    pub name: &'static str,
    pub description: &'static str,
    pub callname: &'static str,
    pub category: &'static str,
    pub permissions: Permissions,
    pub slash_handler: SlashHandler,
    pub register: Option<fn(CreateCommand) -> CreateCommand>,
}

static GLOBAL_SETTINGS: OnceLock<Settings> = OnceLock::new();
static GLOBAL_COMMANDS: OnceLock<Vec<Command>> = OnceLock::new();
static START_TIME: OnceLock<Instant> = OnceLock::new();

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsError {
    HelpRequested,
    VersionRequested,
    MissingToken,
    InvalidEnv { name: &'static str, value: String },
    InvalidArg(String),
    AlreadyInitialized,
}

impl fmt::Display for SettingsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HelpRequested => write!(f, "help requested"),
            Self::VersionRequested => write!(f, "version requested"),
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

#[derive(Default)]
struct CliArgs {
    token: Option<String>,
    application_id: Option<String>,
    owner_id: Option<String>,
    bug_report_channel_id: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Settings {
    pub token: String,
    pub application_id: Option<ApplicationId>,
    pub owner_id: Option<UserId>,
    pub bug_report_channel_id: Option<ChannelId>,
    pub intents: GatewayIntents,
}

impl Settings {
    pub fn FromEnv() -> Result<Self, SettingsError> {
        let CLI = ParseCliArgs(env::args().skip(1))?;

        let TOKEN = CLI
            .token
            .or_else(|| env::var("DISCORD_TOKEN").ok().filter(|V| !V.trim().is_empty()))
            .ok_or(SettingsError::MissingToken)?;

        let APPLICATION_ID = ParseOptionalU64(
            CLI.application_id.or_else(|| env::var("APPLICATION_ID").ok()),
            "APPLICATION_ID / --application-id",
        )?
        .map(ApplicationId::new);

        let OWNER_ID = ParseOptionalU64(
            CLI.owner_id.or_else(|| env::var("OWNER_ID").ok()),
            "OWNER_ID / --owner-id",
        )?
        .map(UserId::new);

        let BUG_REPORT_CHANNEL_ID = ParseOptionalU64(
            CLI.bug_report_channel_id
                .or_else(|| env::var("BUG_REPORT_CHANNEL_ID").ok()),
            "BUG_REPORT_CHANNEL_ID / --bug-report-channel",
        )?
        .map(ChannelId::new);

        let INTENTS = GatewayIntents::GUILDS | GatewayIntents::GUILD_VOICE_STATES;

        Ok(Self {
            token: TOKEN,
            application_id: APPLICATION_ID,
            owner_id: OWNER_ID,
            bug_report_channel_id: BUG_REPORT_CHANNEL_ID,
            intents: INTENTS,
        })
    }
}

fn ReadFlagValue<I>(ITER: &mut I, FLAG: &str) -> Result<String, SettingsError>
where
    I: Iterator<Item = String>,
{
    ITER.next()
        .filter(|V| !V.trim().is_empty())
        .ok_or_else(|| SettingsError::InvalidArg(format!("{FLAG} requires a non-empty value")))
}

fn ParseCliArgs<I>(ARGS: I) -> Result<CliArgs, SettingsError>
where
    I: IntoIterator<Item = String>,
{
    let mut cli = CliArgs::default();
    let mut iter = ARGS.into_iter();

    while let Some(ARG) = iter.next() {
        if ARG == "--help" || ARG == "-h" {
            return Err(SettingsError::HelpRequested);
        } else if ARG == "--version" || ARG == "-v" || ARG == "-V" {
            return Err(SettingsError::VersionRequested);
        } else if ARG == "--token" {
            cli.token = Some(ReadFlagValue(&mut iter, "--token")?);
        } else if let Some(VALUE) = ARG.strip_prefix("--token=") {
            if VALUE.trim().is_empty() {
                return Err(SettingsError::InvalidArg(String::from(
                    "--token requires a non-empty value",
                )));
            }
            cli.token = Some(VALUE.to_owned());
        } else if ARG == "--application-id" {
            cli.application_id = Some(ReadFlagValue(&mut iter, "--application-id")?);
        } else if let Some(VALUE) = ARG.strip_prefix("--application-id=") {
            if VALUE.trim().is_empty() {
                return Err(SettingsError::InvalidArg(String::from(
                    "--application-id requires a non-empty value",
                )));
            }
            cli.application_id = Some(VALUE.to_owned());
        } else if ARG == "--owner-id" {
            cli.owner_id = Some(ReadFlagValue(&mut iter, "--owner-id")?);
        } else if let Some(VALUE) = ARG.strip_prefix("--owner-id=") {
            if VALUE.trim().is_empty() {
                return Err(SettingsError::InvalidArg(String::from(
                    "--owner-id requires a non-empty value",
                )));
            }
            cli.owner_id = Some(VALUE.to_owned());
        } else if ARG == "--bug-report-channel" {
            cli.bug_report_channel_id =
                Some(ReadFlagValue(&mut iter, "--bug-report-channel")?);
        } else if let Some(VALUE) = ARG.strip_prefix("--bug-report-channel=") {
            if VALUE.trim().is_empty() {
                return Err(SettingsError::InvalidArg(String::from(
                    "--bug-report-channel requires a non-empty value",
                )));
            }
            cli.bug_report_channel_id = Some(VALUE.to_owned());
        } else if ARG.starts_with('-') {
            return Err(SettingsError::InvalidArg(format!(
                "unknown flag {ARG:?}; pass --help for usage"
            )));
        }
    }

    Ok(cli)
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

pub fn PrintCliVersion() {
    println!("RdBrot v{BOT_VERSION}");
}

pub fn PrintCliHelp() {
    println!(
        "\
RdBrot - General-purpose Discord Bot

USAGE:
    rdbrot [OPTIONS]

OPTIONS:
    -h, --help                     Show this help message and exit
    -v, --version                  Show version and exit
        --token <TOKEN>            Discord bot token (overrides DISCORD_TOKEN)
        --application-id <ID>      Discord Application ID (overrides APPLICATION_ID)
        --owner-id <ID>            Bot owner User ID (overrides OWNER_ID)
        --bug-report-channel <ID>  Channel ID for /bugreport (overrides BUG_REPORT_CHANNEL_ID)

ENVIRONMENT VARIABLES:
    DISCORD_TOKEN                  Discord bot token
    APPLICATION_ID                 Discord Application ID
    OWNER_ID                       Bot owner User ID
    BUG_REPORT_CHANNEL_ID          Channel ID for /bugreport"
    );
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

pub fn InitUptime() {
    let _ = START_TIME.set(Instant::now());
}

pub fn GetUptime() -> Duration {
    START_TIME.get().map(Instant::elapsed).unwrap_or_default()
}

pub fn FindCommand(CALLNAME: &str) -> Option<&'static Command> {
    GetCommands()
        .iter()
        .find(|CMD| CMD.callname.eq_ignore_ascii_case(CALLNAME))
}

pub fn MakeEmbed(DESCRIPTION: impl Into<String>) -> CreateEmbed {
    CreateEmbed::new().color(THEME_COLOR).description(DESCRIPTION)
}

fn HighestRolePos(MEMBER: &Member, ROLES: &HashMap<RoleId, Role>) -> i32 {
    MEMBER
        .roles
        .iter()
        .filter_map(|ID| ROLES.get(ID))
        .map(|R| R.position as i32)
        .max()
        .unwrap_or(-1)
}

pub fn CheckHierarchy(
    GUILD: &PartialGuild,
    BOT_MEMBER: &Member,
    INVOKER_ID: UserId,
    INVOKER_MEMBER: Option<&Member>,
    TARGET_MEMBER: &Member,
    ACTION: &str,
) -> Result<(), String> {
    if TARGET_MEMBER.user.id == GUILD.owner_id {
        return Err(format!("Cannot {ACTION} the server owner."));
    }

    let TARGET_POS = HighestRolePos(TARGET_MEMBER, &GUILD.roles);
    let BOT_POS = HighestRolePos(BOT_MEMBER, &GUILD.roles);

    if TARGET_POS >= BOT_POS {
        return Err(format!(
            "I cannot {ACTION} this member because their role is higher than or equal to mine."
        ));
    }

    if INVOKER_ID != GUILD.owner_id {
        if let Some(MOD_MEMBER) = INVOKER_MEMBER {
            let MOD_POS = HighestRolePos(MOD_MEMBER, &GUILD.roles);
            if TARGET_POS >= MOD_POS {
                return Err(format!(
                    "You cannot {ACTION} a member whose role is higher than or equal to yours."
                ));
            }
        }
    }

    Ok(())
}

pub async fn VerifyMemberHierarchy(
    CTX: &Context,
    GUILD_ID: serenity::model::id::GuildId,
    BOT_ID: UserId,
    INVOKER_ID: UserId,
    INVOKER_MEMBER: Option<&Member>,
    TARGET_MEMBER: &Member,
    ACTION: &str,
) -> Result<(), String> {
    let GUILD = GUILD_ID
        .to_partial_guild(&CTX.http)
        .await
        .map_err(|_| String::from("Could not fetch server information."))?;

    let BOT_MEMBER = GUILD_ID
        .member(&CTX.http, BOT_ID)
        .await
        .map_err(|_| String::from("Could not verify my server permissions."))?;

    CheckHierarchy(
        &GUILD,
        &BOT_MEMBER,
        INVOKER_ID,
        INVOKER_MEMBER,
        TARGET_MEMBER,
        ACTION,
    )
}

pub async fn VerifyRoleHierarchy(
    CTX: &Context,
    GUILD_ID: serenity::model::id::GuildId,
    BOT_ID: UserId,
    INVOKER_ID: UserId,
    INVOKER_MEMBER: Option<&Member>,
    ROLE_ID: RoleId,
    ACTION: &str,
) -> Result<(), String> {
    let GUILD = GUILD_ID
        .to_partial_guild(&CTX.http)
        .await
        .map_err(|_| String::from("Could not fetch server information."))?;

    let BOT_MEMBER = GUILD_ID
        .member(&CTX.http, BOT_ID)
        .await
        .map_err(|_| String::from("Could not verify my server permissions."))?;

    let TARGET_ROLE_POS = GUILD
        .roles
        .get(&ROLE_ID)
        .map(|R| R.position as i32)
        .unwrap_or(-1);

    let BOT_POS = HighestRolePos(&BOT_MEMBER, &GUILD.roles);
    if TARGET_ROLE_POS >= BOT_POS {
        return Err(format!(
            "I cannot {ACTION} a role that is higher than or equal to my highest role."
        ));
    }

    if INVOKER_ID != GUILD.owner_id {
        if let Some(MOD_MEMBER) = INVOKER_MEMBER {
            let MOD_POS = HighestRolePos(MOD_MEMBER, &GUILD.roles);
            if TARGET_ROLE_POS >= MOD_POS {
                return Err(format!(
                    "You cannot {ACTION} a role that is higher than or equal to your highest role."
                ));
            }
        }
    }

    Ok(())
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
