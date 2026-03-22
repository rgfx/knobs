# knobs

A TUI for viewing and modifying Linux kernel parameters in real time.

## Stack
- Language: Rust
- TUI: ratatui + crossterm
- Clipboard: wl-clipboard-rs (Wayland only — no X11 support)
- Target: Arch Linux, standard kernel

## Project Structure
```
src/
├── main.rs          — entry point, sudo escalation
├── app.rs           — app state, event loop, key + mouse handling
├── persist.rs       — write /etc/sysctl.d/ config and udev rules
├── kernel/
│   ├── mod.rs       — KernelState aggregator
│   ├── memory.rs    — swappiness, vfs_cache_pressure, dirty ratios, THP, zswap, KSM
│   ├── cpu.rs       — governor, autogroup
│   ├── io.rs        — IO scheduler, read_ahead per block device
│   └── telemetry.rs — PSI (pressure stall info), vmstat
└── ui/
    ├── mod.rs       — layout, tab bar with click detection, status bar
    ├── memory.rs    — memory tab
    ├── cpu.rs       — CPU tab
    ├── io.rs        — IO tab
    └── telemetry.rs — telemetry tab (read-only, live updates every 1s)
```

## Running
```bash
# build
cargo build

# run (requires root for writes)
sudo ./target/debug/knobs

# read-only mode (no sudo)
./target/debug/knobs
```

## Key Bindings
- `1/2/3/4` — switch tabs
- `Tab / Shift+Tab` — cycle tabs
- `a` — apply changes now (root only)
- `s` — save to /etc/sysctl.d/99-knobs.conf (root only)
- `r` — revert to original values
- `c` — copy sysctl config to clipboard (Wayland)
- `q` — quit
- Mouse click — tab switching supported

## Persistence
- sysctl params → `/etc/sysctl.d/99-knobs.conf`
- IO scheduler → `/etc/udev/rules.d/60-knobs-ioscheduler.rules`

## Privilege Model
- App auto-detects if not root and re-launches with sudo
- If sudo fails → read-only mode (browse params, copy config to clipboard)
- Read-only mode is fully functional for inspection and config generation

## Kernel Paths
| Parameter | Path |
|-----------|------|
| swappiness | /proc/sys/vm/swappiness |
| vfs_cache_pressure | /proc/sys/vm/vfs_cache_pressure |
| dirty_ratio | /proc/sys/vm/dirty_ratio |
| dirty_background_ratio | /proc/sys/vm/dirty_background_ratio |
| max_map_count | /proc/sys/vm/max_map_count |
| THP | /sys/kernel/mm/transparent_hugepage/enabled |
| zswap | /sys/module/zswap/parameters/enabled |
| zswap compressor | /sys/module/zswap/parameters/compressor |
| KSM | /sys/kernel/mm/ksm/run |
| CPU governor | /sys/devices/system/cpu/cpu*/cpufreq/scaling_governor |
| autogroup | /proc/sys/kernel/sched_autogroup_enabled |
| IO scheduler | /sys/block/*/queue/scheduler |
| read ahead | /sys/block/*/queue/read_ahead_kb |
| PSI | /proc/pressure/{cpu,memory,io} |
| vmstat | /proc/vmstat |

## Planned (v2)
- Editable values (sliders, input fields)
- Presets: desktop / gaming / server / laptop
- BORE scheduler tunables (CachyOS kernel support)
