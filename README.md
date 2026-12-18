# Poseidon Client

Poseidon Client is a Linux desktop launcher and local Roblox configuration manager built with Rust and Iced.

## Included in this build

- Blue Glass desktop interface and page navigation
- FastFlags key/value editor with local JSON persistence
- FastFlags JSON export/reload from the app's config directory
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
cd PoseidonClient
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
~/.config/poseidon-client/fastflags.json
```

FastFlags are stored as JSON key/value pairs. The app manages local configuration only; whether a given flag is recognized depends on the Roblox runtime and client version.

## Runtime setup

Open Runtime Manager or Settings and enter the path to a compatible runtime executable you have obtained from its official project source. Save settings, then use Launch Runtime.

The launch action starts the executable path you configured. It does not install, verify, or sandbox third-party software.

## License

Poseidon Client source: MIT. Third-party runtime software remains under its own license. See the upstream project's license before redistributing or bundling it.
