package com.rdbrot.runner;

import net.kyori.adventure.text.Component;
import net.kyori.adventure.text.format.NamedTextColor;
import org.bukkit.Bukkit;
import org.bukkit.command.Command;
import org.bukkit.command.CommandExecutor;
import org.bukkit.command.CommandSender;
import org.bukkit.command.TabCompleter;
import org.jetbrains.annotations.NotNull;

import java.time.Duration;
import java.util.List;
import java.util.Locale;

/**
 * Command handler and tab completer for /rdbrot.
 */
public final class RdBrotCommand implements CommandExecutor, TabCompleter {

    private static final List<String> SUBCOMMANDS = List.of(
            "start", "stop", "restart", "status", "logs", "version", "reload"
    );

    private final RdBrotPlugin plugin;
    private final ProcessManager processManager;

    public RdBrotCommand(RdBrotPlugin plugin, ProcessManager processManager) {
        this.plugin = plugin;
        this.processManager = processManager;
    }

    @Override
    public boolean onCommand(@NotNull CommandSender sender,
                             @NotNull Command command,
                             @NotNull String label,
                             @NotNull String[] args) {
        if (args.length == 0) {
            sendUsage(sender);
            return true;
        }

        String sub = args[0].toLowerCase(Locale.ROOT);
        switch (sub) {
            case "start" -> handleStart(sender);
            case "stop" -> handleStop(sender);
            case "restart" -> handleRestart(sender);
            case "status" -> handleStatus(sender);
            case "logs" -> handleLogs(sender, args);
            case "version" -> handleVersion(sender);
            case "reload" -> handleReload(sender);
            default -> sendUsage(sender);
        }
        return true;
    }

    private void handleStart(CommandSender sender) {
        sender.sendMessage(Component.text("Starting rdbrot...", NamedTextColor.GRAY));
        Bukkit.getScheduler().runTaskAsynchronously(plugin, () -> {
            ProcessManager.StartResult result = processManager.start();
            NamedTextColor color = switch (result.status()) {
                case STARTED -> NamedTextColor.GREEN;
                case ALREADY_RUNNING -> NamedTextColor.YELLOW;
                case FAILED -> NamedTextColor.RED;
            };
            sender.sendMessage(Component.text(result.message(), color));
        });
    }

    private void handleStop(CommandSender sender) {
        sender.sendMessage(Component.text("Stopping rdbrot...", NamedTextColor.GRAY));
        Bukkit.getScheduler().runTaskAsynchronously(plugin, () -> {
            boolean stopped = processManager.stop();
            if (stopped) {
                sender.sendMessage(Component.text("rdbrot process stopped.", NamedTextColor.GREEN));
            } else {
                sender.sendMessage(Component.text("rdbrot is not currently running.", NamedTextColor.YELLOW));
            }
        });
    }

    private void handleRestart(CommandSender sender) {
        sender.sendMessage(Component.text("Restarting rdbrot...", NamedTextColor.GRAY));
        Bukkit.getScheduler().runTaskAsynchronously(plugin, () -> {
            processManager.stop();
            ProcessManager.StartResult result = processManager.start();
            NamedTextColor color = result.status() == ProcessManager.StartResult.Status.STARTED
                    ? NamedTextColor.GREEN
                    : NamedTextColor.RED;
            sender.sendMessage(Component.text(result.message(), color));
        });
    }

    private void handleStatus(CommandSender sender) {
        if (processManager.isRunning()) {
            long pid = processManager.getPid().orElse(-1L);
            Duration uptime = processManager.getUptime().orElse(Duration.ZERO);
            sender.sendMessage(Component.text(
                    "rdbrot is RUNNING (PID " + pid + ", uptime " + formatDuration(uptime) + ").",
                    NamedTextColor.GREEN
            ));
        } else {
            String exitInfo = processManager.getLastExitCode()
                    .map(code -> " (last exit code: " + code + ")")
                    .orElse("");
            sender.sendMessage(Component.text("rdbrot is STOPPED" + exitInfo + ".", NamedTextColor.YELLOW));
        }
    }

    private void handleLogs(CommandSender sender, String[] args) {
        int limit = 15;
        if (args.length >= 2) {
            try {
                limit = Integer.parseInt(args[1]);
            } catch (NumberFormatException e) {
                sender.sendMessage(Component.text("Invalid line count: " + args[1], NamedTextColor.RED));
                return;
            }
        }
        List<String> lines = processManager.getRecentLogs(limit);
        if (lines.isEmpty()) {
            sender.sendMessage(Component.text("No rdbrot output captured yet.", NamedTextColor.GRAY));
            return;
        }
        sender.sendMessage(Component.text("--- Last " + lines.size() + " rdbrot log lines ---", NamedTextColor.AQUA));
        for (String line : lines) {
            sender.sendMessage(Component.text(line, NamedTextColor.WHITE));
        }
    }

    private void handleVersion(CommandSender sender) {
        Bukkit.getScheduler().runTaskAsynchronously(plugin, () -> {
            try {
                String version = processManager.queryBinaryVersion();
                sender.sendMessage(Component.text("Binary version: " + version, NamedTextColor.AQUA));
            } catch (Exception e) {
                sender.sendMessage(Component.text("Failed to query binary version: " + e.getMessage(), NamedTextColor.RED));
            }
        });
    }

    private void handleReload(CommandSender sender) {
        plugin.reloadConfig();
        sender.sendMessage(Component.text("Reloaded RdBrotRunner configuration.", NamedTextColor.GREEN));
    }

    private void sendUsage(CommandSender sender) {
        sender.sendMessage(Component.text(
                "Usage: /rdbrot <start|stop|restart|status|logs [lines]|version|reload>",
                NamedTextColor.YELLOW
        ));
    }

    private static String formatDuration(Duration d) {
        long seconds = d.getSeconds();
        long h = seconds / 3600;
        long m = (seconds % 3600) / 60;
        long s = seconds % 60;
        if (h > 0) {
            return String.format("%dh %dm %ds", h, m, s);
        }
        if (m > 0) {
            return String.format("%dm %ds", m, s);
        }
        return s + "s";
    }

    @Override
    public @NotNull List<String> onTabComplete(@NotNull CommandSender sender,
                                             @NotNull Command command,
                                             @NotNull String alias,
                                             @NotNull String[] args) {
        if (args.length == 1) {
            String prefix = args[0].toLowerCase(Locale.ROOT);
            return SUBCOMMANDS.stream()
                    .filter(s -> s.startsWith(prefix))
                    .toList();
        }
        if (args.length == 2 && "logs".equalsIgnoreCase(args[0])) {
            return List.of("10", "25", "50");
        }
        return List.of();
    }
}
