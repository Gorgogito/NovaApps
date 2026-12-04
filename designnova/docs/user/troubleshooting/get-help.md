---
title: Report a problem
description: What to include and where to post when DesignNova misbehaves or crashes.
order: 20
verified: 0.7.1
---

Post in the [issue tracker](https://github.com/Gorgogito/NovaApps/issues) or in [Discord](https://github.com/Gorgogito/NovaApps), and attach the log file. The log is the most useful thing you can send after a crash.

## What to include

- Your DesignNova version and how you installed it (installer, portable, AppImage and so on).
- Your operating system and graphics card.
- What you did, what you expected and what happened.
- The log file `designnova.log`.

## Where the log is

DesignNova writes `logs/designnova.log` in its settings folder, beside `ui.json` and `prefs.json`.

| System  | Log folder                                                              |
|---------|-------------------------------------------------------------------------|
| Windows | `%APPDATA%\DesignNova\logs\`                                           |
| macOS   | `~/Library/Application Support/DesignNova/logs/`                       |
| Linux   | `~/.config/designnova/logs/` (or `$XDG_CONFIG_HOME/designnova/logs/`) |

Each start moves the previous log to `designnova.1.log`, and that one to `designnova.2.log`. The log from a run that crashed survives the next start, so attach `designnova.1.log` if you have restarted since. The file stops growing at 16 MiB.

## More detail in the log

Set the environment variable `RUST_LOG` to `debug` before starting DesignNova to log more. The default is `info` for DesignNova's own parts and `warn` for everything else.
