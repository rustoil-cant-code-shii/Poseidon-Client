# Poseidon Client

Poseidon Client is a Linux desktop launcher and local Roblox configuration manager built with Rust and Iced.

## Included in this build

- Blue Glass desktop interface and page navigation
- FastFlags editor that reads and writes the runtime's own `fflags.json` (Mocktail), with the file auto-detected or set in Settings
- Runtime executable path and launch-argument settings
- Runtime process launch using the configured executable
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
2. `~/.config/mocktail/fflags.json`, if it exists
3. `~/.var/app/space.bigrat.mocktail/config/mocktail/fflags.json` (Mocktail from Flathub), if it or its Flatpak data directory exists
4. `~/.config/mocktail/fflags.json`

The resolved path is shown on the FastFlags page. `true`/`false` and numbers are saved as JSON booleans and numbers; anything else is saved as text. If the existing file is not valid JSON, it is copied to `fflags.json.bak` before being replaced.

Roblox only honors FastFlags on its allowlist and silently ignores the rest, so a flag being saved does not mean it takes effect.

## Runtime setup

Open Runtime Manager or Settings and enter the path to a compatible runtime executable you have obtained from its official project source. Save settings, then use Launch Runtime.

For the Flathub build of Mocktail, set the executable to `flatpak` and the launch arguments to `run space.bigrat.mocktail`.

The launch action starts the executable path you configured. It does not install, verify, or sandbox third-party software.

## License

Poseidon Client source: MIT. Third-party runtime software remains under its own license. See the upstream project's license before redistributing or bundling it.
