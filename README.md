# RdBrot

A personal Discord bot built in Rust using [Serenity](https://github.com/serenity-rs/serenity), [Tokio](https://tokio.rs/), and [colorized](https://crates.io/crates/colorized), featuring dual prefix and slash (`/`) command support, `#00f2ff` themed embeds, and modular command registration.

## Features

- **Dual Command Support:** Every command works with both text prefixes (default `!`) and Discord slash commands (`/`).
- **Modular Command Registry:** Drop a new command file in `src/commands/` with an `init()` function and register it in `src/commands/mod.rs` — both prefix dispatch and global slash registration happen automatically.
- **Auto-Generated Help:** Built-in `help` command (`!help [command]` / `/help [command]`) dynamically reads all registered commands, their descriptions, and usage.
- **Themed Embeds:** Consistent `#00f2ff` embed styling via shared helpers in `src/lib.rs`.
- **Colored Terminal Logs:** Command executions, bot readiness, slash command registration, and errors are logged to the terminal with color-coded tags and dividers.
- **Flexible Configuration:** Pass the bot token via `--token "<TOKEN>"` or environment variables.

## Getting Started

### Prerequisites

- **Rust** (Edition 2024 compatible toolchain)
- A **Discord Bot Token** from the [Discord Developer Portal](https://discord.com/developers/applications)
  - Enable the **Message Content Intent** under *Bot → Privileged Gateway Intents* (required for prefix commands).
  - Invite the bot with both `bot` and `applications.commands` OAuth2 scopes (required for `/` slash commands).

### Running the Bot

Pass the token directly using the `--token` flag:

```bash
cargo run -- --token "your-bot-token"
```

Or via environment variables:

```bash
DISCORD_TOKEN="your-bot-token" cargo run
```

### Configuration

| Source | Variable / Flag | Required | Default | Description |
| --- | --- | --- | --- | --- |
| CLI Flag | `--token "<TOKEN>"` | Yes* | — | Discord bot token (overrides `DISCORD_TOKEN`) |
| Env Var | `DISCORD_TOKEN` | Yes* | — | Discord bot token (used if `--token` is not passed) |
| Env Var | `COMMAND_PREFIX` | No | `!` | Prefix for text commands |
| Env Var | `APPLICATION_ID` | No | — | Optional Discord Application ID |
| Env Var | `OWNER_ID` | No | — | Optional bot owner User ID |

*\*Either `--token` or `DISCORD_TOKEN` must be provided.*

## Built-in Commands

| Command | Prefix | Slash | Description |
| --- | --- | --- | --- |
| `Help` | `!help [command]` | `/help [command]` | Lists all registered commands or shows details for a specific command |
| `Ping` | `!ping` | `/ping` | Measures and displays the REST API round-trip latency to Discord |

## Adding a New Command

1. Create `src/commands/<name>.rs` with an `init() -> Command` function:

```rust
use serenity::model::application::CommandInteraction;
use serenity::model::channel::Message;
use serenity::prelude::Context;

use rdbrot::{Command, CommandFuture};

pub fn init() -> Command {
    Command {
        name: "Example",
        description: "Example command description",
        callname: "example",
        handler: Run,
        slash_handler: RunSlash,
        register: None,
    }
}

fn Run<'a>(CTX: &'a Context, MSG: &'a Message) -> CommandFuture<'a> {
    Box::pin(async move {
        // Prefix command logic
    })
}

fn RunSlash<'a>(CTX: &'a Context, INTERACTION: &'a CommandInteraction) -> CommandFuture<'a> {
    Box::pin(async move {
        // Slash command logic
    })
}
```

2. Add `<name>,` to `RegisterCommands!` in `src/commands/mod.rs`:

```rust
RegisterCommands!(
    ping,
    example,
);
```

3. Build and run with `cargo run -- --token "your-bot-token"`.

## License

This project is licensed under the **GNU General Public License v3.0**. See [COPYING](COPYING) for details.
