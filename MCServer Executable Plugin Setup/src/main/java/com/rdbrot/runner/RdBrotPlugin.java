package com.rdbrot.runner;

import org.bukkit.command.PluginCommand;
import org.bukkit.plugin.java.JavaPlugin;

import java.io.IOException;

/**
 * Main plugin entry point for RdBrotRunner (Minecraft 26.3 / Paper).
 */
public final class RdBrotPlugin extends JavaPlugin {

    private ProcessManager processManager;

    @Override
    public void onEnable() {
        saveDefaultConfig();
        this.processManager = new ProcessManager(this);

        try {
            processManager.prepareBinary();
        } catch (IOException e) {
            getLogger().warning("Could not prepare rdbrot binary on enable: " + e.getMessage());
        }

        PluginCommand cmd = getCommand("rdbrot");
        if (cmd != null) {
            RdBrotCommand executor = new RdBrotCommand(this, processManager);
            cmd.setExecutor(executor);
            cmd.setTabCompleter(executor);
        } else {
            getLogger().severe("Command 'rdbrot' missing from plugin.yml!");
        }

        if (getConfig().getBoolean("auto-start", false)) {
            ProcessManager.StartResult result = processManager.start();
            if (result.status() == ProcessManager.StartResult.Status.FAILED) {
                getLogger().warning("Auto-start failed: " + result.message());
            }
        } else {
            getLogger().info("RdBrotRunner enabled. Configure rdbrot.token in config.yml and run /rdbrot start.");
        }
    }

    @Override
    public void onDisable() {
        if (processManager != null) {
            processManager.shutdown();
        }
    }
}
