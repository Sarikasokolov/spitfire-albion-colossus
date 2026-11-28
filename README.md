<h1 align="center">Spitfire Albion Colossus - Cinematic Orchestral Sample Engine on Windows 10/11</h1>

<p align="center"><i>Spitfire Albion Colossus is a Kontakt-based orchestral library and standalone host for composing epic trailer cues and film scores on Windows. This page documents requirements, configuration paths, engine modes, keyboard shortcuts, CLI flags, and fixes for common playback and licensing issues.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-2b8a3e?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Spitfire Albion Colossus on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://sarikasokolov.github.io/spitfire-albion-colossus/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Albion Colossus pairs a large recorded orchestral and percussion sample set with a plugin host that runs either inside a DAW or as a standalone instrument. The material below targets Windows administrators and power users who need deterministic setup, reproducible buffer settings, and fast fault isolation.

### What It Does

Loads multi-mic orchestral patches (brass, strings, woodwinds, percussion, hybrid textures) and streams them from disk with configurable preload and voice limits. Supports layering of epic ensembles into a single articulation stack for trailer-style writing.

### Who It Is For

Composers, sound designers, and scoring engineers running Cubase, Nuendo, Reaper, Studio One, or Logic via VST3/VST2/AAX hosts on Windows. Also relevant to IT staff provisioning shared composition workstations with fixed sample paths and license servers.

### What Ships in the Build

The installer places the plugin binaries, the standalone host executable, the sample content registry, and a helper CLI used for library rescanning, reauthorization, and diagnostics. Sample content is installed separately from the engine.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 21H2 (64-bit) | Windows 11 23H2 (64-bit) |
| CPU | 4-core x86-64, SSE4.2 | 8-core or higher, AVX2 |
| RAM | 8 GB | 32 GB or higher |
| Display | 1280x800, 100% scaling | 1920x1080 or higher, 125% scaling |
| Storage | 40 GB free, SATA SSD | 250 GB free, NVMe SSD (samples on separate volume) |
| Audio device | Any WASAPI or ASIO driver | Dedicated ASIO interface, 128-256 sample buffer |

## Key Features

* **Multi-Mic Mixer** , blends close, tree, ambient, and outrigger microphone positions per patch with independent gain and pan.
* **Articulation Stacking** , layers shorts, longs, and hybrid textures into one keyswitch group without extra instances.
* **Disk Streaming Engine** , streams samples from a configurable preload buffer to cap RAM use on large templates.
* **Dynamic Voice Limiting** , caps polyphony per mic position to prevent CPU spikes during dense percussion passages.
* **DAW Sync** , reports host tempo and transport position so tempo-locked ostinatos and swells follow the session.
* **Standalone Host** , runs without a DAW for auditioning patches and saving multi-channel presets.
* **Library Rescan CLI** , rebuilds the sample registry after content is moved or restored from backup.
* **Offline Reauthorization** , supports challenge/response activation on machines without outbound internet.

## Configuration

| Path | Purpose |
|---|---|
| `%PROGRAMDATA%\Spitfire Audio\Albion Colossus\settings.json` | Machine-wide engine defaults, sample root paths |
| `%APPDATA%\Spitfire Audio\Albion Colossus\user.json` | Per-user UI state, keyswitch maps, last session |
| `%LOCALAPPDATA%\Spitfire Audio\Albion Colossus\logs\` | Engine and plugin host log files |
| `%LOCALAPPDATA%\Spitfire Audio\Albion Colossus\Cache\` | Waveform peaks and patch index cache |
| `%PROGRAMDATA%\Spitfire Audio\License\` | Activation tokens and offline challenge files |
| `%APPDATA%\Spitfire Audio\Albion Colossus\presets\` | User multilayer and articulation presets |

| Setting | Default | Notes |
|---|---|---|
| Audio buffer size | 256 samples | Lower to 128 on fast ASIO interfaces; raise on WASAPI |
| Preload buffer | 24 KB per voice | Increase to 48 KB if dropouts occur on HDD storage |
| Max voices | 512 | Reduce to 256 on quad-core CPUs in dense cues |
| Streaming thread priority | Normal | Set to High only on dedicated sample SSDs |
| Update channel | Stable | Switch to Beta to test new articulation sets |
| Log level | Info | Set to Debug for support tickets |
| Telemetry | Off | Sends anonymous crash reports only when enabled |

## Engine Comparison

| Mode | RAM per loaded mic | Max voices | Disk read | Best for |
|---|---|---|---|---|
| Standalone Host | 1.8 GB per patch | 512 | Streamed | Auditioning and preset design |
| VST3 in DAW | 1.2 GB per patch | 512 | Streamed | Full session mixing with automation |
| VST2 in DAW | 1.2 GB per patch | 256 | Streamed | Legacy hosts without VST3 support |
| AAX in Pro Tools | 1.4 GB per patch | 384 | Streamed | Post and film scoring on Pro Tools |
| Direct-From-Disk | 300 MB per patch | 512 | Fully streamed | Low-RAM laptops and large templates |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Open articulation editor | Ctrl+Shift+A |
| Toggle microphone mixer | Ctrl+Shift+M |
| Purge unused samples | Ctrl+Shift+P |
| Reload current patch | F5 |
| Save user preset | Ctrl+S |
| Next keyswitch group | Ctrl+Right Arrow |
| Previous keyswitch group | Ctrl+Left Arrow |
| Toggle standalone transport | Space |
| Open settings dialog | Ctrl+, |
| Copy current patch path to clipboard | Ctrl+Shift+C |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--rescan` | none | Rebuild the sample registry from configured content roots |
| `--content-root` | `PATH` | Override the sample library root for this run |
| `--reauthorize` | none | Start offline challenge/response activation flow |
| `--log-level` | `info\|debug\|trace` | Set runtime log verbosity |
| `--no-telemetry` | none | Disable anonymous crash reporting for this launch |
| `--safe-mode` | none | Start with default buffer and mic settings |
| `--dump-config` | none | Print resolved settings and paths to stdout |
| `--standalone` | none | Launch the standalone host instead of plugin registration |

```bash
albion-colossus-cli.exe --rescan --content-root "D:\Samples\Albion Colossus" --log-level debug
```

| Exit Code | Meaning |
|---|---|
| 0 | Success |
| 1 | Generic runtime error |
| 2 | Content root missing or unreadable |
| 3 | License validation failed |
| 4 | Registry rebuild completed with warnings |

## Troubleshooting

### Plugin Does Not Appear in DAW

The VST3 or AAX binary is registered but the host has not rescanned its plugin folders.

1. Confirm the plugin file exists under `C:\Program Files\Common Files\VST3\Spitfire Audio\`.
2. Open the DAW plugin manager and force a full rescan of VST3 and AAX paths.
3. If the host is 32-bit only, switch to the VST3 x64 build, as 32-bit is unsupported.
4. Run `albion-colossus-cli.exe --dump-config` and verify the plugin install path.
5. Restart the DAW while no other audio application is holding the ASIO driver.

### Dropouts and Crackling on Playback

Audio glitches appear during dense percussion or when many mic positions are enabled.

1. Increase the ASIO buffer to 512 samples in the DAW audio settings.
2. Lower `Max voices` to 256 in `settings.json`.
3. Reduce active microphone positions to close and tree only.
4. Confirm samples reside on an SSD, not a network share or USB 2.0 drive.
5. Set the streaming thread priority to Normal before retesting.

### Library Reports Missing Samples

Patches load with empty zones and the engine log shows unresolved file IDs.

1. Run `albion-colossus-cli.exe --rescan` with the correct `--content-root`.
2. Clear `%LOCALAPPDATA%\Spitfire Audio\Albion Colossus\Cache\` to force index rebuild.
3. Verify the content drive letter has not changed after a disk reconfiguration.
4. Check that the sample folder is not compressed with NTFS compression enabled.
5. Re-run the standalone host and load a single patch to confirm resolution.

### Activation Fails Offline

The authorization dialog returns a license error on a machine without internet access.

1. Run `albion-colossus-cli.exe --reauthorize` to generate a challenge file.
2. Copy the challenge file from `%PROGRAMDATA%\Spitfire Audio\License\` to an online machine.
3. Complete the response step on the vendor portal and copy the response file back.
4. Place the response file in the same License folder and relaunch the plugin.
5. Confirm the system clock is accurate, as clock skew invalidates tokens.

## FAQ

### Can I move the sample library to another drive without reinstalling?

Yes. Move the content folder, then run `albion-colossus-cli.exe --rescan --content-root "NEW_PATH"` or edit the sample root in `%PROGRAMDATA%\Spitfire Audio\Albion Colossus\settings.json`, then relaunch the host.

### Does Albion Colossus support multiple mic positions at once?

It does. The microphone mixer allows simultaneous close, tree, ambient, and outrigger positions, each with independent gain and pan. Each enabled position increases RAM and disk read load roughly linearly.

### Why is CPU usage high when only a few notes play?

Dense percussion and hybrid patches trigger many simultaneous voices per mic position. Lower `Max voices`, disable unused mic positions, and raise the audio buffer to reduce per-block CPU cost.

## Notes

Spitfire Albion Colossus, Kontakt, Cubase, Nuendo, Reaper, Studio One, Pro Tools, and VST are trademarks of their respective owners. This page documents behavior on Windows 10 and 11 and is not affiliated with or endorsed by Spitfire Audio.