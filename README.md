# Poseidon Client

Poseidon Client is a Linux desktop launcher and local Roblox configuration manager built with Rust and Iced.

## Included in this build

- Blue Glass desktop interface and page navigation
- FastFlags editor that reads and writes the runtime's own `fflags.json` (Mocktail), with the file auto-detected or set in Settings
- Automatic Mocktail detection (Flathub or `PATH`) and one-click launch, with an optional custom executable and launch arguments
- A prompt that installs Mocktail from Flathub for you if it's missing
- Linux RAM usage display using `/proc/meminfo`
- Local settings persistence

## Not included

- A bundled Roblox runtime
- Runtime binaries or proprietary Roblox files
- Exploit injection, unauthorized code execution, or anti-cheat bypasses
- Guaranteed FPS unlocking: this depends on supported runtime/client capabilities

## Requirements

- Linux x86_64
- Rust toolchain and Cargo
- System libraries required by Iced/wgpu on your distribution

## Build and run

```fish
cd Poseidon-Client
cargo run
```

Build an optimized binary:

```fish
cargo build --release
```

The binary will be at:

```text
target/release/poseidon-client
```

## Configuration location

```text
~/.config/poseidon-client/config.json
```

(`$XDG_CONFIG_HOME` is respected if set.)

## FastFlags

FastFlags are edited directly in the runtime's `fflags.json`, a flat JSON object of flag names and values. Every add, update or remove is written immediately; restart the runtime to apply changes.

Poseidon looks for the file in this order:

1. The path set in Settings ("FastFlags file")
2. `~/.var/app/space.bigrat.mocktail/config/mocktail/fflags.json`, if Mocktail was detected as the Flathub build (that is the copy that actually runs)
3. `~/.config/mocktail/fflags.json`, if it exists
4. The Flathub path above, if Mocktail's Flatpak data directory exists
5. `~/.config/mocktail/fflags.json`

The resolved path is shown on the FastFlags page. `true`/`false` and numbers are saved as JSON booleans and numbers; anything else is saved as text. If the existing file is not valid JSON, it is copied to `fflags.json.bak` before being replaced.

Roblox only honors FastFlags on its allowlist and silently ignores the rest, so a flag being saved does not mean it takes effect.

## Runtime setup

Nothing to configure: on startup Poseidon looks for Mocktail and launches it for you.

1. Mocktail from Flathub (`space.bigrat.mocktail`), found with `flatpak info`
2. A `mocktail` executable on your `PATH`

If neither is found, a dialog offers to install it. Pressing **Install Mocktail** runs, in the background:

```fish
flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak install --user -y --noninteractive flathub space.bigrat.mocktail
```

This needs Flatpak itself (`sudo pacman -S flatpak` on CachyOS/Arch) and no root access. If you press **Not now**, you can install it yourself and press **Re-detect** in Runtime Manager. Launching with nothing installed brings the dialog back.

To run something else, enter a custom executable in Runtime Manager or Settings. A custom path always wins over auto-detection. Launch arguments are added after the command in both cases.

Poseidon installs software only when you press **Install Mocktail** in that dialog, and only the Flathub package above. It does not verify or sandbox what it launches.

## License

Poseidon Client source: MIT. Third-party runtime software remains under its own license. See the upstream project's license before redistributing or bundling it.
