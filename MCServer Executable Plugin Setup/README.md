## Minecraft Server Plugin for running RdBrot

Run **RdBrot** directly inside a **Minecraft 26.3 (Paper/Spigot)** server using the `RdBrotRunner` plugin.

### What It Does

- **Self-Contained Execution:** Bundles `rdbrot-linux-x86_64` and its required shared libraries (`libopus.so.0`, `libssl.so.4`, `libcrypto.so.4`, `libz.so.1`, `libbrotli*.so.1`, `libzstd.so.1`) inside the plugin JAR and sets `LD_LIBRARY_PATH` automatically-so it works even on restricted container hosts (such as Pterodactyl / OrynCloud) without `root` access.
- **Lifecycle Management:** Automatically extracts the binary to `plugins/RdBrotRunner/bin/`, starts `rdbrot` with your configured flags (`--token`, `--application-id`, `--owner-id`, `--bug-report-channel`), forwards logs to the Minecraft console, and cleanly stops the process on server shutdown/reload.
- **Auto-Start & Auto-Restart:** Supports starting automatically when the server boots and restarting if the bot exits unexpectedly.

---

### How to Use

1. **Set Binary:** Download binary and put it in `src/main/resources/bin/` with name `rdbrot-linux-x86_64`

> [!NOTE]
> **About `src/main/resources/bin/rdbrot-linux-x86_64`:**
> - **All-in-one JAR (`binary.use-bundled: true`, default):** Gradle packages everything in `src/main/resources/` into the `.jar`, so `rdbrot-linux-x86_64` must be placed at `src/main/resources/bin/` before building.
> - **External binary (`binary.use-bundled: false`):** If you prefer not to bundle the binary in the JAR, set `binary.use-bundled: false` and `binary.custom-path` in `config.yml`, then upload `rdbrot-linux-x86_64` to your server manually.

2. **Set Version:** Change version in `build.gradle.kts` to match the version with that of `rdbrot`

3. **Configure:** Edit `/src/main/resources/config.yml` (or `plugins/RdBrotRunner/config.yml` on your server after first boot):
   ```yaml
   auto-start: true

   rdbrot:
     token: "YOUR_DISCORD_BOT_TOKEN"
     application-id: ""
     owner-id: "YOUR_OWNER_ID"
     bug-report-channel-id: "YOUR_CHANNEL_ID"
   ```
4. **Build** (requires Java 25+ and Gradle):
   ```bash
   git clone https://github.com/BIGBEASTISHANK/RdBrot
   cd "MCServer Executable Plugin Setup"
   gradle --no-daemon build
   ```
   *(If your default `java` on `PATH` is older than Java 25, prefix with `JAVA_HOME=/path/to/jdk-25+`.)*

5. **Install:** Copy `build/libs/RdBrotRunner-v{version}.jar` into your Minecraft server's `plugins/` folder and restart the server. You do **not** need to upload `rdbrot-linux-x86_64` separately.

### Plugin Commands (`rdbrot.admin` - default `op`)

| Command | Description |
| --- | --- |
| `/rdbrot start` | Start the `rdbrot` process |
| `/rdbrot stop` | Gracefully stop the `rdbrot` process |
| `/rdbrot restart` | Restart the `rdbrot` process |
| `/rdbrot status` | Show running state, PID, uptime, or last exit code |
| `/rdbrot logs [lines]` | View recent `rdbrot` console output (default: 15 lines) |
| `/rdbrot version` | Query `rdbrot --version` |
| `/rdbrot reload` | Reload `config.yml` |