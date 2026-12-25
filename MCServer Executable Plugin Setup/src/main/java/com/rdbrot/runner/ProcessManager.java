package com.rdbrot.runner;

import org.bukkit.configuration.ConfigurationSection;
import org.bukkit.configuration.file.FileConfiguration;

import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.nio.file.attribute.PosixFilePermission;
import java.util.zip.ZipEntry;
import java.util.zip.ZipInputStream;
import java.time.Duration;
import java.time.Instant;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Deque;
import java.util.EnumSet;
import java.util.List;
import java.util.Map;
import java.util.Optional;
import java.util.Set;
import java.util.concurrent.Executors;
import java.util.concurrent.ScheduledExecutorService;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.concurrent.atomic.AtomicReference;
import java.util.logging.Level;

/**
 * Manages extraction, execution, logging, and lifecycle of the rdbrot-linux-x86_64 binary.
 */
public final class ProcessManager {

    public static final String BUNDLED_BINARY_RESOURCE = "bin/rdbrot-linux-x86_64";
    public static final String BUNDLED_BINARY_FILENAME = "rdbrot-linux-x86_64";
    private static final List<String> BUNDLED_LIBS = List.of(
            "libopus.so.0",
            "libssl.so.4",
            "libcrypto.so.4",
            "libz.so.1",
            "libbrotlienc.so.1",
            "libbrotlidec.so.1",
            "libbrotlicommon.so.1",
            "libzstd.so.1"
    );
    private static final String YT_DLP_URL =
            "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp_linux";
    private static final String DENO_ZIP_URL =
            "https://github.com/denoland/deno/releases/latest/download/deno-x86_64-unknown-linux-gnu.zip";

    private final RdBrotPlugin plugin;
    private final AtomicReference<Process> processRef = new AtomicReference<>();
    private final AtomicBoolean manualStop = new AtomicBoolean(false);
    private final AtomicBoolean shuttingDown = new AtomicBoolean(false);
    private final AtomicInteger restartCount = new AtomicInteger(0);
    private final Deque<String> logBuffer = new ArrayDeque<>();
    private final Object logLock = new Object();

    private volatile Instant startTime;
    private volatile Integer lastExitCode;
    private volatile ScheduledExecutorService scheduler;

    public ProcessManager(RdBrotPlugin plugin) {
        this.plugin = plugin;
        this.scheduler = newScheduler();
    }

    private static ScheduledExecutorService newScheduler() {
        return Executors.newSingleThreadScheduledExecutor(r -> {
            Thread t = new Thread(r, "RdBrot-ProcessManager");
            t.setDaemon(true);
            return t;
        });
    }

    /**
     * Ensures the bundled binary is extracted and marked executable if configured.
     */
    public Path prepareBinary() throws IOException {
        FileConfiguration config = plugin.getConfig();
        boolean useBundled = config.getBoolean("binary.use-bundled", true);
        if (!useBundled) {
            String customPath = config.getString("binary.custom-path", BUNDLED_BINARY_FILENAME);
            Path path = Path.of(customPath).toAbsolutePath().normalize();
            if (!Files.exists(path)) {
                throw new IOException("Configured custom binary does not exist: " + path);
            }
            ensureExecutable(path);
            return path;
        }

        Path binDir = plugin.getDataFolder().toPath().toAbsolutePath().normalize().resolve("bin");
        Files.createDirectories(binDir);
        Path target = binDir.resolve(BUNDLED_BINARY_FILENAME);
        boolean overwrite = config.getBoolean("binary.overwrite-on-startup", false);

        if (overwrite || !Files.exists(target)) {
            try (InputStream in = plugin.getResource(BUNDLED_BINARY_RESOURCE)) {
                if (in == null) {
                    throw new IOException("Bundled binary resource not found in plugin JAR: " + BUNDLED_BINARY_RESOURCE);
                }
                Files.copy(in, target, StandardCopyOption.REPLACE_EXISTING);
                plugin.getLogger().info("Extracted bundled binary to " + target);
            }
        }

        ensureExecutable(target);
        extractBundledLibs(binDir.resolve("lib"), overwrite);
        ensureExternalTools(binDir, overwrite);
        return target;
    }

    private void ensureExternalTools(Path binDir, boolean overwrite) {
        HttpClient client = HttpClient.newBuilder()
                .followRedirects(HttpClient.Redirect.ALWAYS)
                .connectTimeout(Duration.ofSeconds(15))
                .build();

        Path ytDlpTarget = binDir.resolve("yt-dlp");
        if (overwrite || !Files.exists(ytDlpTarget)) {
            try {
                plugin.getLogger().info("Downloading yt-dlp for /play music support...");
                downloadFile(client, YT_DLP_URL, ytDlpTarget);
                ensureExecutable(ytDlpTarget);
                plugin.getLogger().info("Downloaded yt-dlp to " + ytDlpTarget);
            } catch (Exception e) {
                plugin.getLogger().log(Level.WARNING, "Failed to download yt-dlp (/play may not work): " + e.getMessage());
            }
        } else {
            try {
                ensureExecutable(ytDlpTarget);
            } catch (IOException ignored) {
            }
        }

        Path denoTarget = binDir.resolve("deno");
        if (overwrite || !Files.exists(denoTarget)) {
            try {
                plugin.getLogger().info("Downloading deno JS runtime for yt-dlp...");
                downloadZipEntry(client, DENO_ZIP_URL, "deno", denoTarget);
                ensureExecutable(denoTarget);
                plugin.getLogger().info("Downloaded deno to " + denoTarget);
            } catch (Exception e) {
                plugin.getLogger().log(Level.WARNING, "Failed to download deno (/play may not work): " + e.getMessage());
            }
        } else {
            try {
                ensureExecutable(denoTarget);
            } catch (IOException ignored) {
            }
        }
    }

    private static void downloadFile(HttpClient client, String url, Path target)
            throws IOException, InterruptedException {
        HttpRequest req = HttpRequest.newBuilder(URI.create(url))
                .timeout(Duration.ofMinutes(2))
                .GET()
                .build();
        HttpResponse<InputStream> resp = client.send(req, HttpResponse.BodyHandlers.ofInputStream());
        if (resp.statusCode() < 200 || resp.statusCode() >= 300) {
            throw new IOException("HTTP " + resp.statusCode() + " from " + url);
        }
        Path tmp = target.resolveSibling(target.getFileName() + ".tmp");
        try (InputStream in = resp.body()) {
            Files.copy(in, tmp, StandardCopyOption.REPLACE_EXISTING);
        }
        Files.move(tmp, target, StandardCopyOption.REPLACE_EXISTING);
    }

    private static void downloadZipEntry(HttpClient client, String zipUrl, String entryName, Path target)
            throws IOException, InterruptedException {
        HttpRequest req = HttpRequest.newBuilder(URI.create(zipUrl))
                .timeout(Duration.ofMinutes(2))
                .GET()
                .build();
        HttpResponse<InputStream> resp = client.send(req, HttpResponse.BodyHandlers.ofInputStream());
        if (resp.statusCode() < 200 || resp.statusCode() >= 300) {
            throw new IOException("HTTP " + resp.statusCode() + " from " + zipUrl);
        }
        Path tmp = target.resolveSibling(target.getFileName() + ".tmp");
        boolean found = false;
        try (ZipInputStream zis = new ZipInputStream(resp.body())) {
            ZipEntry entry;
            while ((entry = zis.getNextEntry()) != null) {
                if (!entry.isDirectory() && entry.getName().equals(entryName)) {
                    Files.copy(zis, tmp, StandardCopyOption.REPLACE_EXISTING);
                    found = true;
                    break;
                }
            }
        }
        if (!found) {
            Files.deleteIfExists(tmp);
            throw new IOException("Entry '" + entryName + "' not found in zip: " + zipUrl);
        }
        Files.move(tmp, target, StandardCopyOption.REPLACE_EXISTING);
    }

    private void extractBundledLibs(Path libDir, boolean overwrite) throws IOException {
        Files.createDirectories(libDir);
        for (String libName : BUNDLED_LIBS) {
            Path libTarget = libDir.resolve(libName);
            if (!overwrite && Files.exists(libTarget)) {
                continue;
            }
            String resourcePath = "bin/lib/" + libName;
            try (InputStream in = plugin.getResource(resourcePath)) {
                if (in != null) {
                    Files.copy(in, libTarget, StandardCopyOption.REPLACE_EXISTING);
                    ensureExecutable(libTarget);
                }
            }
        }
    }

    private void applyLibraryPath(Map<String, String> env) {
        Path libDir = plugin.getDataFolder().toPath().toAbsolutePath().normalize().resolve("bin").resolve("lib");
        if (Files.isDirectory(libDir)) {
            String existing = env.get("LD_LIBRARY_PATH");
            String libPath = libDir.toString();
            env.put("LD_LIBRARY_PATH", (existing == null || existing.isBlank()) ? libPath : libPath + ":" + existing);
        }
    }

    private void applyBinPath(Map<String, String> env) {
        Path binDir = plugin.getDataFolder().toPath().toAbsolutePath().normalize().resolve("bin");
        if (Files.isDirectory(binDir)) {
            String existing = env.get("PATH");
            String binPath = binDir.toString();
            env.put("PATH", (existing == null || existing.isBlank()) ? binPath : binPath + ":" + existing);
        }
    }

    private void ensureExecutable(Path path) throws IOException {
        if (Files.isExecutable(path)) {
            return;
        }
        try {
            Set<PosixFilePermission> perms = EnumSet.of(
                    PosixFilePermission.OWNER_READ,
                    PosixFilePermission.OWNER_WRITE,
                    PosixFilePermission.OWNER_EXECUTE,
                    PosixFilePermission.GROUP_READ,
                    PosixFilePermission.GROUP_EXECUTE,
                    PosixFilePermission.OTHERS_READ,
                    PosixFilePermission.OTHERS_EXECUTE
            );
            Files.setPosixFilePermissions(path, perms);
        } catch (UnsupportedOperationException ignored) {
            if (!path.toFile().setExecutable(true, false)) {
                throw new IOException("Failed to mark binary as executable: " + path);
            }
        }
    }

    /**
     * Starts the rdbrot executable if it is not already running.
     */
    public synchronized StartResult start() {
        Process existing = processRef.get();
        if (existing != null && existing.isAlive()) {
            return StartResult.alreadyRunning(existing.pid());
        }

        if (scheduler == null || scheduler.isShutdown()) {
            scheduler = newScheduler();
        }

        Path binaryPath;
        try {
            binaryPath = prepareBinary();
        } catch (IOException e) {
            plugin.getLogger().log(Level.SEVERE, "Failed to prepare rdbrot binary", e);
            return StartResult.failure("Failed to prepare binary: " + e.getMessage());
        }

        FileConfiguration config = plugin.getConfig();
        List<String> command = new ArrayList<>();
        command.add(binaryPath.toString());
        addFlagIfNotBlank(command, "--token", config.getString("rdbrot.token", ""));
        addFlagIfNotBlank(command, "--application-id", config.getString("rdbrot.application-id", ""));
        addFlagIfNotBlank(command, "--owner-id", config.getString("rdbrot.owner-id", ""));
        addFlagIfNotBlank(command, "--bug-report-channel", config.getString("rdbrot.bug-report-channel-id", ""));
        command.addAll(config.getStringList("rdbrot.extra-args"));

        ProcessBuilder pb = new ProcessBuilder(command);
        pb.redirectErrorStream(true);

        String workDirCfg = config.getString("binary.working-directory", "");
        Path workDir = (workDirCfg == null || workDirCfg.isBlank())
                ? plugin.getDataFolder().toPath().toAbsolutePath().normalize()
                : Path.of(workDirCfg).toAbsolutePath().normalize();
        try {
            Files.createDirectories(workDir);
        } catch (IOException e) {
            return StartResult.failure("Failed to create working directory: " + e.getMessage());
        }
        pb.directory(workDir.toFile());

        Map<String, String> env = pb.environment();
        applyLibraryPath(env);
        applyBinPath(env);

        Path tmpDir = plugin.getDataFolder().toPath().toAbsolutePath().normalize().resolve("tmp");
        try {
            Files.createDirectories(tmpDir);
            env.put("TMPDIR", tmpDir.toString());
        } catch (IOException e) {
            plugin.getLogger().log(Level.WARNING, "Failed to create tmp directory: " + e.getMessage());
        }

        ConfigurationSection extraEnv = config.getConfigurationSection("rdbrot.env");
        if (extraEnv != null) {
            for (String key : extraEnv.getKeys(false)) {
                String value = extraEnv.getString(key);
                if (value != null) {
                    env.put(key, value);
                }
            }
        }

        try {
            manualStop.set(false);
            shuttingDown.set(false);
            Process process = pb.start();
            processRef.set(process);
            startTime = Instant.now();
            lastExitCode = null;

            startOutputReader(process);
            startExitWatcher(process);

            plugin.getLogger().info("Started rdbrot (PID " + process.pid() + ")");
            return StartResult.started(process.pid());
        } catch (IOException e) {
            plugin.getLogger().log(Level.SEVERE, "Failed to start rdbrot process", e);
            return StartResult.failure("Failed to start process: " + e.getMessage());
        }
    }

    private void addFlagIfNotBlank(List<String> command, String flag, String value) {
        if (value != null && !value.isBlank()) {
            command.add(flag);
            command.add(value);
        }
    }

    private void startOutputReader(Process process) {
        Thread readerThread = new Thread(() -> {
            boolean forward = plugin.getConfig().getBoolean("process.forward-output-to-console", true);
            int maxLines = Math.max(10, plugin.getConfig().getInt("process.max-log-lines", 200));

            try (BufferedReader reader = new BufferedReader(
                    new InputStreamReader(process.getInputStream(), StandardCharsets.UTF_8))) {
                String line;
                while ((line = reader.readLine()) != null) {
                    appendLogLine(line, maxLines);
                    if (forward) {
                        plugin.getLogger().info("[rdbrot] " + line);
                    }
                }
            } catch (IOException e) {
                if (process.isAlive()) {
                    plugin.getLogger().log(Level.WARNING, "Error reading rdbrot output", e);
                }
            }
        }, "RdBrot-OutputReader-" + process.pid());
        readerThread.setDaemon(true);
        readerThread.start();
    }

    private void startExitWatcher(Process process) {
        Thread watcherThread = new Thread(() -> {
            try {
                int code = process.waitFor();
                lastExitCode = code;
                processRef.compareAndSet(process, null);
                plugin.getLogger().info("rdbrot process (PID " + process.pid() + ") exited with code " + code);

                if (!manualStop.get() && !shuttingDown.get()) {
                    maybeScheduleRestart();
                }
            } catch (InterruptedException ignored) {
                Thread.currentThread().interrupt();
            }
        }, "RdBrot-ExitWatcher-" + process.pid());
        watcherThread.setDaemon(true);
        watcherThread.start();
    }

    private void maybeScheduleRestart() {
        FileConfiguration config = plugin.getConfig();
        if (!config.getBoolean("process.auto-restart", false)) {
            return;
        }
        int maxRestarts = config.getInt("process.max-restarts", 3);
        int current = restartCount.incrementAndGet();
        if (maxRestarts >= 0 && current > maxRestarts) {
            plugin.getLogger().warning("rdbrot reached max auto-restarts (" + maxRestarts + "); not restarting.");
            return;
        }
        long delay = Math.max(1, config.getLong("process.restart-delay-seconds", 5));
        plugin.getLogger().info("Scheduling rdbrot auto-restart #" + current + " in " + delay + "s...");
        scheduler.schedule(() -> {
            if (!manualStop.get() && !shuttingDown.get()) {
                start();
            }
        }, delay, TimeUnit.SECONDS);
    }

    private void appendLogLine(String line, int maxLines) {
        synchronized (logLock) {
            while (logBuffer.size() >= maxLines) {
                logBuffer.removeFirst();
            }
            logBuffer.addLast(line);
        }
    }

    /**
     * Stops the running rdbrot process gracefully, forcing termination if needed.
     */
    public synchronized boolean stop() {
        manualStop.set(true);
        restartCount.set(0);
        Process process = processRef.get();
        if (process == null || !process.isAlive()) {
            processRef.set(null);
            return false;
        }

        long pid = process.pid();
        process.destroy();
        try {
            if (!process.waitFor(5, TimeUnit.SECONDS)) {
                plugin.getLogger().warning("rdbrot (PID " + pid + ") did not exit in 5s; forcing termination.");
                process.destroyForcibly();
                process.waitFor(3, TimeUnit.SECONDS);
            }
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
            process.destroyForcibly();
        } finally {
            processRef.compareAndSet(process, null);
        }
        return true;
    }

    /**
     * Shuts down the process manager on plugin disable.
     */
    public void shutdown() {
        shuttingDown.set(true);
        stop();
        if (scheduler != null) {
            scheduler.shutdownNow();
        }
    }

    /**
     * Runs `rdbrot --version` and returns its output.
     */
    public String queryBinaryVersion() throws IOException, InterruptedException {
        Path binaryPath = prepareBinary();
        ProcessBuilder pb = new ProcessBuilder(binaryPath.toString(), "--version");
        applyLibraryPath(pb.environment());
        pb.redirectErrorStream(true);
        Process process = pb.start();
        String output;
        try (BufferedReader reader = new BufferedReader(
                new InputStreamReader(process.getInputStream(), StandardCharsets.UTF_8))) {
            output = reader.lines().reduce((a, b) -> a + "\n" + b).orElse("").trim();
        }
        if (!process.waitFor(5, TimeUnit.SECONDS)) {
            process.destroyForcibly();
            throw new IOException("Timed out waiting for --version output");
        }
        return output.isEmpty() ? "(no output, exit code " + process.exitValue() + ")" : output;
    }

    public boolean isRunning() {
        Process p = processRef.get();
        return p != null && p.isAlive();
    }

    public Optional<Long> getPid() {
        Process p = processRef.get();
        return (p != null && p.isAlive()) ? Optional.of(p.pid()) : Optional.empty();
    }

    public Optional<Duration> getUptime() {
        if (!isRunning() || startTime == null) {
            return Optional.empty();
        }
        return Optional.of(Duration.between(startTime, Instant.now()));
    }

    public Optional<Integer> getLastExitCode() {
        return Optional.ofNullable(lastExitCode);
    }

    public List<String> getRecentLogs(int limit) {
        synchronized (logLock) {
            int count = Math.min(Math.max(1, limit), logBuffer.size());
            List<String> all = new ArrayList<>(logBuffer);
            return all.subList(all.size() - count, all.size());
        }
    }

    public record StartResult(Status status, long pid, String message) {
        public enum Status {
            STARTED,
            ALREADY_RUNNING,
            FAILED
        }

        public static StartResult started(long pid) {
            return new StartResult(Status.STARTED, pid, "Started rdbrot (PID " + pid + ").");
        }

        public static StartResult alreadyRunning(long pid) {
            return new StartResult(Status.ALREADY_RUNNING, pid, "rdbrot is already running (PID " + pid + ").");
        }

        public static StartResult failure(String message) {
            return new StartResult(Status.FAILED, -1L, message);
        }
    }
}
