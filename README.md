# RdBrot

A general-purpose Discord bot built in Rust using [Serenity](https://github.com/serenity-rs/serenity), [Tokio](https://tokio.rs/), and [colorized](https://crates.io/crates/colorized), featuring slash (`/`) commands, `#00f2ff` themed embeds, and modular command registration.

[![GitHub Release](https://img.shields.io/github/v/release/BIGBEASTISHANK/RdBrot?style=flat-square)](https://github.com/BIGBEASTISHANK/RdBrot/releases)
[![Platform](https://img.shields.io/badge/Platform-Linux-yellow?style=flat-square)](https://github.com/BIGBEASTISHANK/RdBrot/releases)
[![Downloads](https://img.shields.io/github/downloads/BIGBEASTISHANK/RdBrot/total?style=flat-square&color=green)](https://github.com/BIGBEASTISHANK/RdBrot/releases)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue?style=flat-square)](./COPYING)

---

## Features

- **Slash (`/`) Commands:** All commands are automatically registered as global Discord slash commands on startup.
- **Modular Command Registry:** Organize commands into category folders under `src/commands/<section>/` with an `init()` function and register them in `mod.rs`: slash registration and dispatch happen automatically.
- **Auto-Generated Help:** Built-in `/help [command]` dynamically reads all registered commands, their descriptions, and usage.
- **Themed Embeds:** Consistent `#00f2ff` embed styling via shared helpers in `src/lib.rs`.
- **Colored Terminal Logs:** Command executions, bot readiness, slash command registration, and errors are logged to the terminal with color-coded tags and dividers.
- **Music & Voice:** Play audio from URLs or search queries via Songbird + `yt-dlp` (`/play`, `/queue`, `/remove`, `/skip`, `/shuffle`, `/lyrics`, `/pause`, `/resume`, `/stop`, `/disconnect`, `/volume`, `/loop`, `/nowplaying`).
- **CLI & Env Configuration:** Configure every setting via CLI flags (`--token`, `--application-id`, `--owner-id`, `--bug-report-channel`, `--help`, `--version`) or environment variables.

---

## Getting Started

### Prerequisites

#### All Platforms
- **Rust** toolchain (Edition 2024 compatible, `rustc` 1.85+)
- **`yt-dlp`** and **`deno`** (or another JS runtime like Node.js) on `PATH` (required at runtime for `/play` music streaming)
- A **Discord Bot Token** from the [Discord Developer Portal](https://discord.com/developers/applications) with both `bot` and `applications.commands` OAuth2 scopes

#### Linux (Build Dependencies)
- C/C++ compiler (`gcc` / `build-essential`), `pkg-config`, and `cmake`
- Development headers for **Opus** (`libopus-dev` on Debian/Ubuntu, `opus` on Arch)
- Development headers for **OpenSSL** (`libssl-dev` on Debian/Ubuntu, `openssl` on Arch)

#### Windows (Build Dependencies)
- **Visual Studio Build Tools** (Desktop development with C++ / MSVC)
- **`cmake`** on `PATH`
- **`yt-dlp.exe`** and **`deno.exe`** on `PATH` (for `/play`)

### Build & Run

1. Clone the repository:

```bash
git clone https://github.com/BIGBEASTISHANK/RdBrot.git
cd RdBrot
```

2. Build the release binary:

```bash
cargo build --release
```

3. Run the compiled binary:

```bash
# Linux
./target/release/rdbrot --token "<TOKEN>"

# Windows
.\target\release\rdbrot.exe --token "<TOKEN>"
```

Or run directly with Cargo:

```bash
cargo run -- --token "<TOKEN>"
```

Or via environment variables:

```bash
DISCORD_TOKEN="<TOKEN>" cargo run
```

*(You can also pass `--application-id <ID>`, `--owner-id <ID>`, `--bug-report-channel <ID>`, or run `--help` for all options.)*

### Configuration

| CLI Flag | Env Var | Required | Description |
| --- | --- | --- | --- |
| `-h`, `--help` | - | No | Show CLI help message and exit |
| `-v`, `--version` | - | No | Show bot version and exit |
| `--token <TOKEN>` | `DISCORD_TOKEN` | Yes* | Discord bot token (flag overrides env var) |
| `--application-id <ID>` | `APPLICATION_ID` | No | Optional Discord Application ID (flag overrides env var) |
| `--owner-id <ID>` | `OWNER_ID` | No | Optional bot owner User ID (flag overrides env var) |
| `--bug-report-channel <ID>` | `BUG_REPORT_CHANNEL_ID` | No | Optional Channel ID for `/bugreport` (flag overrides env var) |

*\*Either `--token` or `DISCORD_TOKEN` must be provided.*

---

## Running on Minecraft Hosting

Want to run **RdBrot** directly inside a Minecraft 26.3 server (including container-based hosts like Pterodactyl / OrynCloud)? See the [MCServer Executable Plugin Setup](./MCServer%20Executable%20Plugin%20Setup/README.md) for the `RdBrotRunner` plugin.

---

## Built-in Commands

### General

| Command | Slash | Description |
| --- | --- | --- |
| `Confess` | `/confess <message>` | Posts an anonymous confession in the current channel |
| `Help` | `/help [command]` | Lists all registered commands or shows details for a specific command |
| `Suggest` | `/suggest <suggestion>` | Posts a suggestion in the `#suggestions` channel with voting reactions |
| `Translate` | `/translate <to> <text> [from]` | Translates text into another language |
| `Weather` | `/weather <location>` | Shows current weather for a city or location |
| `Wiki` | `/wiki <query>` | Searches Wikipedia for a topic summary |

### Fun

| Command | Slash | Description |
| --- | --- | --- |
| `8Ball` | `/8ball <question>` | Ask the magic 8-ball a question |
| `ASCII` | `/ascii <text>` | Converts short text into ASCII block art |
| `Binary` | `/binary <text>` | Converts text into binary code |
| `Choose` | `/choose <options>` | Picks a random option from a comma-separated list |
| `Clap` | `/clap <text>` | Adds clap emojis between every word |
| `Coinflip` | `/coinflip` | Flips a coin and returns Heads or Tails |
| `Dare` | `/dare` | Gives a random Dare challenge |
| `Dice` | `/dice` | Rolls two 6-sided dice |
| `Emojify` | `/emojify <text>` | Converts text into Discord regional indicator emojis |
| `Fact` | `/fact` | Shares a random fun fact |
| `HowGay` | `/howgay [user]` | Calculates how gay a user is |
| `Hug` | `/hug <user>` | Sends a warm hug to another user |
| `Joke` | `/joke` | Tells a random joke |
| `Meme` | `/meme` | Fetches a random meme from Reddit |
| `Pokemon` | `/pokemon <name>` | Shows stats and sprite for a Pokemon |
| `PP` | `/pp [user]` | Measures a user's pp size |
| `Rate` | `/rate <thing>` | Rates anything out of 100% |
| `Reverse` | `/reverse <text>` | Reverses the given text |
| `Rock Paper Scissors` | `/rps <choice>` | Play Rock Paper Scissors against the bot |
| `Roll` | `/roll [sides]` | Rolls a random number between 1 and the given max (default 100) |
| `Truth` | `/truth` | Gives a random Truth question |

### Moderation

| Command | Slash | Description |
| --- | --- | --- |
| `Ban` | `/ban <user> [reason]` | Bans a user from the server and sends them the reason in DM |
| `Clear` | `/clear <amount>` | Bulk deletes between 1 and 100 recent messages in this channel |
| `Deafen` | `/deafen <user>` | Server-deafens a member in voice |
| `Kick` | `/kick <user> [reason]` | Kicks a user from the server and sends them the reason in DM |
| `Lock` | `/lock [channel]` | Locks the current or specified channel for `@everyone` |
| `Lockdown` | `/lockdown <state>` | Locks or unlocks all channels in the server for `@everyone` |
| `Move VC` | `/movevc <user> <channel>` | Moves a member to another voice channel |
| `Mute` | `/mute <user> <minutes> [reason]` | Times out a member for a given number of minutes |
| `Nickname` | `/nickname <user> [name]` | Changes or resets a member's nickname in the server |
| `Role Add` | `/roleadd <user> <role>` | Adds a role to a member |
| `Role Remove` | `/roledel <user> <role>` | Removes a role from a member |
| `Say` | `/say <message> [channel]` | Makes the bot send a message in the current or specified channel |
| `Slowmode` | `/slowmode <seconds>` | Sets slowmode delay in seconds for the current channel (0 to disable) |
| `Unban` | `/unban <user> [reason]` | Unbans a user from the server by their User ID |
| `Undeafen` | `/undeafen <user>` | Removes server deafen from a member in voice |
| `Unlock` | `/unlock [channel]` | Unlocks the current or specified channel for `@everyone` |
| `Unmute` | `/unmute <user>` | Removes timeout from a muted member |
| `Voice Kick` | `/voicekick <user>` | Disconnects a member from their current voice channel |
| `Warn` | `/warn <user> <reason>` | Warns a member and sends them the warning in DM |

### Music

| Command | Slash | Description |
| --- | --- | --- |
| `Disconnect` | `/disconnect` | Disconnects the bot from the voice channel |
| `Loop` | `/loop [mode]` | Sets loop mode (`track`, `queue`, or `off`) |
| `Lyrics` | `/lyrics [query]` | Fetches lyrics for a song or the currently playing track |
| `Now Playing` | `/nowplaying` | Shows the currently playing track and its playback status |
| `Pause` | `/pause` | Pauses the currently playing track |
| `Play` | `/play <query>` | Plays or queues a song, YouTube URL, or Spotify track/playlist |
| `Queue` | `/queue` | Shows the currently playing track and upcoming queue |
| `Remove` | `/remove <position>` | Removes an upcoming song from the queue by its position |
| `Resume` | `/resume` | Resumes the paused track |
| `Shuffle` | `/shuffle` | Shuffles the upcoming tracks in the music queue |
| `Skip` | `/skip [count]` | Skips the current track or a specified number of tracks |
| `Stop` | `/stop` | Stops playback, clears the queue, and leaves the voice channel |
| `Volume` | `/volume <percent>` | Sets the playback volume (0-200%) |

### Utility

| Command | Slash | Description |
| --- | --- | --- |
| `Avatar` | `/avatar [user]` | Shows your avatar or another user's avatar |
| `Bot Info` | `/botinfo` | Shows information and stats about the bot |
| `Bug Report` | `/bugreport <bug>` | Submits a bug report to the bot owner |
| `Calculator` | `/calc <expression>` | Evaluates a math expression (`+`, `-`, `*`, `/`, `%`, `^`, parentheses) |
| `Channel Info` | `/channelinfo [channel]` | Shows information about the current or specified channel |
| `Embed` | `/embed <title> <description> [color]` | Creates and posts a custom embed in the current channel |
| `Emoji List` | `/emojilist` | Lists custom emojis in the current server |
| `Invite Bot` | `/invitebot` | Generates the bot invite link |
| `Member Count` | `/membercount` | Shows the server's total and online member counts |
| `Ping` | `/ping` | Measures and displays the REST API round-trip latency to Discord |
| `Role Info` | `/roleinfo <role>` | Shows detailed information about a server role |
| `Server Icon` | `/servericon` | Shows the current server's icon |
| `Server Info` | `/serverinfo` | Shows detailed information about the current server |
| `Uptime` | `/uptime` | Shows how long the bot has been online |
| `Urban` | `/urban <term>` | Looks up a term on Urban Dictionary |
| `Whois` | `/whois [user]` | Shows detailed information about a user |

### Owner

| Command | Slash | Description |
| --- | --- | --- |
| `Bot Server List` | `/botserverlist` | Lists the servers the bot is currently in (owner only) |

---

## Adding a New Command

1. Create `src/commands/<section>/<name>.rs` (for example, `src/commands/utility/example.rs`) with an `init() -> Command` function:

```rust
use serenity::model::application::CommandInteraction;
use serenity::model::permissions::Permissions;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture};

pub fn init() -> Command {
    Command {
        name: "Example",
        description: "Example command description",
        callname: "example",
        category: "Utility",
        permissions: Permissions::empty(),
        slash_handler: RunSlash,
        register: None,
    }
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        // Slash command logic
    })
}
```

2. Add `<name>,` to `RegisterCommands!` in `src/commands/<section>/mod.rs`:

```rust
RegisterCommands!(
    ping,
    example,
);
```

*(If adding a new category folder, also add its `mod.rs` and register the section in `RegisterSections!` inside `src/commands/mod.rs`.)*

3. Build and run with `cargo run -- --token "<TOKEN>" --bug-report-channel <ID> --owner-id <ID>`.

---

## Versioning

RdBrot uses the `[MAJOR].[MINOR].[COMMAND]+[Command updated]` versioning convention (SemVer-compatible for `Cargo.toml`):

- **MAJOR:** Breaking or major architectural changes
- **MINOR:** Core feature or behavior updates
- **COMMAND:** Number of commands / newly added commands
- **Command updated:** Updates or fixes to existing commands

## License

This project is licensed under the **GNU General Public License v3.0**. See [COPYING](COPYING) for details.
