# knobs

A TUI for viewing and tuning Linux kernel parameters in real time.

Built with Rust + ratatui. Wayland native.

![knobs screenshot](docs/screenshot.png)

## Why

Your distro sets kernel parameters once for everyone. `knobs` exposes the ones that actually matter for desktop performance, lets you tune them live, and saves them permanently — without needing to know which files to edit or what the values mean.

## Features

- **Memory** — swappiness, vfs_cache_pressure, dirty ratios, max_map_count, THP, zswap, KSM
- **CPU** — frequency governor, scheduler autogroup
- **IO** — scheduler and read-ahead per block device
- **Telemetry** — live PSI (pressure stall info), vmstat counters, updated every second
- Apply changes live without rebooting
- Save to `/etc/sysctl.d/` and udev rules for persistence across reboots
- Copy config to clipboard (Wayland) to manually edit before saving
- Read-only mode when run without root — browse and copy config without touching the system
- Mouse click tab switching

## Install

```bash
git clone https://github.com/rgfx/knobs
cd knobs
cargo build --release
sudo ./target/release/knobs
```

## Usage

```bash
# run with root for full functionality
sudo ./target/release/knobs

# read-only mode — inspect and copy config
./target/release/knobs
```

### Key bindings

| Key | Action |
|-----|--------|
| `1` `2` `3` `4` | Switch tabs |
| `Tab` / `Shift+Tab` | Cycle tabs |
| `a` | Apply changes now |
| `s` | Save to /etc/sysctl.d/99-knobs.conf |
| `r` | Revert to original values |
| `c` | Copy config to clipboard |
| `q` | Quit |

## Persistence

When you save (`s`), knobs writes:
- `/etc/sysctl.d/99-knobs.conf` — sysctl parameters
- `/etc/udev/rules.d/60-knobs-ioscheduler.rules` — IO scheduler per device

These are loaded automatically on every boot.

## Requirements

- Linux
- Wayland (clipboard support requires wl-clipboard)
- Root access for applying changes

## Target

Arch Linux with a standard kernel. Should work on any modern Linux distro.

## License

MIT
