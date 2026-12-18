use iced::widget::{
    Space, button, center, column, container, mouse_area, opaque, row, scrollable, stack, text,
    text_input,
};
use iced::{Background, Color, Element, Length, Task, Theme};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

// ─────────────────────────────────────────────────────────────
// POSEIDON CLIENT
// Glass Control Space — Linux Edition
// ─────────────────────────────────────────────────────────────

fn main() -> iced::Result {
    iced::application(Poseidon::new, update, view)
        .title("Poseidon Client")
        .theme(|_: &Poseidon| Theme::Dark)
        .window_size((1280.0, 820.0))
        .run()
}

// ─────────────────────────────────────────────────────────────
// THEME
// ─────────────────────────────────────────────────────────────

const BG: Color = Color::from_rgb8(5, 10, 22);
const BG_LIGHT: Color = Color::from_rgb8(9, 18, 35);
const GLASS: Color = Color::from_rgba8(19, 35, 57, 0.78);
const GLASS_LIGHT: Color = Color::from_rgba8(27, 49, 75, 0.82);
const CYAN: Color = Color::from_rgb8(67, 211, 245);
const CYAN_DIM: Color = Color::from_rgb8(37, 139, 177);
const WHITE: Color = Color::from_rgb8(239, 247, 255);
const MUTED: Color = Color::from_rgb8(133, 157, 185);
const BORDER: Color = Color::from_rgb8(40, 75, 105);
const GREEN: Color = Color::from_rgb8(91, 220, 166);

fn background_style(_: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG)),
        ..Default::default()
    }
}

fn glass_style(_: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(GLASS)),
        border: iced::Border {
            color: BORDER,
            width: 1.0,
            radius: 17.0.into(),
        },
        ..Default::default()
    }
}

fn glass_light_style(_: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(GLASS_LIGHT)),
        border: iced::Border {
            color: Color::from_rgb8(54, 104, 139),
            width: 1.0,
            radius: 17.0.into(),
        },
        ..Default::default()
    }
}

fn rail_style(_: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_LIGHT)),
        border: iced::Border {
            color: Color::from_rgb8(25, 47, 72),
            width: 1.0,
            radius: 19.0.into(),
        },
        ..Default::default()
    }
}

fn hero_style(_: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgb8(12, 35, 59))),
        border: iced::Border {
            color: Color::from_rgb8(40, 123, 160),
            width: 1.0,
            radius: 22.0.into(),
        },
        ..Default::default()
    }
}

// ─────────────────────────────────────────────────────────────
// PAGES
// ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Page {
    #[default]
    Dashboard,
    FastFlags,
    Optimization,
    Runtime,
    Settings,
}

impl Page {
    fn title(self) -> &'static str {
        match self {
            Self::Dashboard => "Overview",
            Self::FastFlags => "FastFlags",
            Self::Optimization => "Optimization",
            Self::Runtime => "Runtime Manager",
            Self::Settings => "Settings",
        }
    }

    fn subtitle(self) -> &'static str {
        match self {
            Self::Dashboard => "Your environment at a glance.",
            Self::FastFlags => "Manage your local configuration.",
            Self::Optimization => "System information and performance.",
            Self::Runtime => "Configure your runtime environment.",
            Self::Settings => "Manage your Poseidon preferences.",
        }
    }
}

// ─────────────────────────────────────────────────────────────
// DATA
// ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
struct AppConfig {
    runtime_path: String,
    launch_args: String,
    /// Optional override for where the runtime's fflags.json lives.
    /// Empty means "auto-detect" (see `resolve_flags_path`).
    flags_path: String,
}

/// One FastFlag as shown in the UI. The value is kept as text and converted to
/// a typed JSON value (bool / number / string) when written to disk.
#[derive(Debug, Clone)]
struct Flag {
    key: String,
    value: String,
}

struct Poseidon {
    page: Page,
    config: AppConfig,
    /// FastFlags, mirrored from the runtime's fflags.json (the single source of truth).
    flags: Vec<Flag>,
    /// The resolved fflags.json path currently in use.
    flags_path: PathBuf,
    /// Mocktail as found on this machine, if any.
    detected: Option<LaunchSpec>,
    /// State of the "Mocktail isn't installed" dialog.
    install: InstallState,
    flag_key: String,
    flag_value: String,
    runtime_path: String,
    launch_args: String,
    flags_path_input: String,
    status: String,
    memory_status: String,
}

/// What the install dialog is currently showing.
#[derive(Debug, Clone, PartialEq, Eq)]
enum InstallState {
    Hidden,
    /// "Mocktail isn't installed. Install it?"
    Prompt,
    Installing,
    Failed(String),
}

#[derive(Debug, Clone)]
enum Message {
    InstallMocktail,
    InstallFinished(Result<(), String>),
    DismissInstall,
    Navigate(Page),
    FlagKeyChanged(String),
    FlagValueChanged(String),
    AddFlag,
    RemoveFlag(usize),
    RuntimePathChanged(String),
    LaunchArgsChanged(String),
    FlagsPathChanged(String),
    SaveSettings,
    LaunchRuntime,
    RedetectRuntime,
    RefreshSystem,
    ReloadFlags,
}

impl Poseidon {
    fn new() -> Self {
        let config = load_config();

        let runtime_path = config.runtime_path.clone();
        let launch_args = config.launch_args.clone();
        let flags_path_input = config.flags_path.clone();
        let memory_status = memory_summary();

        let detected = detect_runtime();

        let flags_path = resolve_flags_path(&config, detected.as_ref());
        let (flags, status) = match load_flags(&flags_path) {
            Ok(flags) => (flags, "System initialized".to_string()),
            Err(e) => (Vec::new(), format!("Could not read FastFlags: {e}")),
        };

        // Offer to install Mocktail right away if there's nothing to launch.
        let install = if detected.is_none() && runtime_path.trim().is_empty() {
            InstallState::Prompt
        } else {
            InstallState::Hidden
        };

        Self {
            page: Page::Dashboard,
            config,
            flags,
            flags_path,
            detected,
            install,
            flag_key: String::new(),
            flag_value: String::new(),
            runtime_path,
            launch_args,
            flags_path_input,
            status,
            memory_status,
        }
    }

    /// Re-resolves which fflags.json to use (it depends on how Mocktail is
    /// installed) and loads it. On error the in-memory flags are cleared, so a
    /// later edit can never be written over a different file's contents.
    fn reload_flags(&mut self) -> Result<(), String> {
        self.flags_path = resolve_flags_path(&self.config, self.detected.as_ref());

        match load_flags(&self.flags_path) {
            Ok(flags) => {
                self.flags = flags;
                Ok(())
            }
            Err(e) => {
                self.flags.clear();
                Err(e)
            }
        }
    }

    /// Short description of what "Launch" will run, for the UI.
    fn runtime_label(&self) -> String {
        if !self.runtime_path.trim().is_empty() {
            "Custom path".into()
        } else if let Some(spec) = &self.detected {
            spec.label.clone()
        } else {
            "Mocktail not found".into()
        }
    }
}

// ─────────────────────────────────────────────────────────────
// FILE STORAGE
// ─────────────────────────────────────────────────────────────

/// Flatpak app id of Mocktail on Flathub.
const MOCKTAIL_FLATPAK_ID: &str = "space.bigrat.mocktail";

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

fn xdg_config_home() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| home_dir().map(|h| h.join(".config")))
        .unwrap_or_else(|| PathBuf::from(".config"))
}

fn config_dir() -> PathBuf {
    xdg_config_home().join("poseidon-client")
}

fn config_path() -> PathBuf {
    config_dir().join("config.json")
}

/// Where the Flathub build of Mocktail keeps its data and config (inside its sandbox).
fn flatpak_data_dir() -> Option<PathBuf> {
    home_dir().map(|home| home.join(".var").join("app").join(MOCKTAIL_FLATPAK_ID))
}

fn flatpak_flags_path() -> Option<PathBuf> {
    flatpak_data_dir().map(|root| root.join("config").join("mocktail").join("fflags.json"))
}

/// Works out which fflags.json the runtime reads.
///
/// Order:
/// 1. The path set in Settings.
/// 2. The Flatpak location, if Mocktail was detected as a Flatpak (it is the
///    one that will actually run, and an old native file shouldn't win).
/// 3. An existing native file (`~/.config/mocktail/fflags.json`).
/// 4. The Flatpak location if its data directory already exists.
/// 5. The native location.
fn resolve_flags_path(config: &AppConfig, detected: Option<&LaunchSpec>) -> PathBuf {
    let custom = config.flags_path.trim();
    if !custom.is_empty() {
        return PathBuf::from(custom);
    }

    let flatpak = flatpak_flags_path();

    let runs_as_flatpak = detected.is_some_and(|spec| spec.program == "flatpak");
    if let Some(path) = flatpak.as_ref().filter(|_| runs_as_flatpak) {
        return path.clone();
    }

    let native = xdg_config_home().join("mocktail").join("fflags.json");
    if native.exists() {
        return native;
    }

    let has_flatpak_data = flatpak_data_dir().is_some_and(|root| root.exists());
    if let Some(path) = flatpak.filter(|_| has_flatpak_data) {
        return path;
    }

    native
}

// ─────────────────────────────────────────────────────────────
// RUNTIME DETECTION
// ─────────────────────────────────────────────────────────────

/// A fully worked-out command to start the runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
struct LaunchSpec {
    program: String,
    args: Vec<String>,
    label: String,
}

/// Returns the first executable file called `name` in the given directories.
fn find_in_path(name: &str, dirs: impl IntoIterator<Item = PathBuf>) -> Option<PathBuf> {
    use std::os::unix::fs::PermissionsExt;

    dirs.into_iter().map(|dir| dir.join(name)).find(|candidate| {
        fs::metadata(candidate)
            .map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
            .unwrap_or(false)
    })
}

/// True if Mocktail is installed from Flathub (user or system install).
fn flatpak_has_mocktail() -> bool {
    use std::process::Stdio;

    Command::new("flatpak")
        .args(["info", MOCKTAIL_FLATPAK_ID])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

/// Looks for an installed Mocktail: the Flathub build first, then a
/// `mocktail` executable on PATH (DEB/RPM/AppImage installs).
fn detect_runtime() -> Option<LaunchSpec> {
    if flatpak_has_mocktail() {
        return Some(LaunchSpec {
            program: "flatpak".into(),
            args: vec!["run".into(), MOCKTAIL_FLATPAK_ID.into()],
            label: "Mocktail (Flatpak)".into(),
        });
    }

    let path_var = std::env::var_os("PATH")?;
    let binary = find_in_path("mocktail", std::env::split_paths(&path_var))?;

    Some(LaunchSpec {
        program: binary.to_string_lossy().into_owned(),
        args: Vec::new(),
        label: "Mocktail".into(),
    })
}

/// Decides what to run: a path typed in Settings wins, otherwise whatever
/// was auto-detected. Launch arguments from the UI are appended either way.
fn build_launch(
    runtime_path: &str,
    launch_args: &str,
    detected: Option<&LaunchSpec>,
) -> Result<LaunchSpec, String> {
    let extra: Vec<String> = launch_args.split_whitespace().map(String::from).collect();
    let custom = runtime_path.trim();

    if !custom.is_empty() {
        return Ok(LaunchSpec {
            program: custom.to_string(),
            args: extra,
            label: "custom runtime".into(),
        });
    }

    match detected {
        Some(spec) => {
            let mut spec = spec.clone();
            spec.args.extend(extra);
            Ok(spec)
        }
        None => Err(format!(
            "Mocktail wasn't found. Install it with: flatpak install flathub {MOCKTAIL_FLATPAK_ID}  (then press Re-detect)"
        )),
    }
}

// ─────────────────────────────────────────────────────────────
// MOCKTAIL INSTALL
// ─────────────────────────────────────────────────────────────

const FLATHUB_REPO_URL: &str = "https://dl.flathub.org/repo/flathub.flatpakrepo";

/// The last few non-empty lines of some command output, for error messages.
fn tail_lines(text: &str, count: usize) -> String {
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    lines[lines.len().saturating_sub(count)..].join("\n")
}

fn flatpak_available() -> bool {
    use std::process::Stdio;

    Command::new("flatpak")
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

/// Runs `flatpak <args>` to completion and turns a failure into a readable message.
fn run_flatpak(args: &[&str]) -> Result<(), String> {
    let output = Command::new("flatpak")
        .args(args)
        .output()
        .map_err(|e| format!("Could not run flatpak: {e}"))?;

    if output.status.success() {
        return Ok(());
    }

    let stderr = String::from_utf8_lossy(&output.stderr);
    let detail = tail_lines(&stderr, 6);

    Err(format!(
        "`flatpak {}` failed ({}).\n{detail}",
        args.join(" "),
        output.status
    ))
}

/// Installs Mocktail from Flathub for the current user (no root needed).
/// Blocks until it finishes, so call it from a background thread.
fn install_mocktail() -> Result<(), String> {
    if !flatpak_available() {
        return Err(
            "Flatpak isn't installed. On CachyOS run: sudo pacman -S flatpak, then log out and back in, and try again."
                .into(),
        );
    }

    // Make sure Flathub is available to this user; harmless if it already is.
    run_flatpak(&[
        "remote-add",
        "--user",
        "--if-not-exists",
        "flathub",
        FLATHUB_REPO_URL,
    ])?;

    run_flatpak(&[
        "install",
        "--user",
        "-y",
        "--noninteractive",
        "flathub",
        MOCKTAIL_FLATPAK_ID,
    ])
}

/// `install_mocktail` on its own thread, as a future the UI can await.
async fn run_install() -> Result<(), String> {
    let (sender, receiver) = iced::futures::channel::oneshot::channel();

    std::thread::spawn(move || {
        let _ = sender.send(install_mocktail());
    });

    receiver
        .await
        .unwrap_or_else(|_| Err("The installer stopped unexpectedly.".into()))
}

/// Turns the text typed in the UI into a typed JSON value:
/// `true`/`false` become booleans, numbers become numbers, anything else stays a string.
fn parse_flag_value(raw: &str) -> Value {
    let raw = raw.trim();

    if raw.eq_ignore_ascii_case("true") {
        return Value::Bool(true);
    }
    if raw.eq_ignore_ascii_case("false") {
        return Value::Bool(false);
    }
    if let Ok(n) = raw.parse::<i64>() {
        return Value::from(n);
    }
    if let Some(n) = raw
        .parse::<f64>()
        .ok()
        .and_then(serde_json::Number::from_f64)
    {
        return Value::Number(n);
    }

    Value::String(raw.to_string())
}

fn flag_value_text(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// Reads the runtime's fflags.json. A missing or empty file is just "no flags".
fn load_flags(path: &Path) -> Result<Vec<Flag>, String> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };

    if text.trim().is_empty() {
        return Ok(Vec::new());
    }

    let map: Map<String, Value> = serde_json::from_str(&text).map_err(|e| {
        format!(
            "{} is not a JSON object of flag names and values ({e})",
            path.display()
        )
    })?;

    Ok(map
        .iter()
        .map(|(key, value)| Flag {
            key: key.clone(),
            value: flag_value_text(value),
        })
        .collect())
}

/// Writes the flags to the runtime's fflags.json as a flat JSON object.
/// The write goes through a temp file so a crash can't leave half a file behind,
/// and an existing file that isn't valid JSON is copied to `.bak` first.
fn save_flags(path: &Path, flags: &[Flag]) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }

    if let Ok(existing) = fs::read_to_string(path) {
        let unreadable = !existing.trim().is_empty()
            && serde_json::from_str::<Map<String, Value>>(&existing).is_err();

        if unreadable {
            let _ = fs::write(path.with_extension("json.bak"), existing);
        }
    }

    let map: Map<String, Value> = flags
        .iter()
        .map(|f| (f.key.clone(), parse_flag_value(&f.value)))
        .collect();

    let json = serde_json::to_string_pretty(&map).map_err(|e| e.to_string())?;

    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| format!("{}: {e}", tmp.display()))?;
    fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))
}

fn load_config() -> AppConfig {
    fs::read_to_string(config_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_config(config: &AppConfig) -> Result<(), String> {
    fs::create_dir_all(config_dir()).map_err(|e| e.to_string())?;

    let json = serde_json::to_string_pretty(config).map_err(|e| e.to_string())?;

    fs::write(config_path(), json).map_err(|e| e.to_string())
}

// ─────────────────────────────────────────────────────────────
// SYSTEM INFORMATION
// ─────────────────────────────────────────────────────────────

fn memory_summary() -> String {
    let Ok(contents) = fs::read_to_string("/proc/meminfo") else {
        return "Unavailable".into();
    };

    let mut total = 0_u64;
    let mut available = 0_u64;

    for line in contents.lines() {
        if let Some(value) = line.strip_prefix("MemTotal:") {
            total = value
                .split_whitespace()
                .next()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0);
        } else if let Some(value) = line.strip_prefix("MemAvailable:") {
            available = value
                .split_whitespace()
                .next()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0);
        }
    }

    if total == 0 {
        "Unavailable".into()
    } else {
        let used = total.saturating_sub(available) / 1024;
        let total_mb = total / 1024;

        format!("{used} / {total_mb} MB")
    }
}

// ─────────────────────────────────────────────────────────────
// APPLICATION LOGIC
// ─────────────────────────────────────────────────────────────

/// Handles the messages that start or finish background work; everything else
/// is instant and lives in `update_simple`.
fn update(state: &mut Poseidon, message: Message) -> Task<Message> {
    match message {
        Message::InstallMocktail => {
            if state.install == InstallState::Installing {
                return Task::none();
            }

            state.install = InstallState::Installing;
            state.status = "Installing Mocktail from Flathub...".into();

            Task::perform(run_install(), Message::InstallFinished)
        }

        Message::InstallFinished(result) => {
            match result {
                Ok(()) => {
                    state.detected = detect_runtime();

                    if state.detected.is_some() {
                        // Mocktail is now a Flatpak, so its flags file may have moved.
                        let flags = state.reload_flags();

                        state.install = InstallState::Hidden;
                        state.status = match flags {
                            Ok(()) => "Mocktail installed. Press Launch to start it.".into(),
                            Err(e) => format!("Mocktail installed, but FastFlags could not be read: {e}"),
                        };
                    } else {
                        let problem = "The install finished, but Poseidon still can't find Mocktail. Try Re-detect, or log out and back in so Flatpak apps are visible.".to_string();

                        state.status = problem.clone();
                        state.install = InstallState::Failed(problem);
                    }
                }
                Err(e) => {
                    state.status = "Mocktail install failed.".into();
                    state.install = InstallState::Failed(e);
                }
            }

            Task::none()
        }

        Message::DismissInstall => {
            // The dialog can't be closed while the install is running.
            if state.install != InstallState::Installing {
                state.install = InstallState::Hidden;
            }

            Task::none()
        }

        other => {
            update_simple(state, other);
            Task::none()
        }
    }
}

fn update_simple(state: &mut Poseidon, message: Message) {
    match message {
        Message::InstallMocktail | Message::InstallFinished(_) | Message::DismissInstall => {
            // Handled in `update`.
        }

        Message::Navigate(page) => {
            state.page = page;
        }

        Message::FlagKeyChanged(value) => {
            state.flag_key = value;
        }

        Message::FlagValueChanged(value) => {
            state.flag_value = value;
        }

        Message::AddFlag => {
            let key = state.flag_key.trim().to_string();

            if key.is_empty() {
                state.status = "Enter a FastFlag name first.".into();
                return;
            }

            let value = state.flag_value.trim().to_string();

            if value.is_empty() {
                state.status = "Enter a value for the FastFlag.".into();
                return;
            }

            // Adding a name that already exists updates its value instead.
            let existing = state.flags.iter().position(|f| f.key == key);
            let verb = match existing {
                Some(index) => {
                    state.flags[index].value = value;
                    "updated"
                }
                None => {
                    state.flags.push(Flag { key, value });
                    "saved"
                }
            };

            state.flag_key.clear();
            state.flag_value.clear();

            state.status = match save_flags(&state.flags_path, &state.flags) {
                Ok(()) => format!("FastFlag {verb}. Restart the runtime to apply it."),
                Err(e) => format!("Could not save FastFlags: {e}"),
            };
        }

        Message::RemoveFlag(index) => {
            if index < state.flags.len() {
                state.flags.remove(index);

                state.status = match save_flags(&state.flags_path, &state.flags) {
                    Ok(()) => "FastFlag removed. Restart the runtime to apply it.".into(),
                    Err(e) => format!("Could not save FastFlags: {e}"),
                };
            }
        }

        Message::RuntimePathChanged(value) => {
            state.runtime_path = value;
        }

        Message::LaunchArgsChanged(value) => {
            state.launch_args = value;
        }

        Message::FlagsPathChanged(value) => {
            state.flags_path_input = value;
        }

        Message::SaveSettings => {
            state.config.runtime_path = state.runtime_path.trim().to_string();

            state.config.launch_args = state.launch_args.clone();

            state.config.flags_path = state.flags_path_input.trim().to_string();

            // The flags file may have changed: re-resolve it and load what is there,
            // so edits never get written over a different file's contents.
            let flags = state.reload_flags();

            state.status = match save_config(&state.config) {
                Err(e) => format!("Could not save settings: {e}"),
                Ok(()) => match flags {
                    Ok(()) => "Settings saved.".into(),
                    Err(e) => format!("Settings saved, but the FastFlags file could not be read: {e}"),
                },
            };
        }

        Message::LaunchRuntime => {
            let spec = match build_launch(
                &state.runtime_path,
                &state.launch_args,
                state.detected.as_ref(),
            ) {
                Ok(spec) => spec,
                Err(e) => {
                    // Nothing to launch: offer to install Mocktail.
                    state.status = e;
                    state.install = InstallState::Prompt;
                    return;
                }
            };

            state.status = match Command::new(&spec.program).args(&spec.args).spawn() {
                Ok(mut child) => {
                    // Reap the process when it exits so it doesn't linger as a zombie.
                    std::thread::spawn(move || {
                        let _ = child.wait();
                    });
                    format!("Launching {}...", spec.label)
                }
                Err(e) => format!("Launch failed ({}): {e}", spec.program),
            };
        }

        Message::RedetectRuntime => {
            state.detected = detect_runtime();

            // How Mocktail is installed decides where its fflags.json is.
            let flags = state.reload_flags();

            state.status = match (&state.detected, flags) {
                (_, Err(e)) => format!("Could not read FastFlags: {e}"),
                (Some(spec), Ok(())) => format!("Found {}.", spec.label),
                (None, Ok(())) => "Mocktail wasn't found.".into(),
            };

            if state.detected.is_none() && state.runtime_path.trim().is_empty() {
                state.install = InstallState::Prompt;
            }
        }

        Message::RefreshSystem => {
            state.memory_status = memory_summary();
            state.status = "System information refreshed.".into();
        }

        Message::ReloadFlags => match load_flags(&state.flags_path) {
            Ok(flags) => {
                state.flags = flags;
                state.status = format!("Loaded {} flags from disk.", state.flags.len());
            }
            Err(e) => state.status = format!("Reload failed: {e}"),
        },
    }
}

// ─────────────────────────────────────────────────────────────
// REUSABLE UI COMPONENTS
// ─────────────────────────────────────────────────────────────

fn nav_button<'a>(
    icon: &'static str,
    label: &'static str,
    page: Page,
    active: Page,
) -> Element<'a, Message> {
    let selected = page == active;

    let foreground = if selected { CYAN } else { MUTED };

    let background = if selected {
        GLASS_LIGHT
    } else {
        Color::TRANSPARENT
    };

    button(
        column![
            text(icon).size(20).color(foreground),
            text(label).size(10).color(foreground),
        ]
        .spacing(7)
        .align_x(iced::Alignment::Center),
    )
    .width(Length::Fill)
    .padding([13, 5])
    .on_press(Message::Navigate(page))
    .style(move |_, _| button::Style {
        background: Some(Background::Color(background)),
        text_color: foreground,
        border: iced::Border {
            color: if selected {
                CYAN_DIM
            } else {
                Color::TRANSPARENT
            },
            width: if selected { 1.0 } else { 0.0 },
            radius: 13.0.into(),
        },
        ..Default::default()
    })
    .into()
}

fn action_button<'a>(label: &'a str, message: Message) -> Element<'a, Message> {
    button(text(label).size(12).color(WHITE))
        .padding([11, 16])
        .on_press(message)
        .style(|_, status| {
            let background = match status {
                button::Status::Hovered => GLASS_LIGHT,
                button::Status::Pressed => CYAN_DIM,
                _ => GLASS,
            };

            button::Style {
                background: Some(Background::Color(background)),
                text_color: WHITE,
                border: iced::Border {
                    color: BORDER,
                    width: 1.0,
                    radius: 10.0.into(),
                },
                ..Default::default()
            }
        })
        .into()
}

fn primary_button<'a>(label: &'a str, message: Message) -> Element<'a, Message> {
    button(text(label).size(12).color(BG))
        .padding([12, 19])
        .on_press(message)
        .style(|_, status| {
            let background = match status {
                button::Status::Hovered => Color::from_rgb8(112, 226, 250),
                button::Status::Pressed => CYAN_DIM,
                _ => CYAN,
            };

            button::Style {
                background: Some(Background::Color(background)),
                text_color: BG,
                border: iced::Border {
                    radius: 10.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            }
        })
        .into()
}

fn glass_card<'a>(
    heading: &'a str,
    value: impl Into<String>,
    detail: &'a str,
) -> Element<'a, Message> {
    container(
        column![
            text(heading).size(10).color(MUTED),
            text(value.into()).size(23).color(WHITE),
            text(detail).size(11).color(MUTED),
        ]
        .spacing(11),
    )
    .padding(19)
    .width(Length::Fill)
    .style(glass_style)
    .into()
}

fn section_heading<'a>(heading: &'a str, description: &'a str) -> Element<'a, Message> {
    column![
        text(heading).size(24).color(WHITE),
        text(description).size(12).color(MUTED),
    ]
    .spacing(5)
    .into()
}

fn status_indicator<'a>(label: &'a str) -> Element<'a, Message> {
    container(
        row![
            text("●").size(10).color(GREEN),
            text(label).size(10).color(WHITE),
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center),
    )
    .padding([9, 13])
    .style(glass_style)
    .into()
}

// ─────────────────────────────────────────────────────────────
// MAIN VIEW
// ─────────────────────────────────────────────────────────────

fn view(state: &Poseidon) -> Element<'_, Message> {
    // Floating navigation rail
    let rail = container(
        column![
            container(
                column![
                    text("P").size(28).color(CYAN),
                    text("POSEIDON").size(8).color(WHITE),
                ]
                .spacing(2)
                .align_x(iced::Alignment::Center),
            )
            .padding([12, 5])
            .width(Length::Fill)
            .style(glass_light_style),
            Space::new().height(23),
            nav_button("◈", "HOME", Page::Dashboard, state.page),
            nav_button("⌘", "FLAGS", Page::FastFlags, state.page),
            nav_button("◇", "SYSTEM", Page::Optimization, state.page),
            Space::new().height(12),
            nav_button("▣", "RUNTIME", Page::Runtime, state.page),
            nav_button("⚙", "SETTINGS", Page::Settings, state.page),
            Space::new().height(Length::Fill),
            container(
                column![
                    text("0.2.0").size(10).color(CYAN),
                    text("LINUX").size(8).color(MUTED),
                ]
                .spacing(5)
                .align_x(iced::Alignment::Center),
            )
            .padding(10)
            .width(Length::Fill)
            .style(glass_style),
        ]
        .spacing(8)
        .padding(13)
        .height(Length::Fill),
    )
    .width(94)
    .height(Length::Fill)
    .style(rail_style);

    // Top header
    let topbar = container(
        row![
            column![
                text(state.page.title()).size(23).color(WHITE),
                text(state.page.subtitle()).size(11).color(MUTED),
            ]
            .spacing(4),
            Space::new().width(Length::Fill),
            status_indicator("CLIENT ONLINE"),
        ]
        .align_y(iced::Alignment::Center),
    )
    .padding([17, 25])
    .width(Length::Fill);

    // Page content
    let page: Element<'_, Message> = match state.page {
        // ─────────────────────────────────────────────────────
        // DASHBOARD
        // ─────────────────────────────────────────────────────

        Page::Dashboard => {
            column![
                container(
                    column![
                        text("POSEIDON  /  CONTROL SPACE")
                        .size(11)
                        .color(CYAN),

                          text("Your environment.")
                          .size(34)
                          .color(WHITE),

                          text("One place to manage your Roblox runtime and configuration.")
                          .size(13)
                          .color(MUTED),

                          Space::new().height(8),

                          row![
                              primary_button(
                                  "Launch runtime  →",
                                  Message::LaunchRuntime,
                              ),
                          action_button(
                              "Runtime settings",
                              Message::Navigate(Page::Runtime),
                          ),
                          ]
                          .spacing(11),
                    ]
                    .spacing(12),
                )
                .padding(27)
                .width(Length::Fill)
                .style(hero_style),

                row![
                    column![
                        text("ENVIRONMENT").size(10).color(MUTED),
                        glass_card(
                            "RUNTIME",
                            state.runtime_label(),
                            "Found automatically",
                        ),
                    ]
                    .spacing(10)
                    .width(Length::Fill),

                    column![
                        text("SYSTEM").size(10).color(MUTED),
                        glass_card(
                            "MEMORY USAGE",
                            &state.memory_status,
                            "Detected system RAM",
                        ),
                    ]
                    .spacing(10)
                    .width(Length::Fill),

                    column![
                        text("CONFIGURATION").size(10).color(MUTED),
                        glass_card(
                            "FASTFLAGS",
                            format!("{} saved", state.flags.len()),
                                "Locally stored entries",
                        ),
                    ]
                    .spacing(10)
                    .width(Length::Fill),
                ]
                .spacing(13),

                text("QUICK ACCESS").size(10).color(MUTED),

                row![
                    container(
                        column![
                            text("⌘").size(24).color(CYAN),
                              text("FastFlags").size(16).color(WHITE),
                              text("Manage local key/value configuration.")
                              .size(11)
                              .color(MUTED),
                              action_button(
                                  "Open manager",
                                  Message::Navigate(Page::FastFlags),
                              ),
                        ]
                        .spacing(10),
                    )
                    .padding(19)
                    .width(Length::Fill)
                    .style(glass_style),

                    container(
                        column![
                            text("◇").size(24).color(CYAN),
                              text("Optimization").size(16).color(WHITE),
                              text("Inspect system information and settings.")
                              .size(11)
                              .color(MUTED),
                              action_button(
                                  "View system",
                                  Message::Navigate(Page::Optimization),
                              ),
                        ]
                        .spacing(10),
                    )
                    .padding(19)
                    .width(Length::Fill)
                    .style(glass_style),
                ]
                .spacing(13),

                row![
                    text("SYSTEM STATUS").size(10).color(MUTED),
                    Space::new().width(Length::Fill),
                    action_button(
                        "Refresh information",
                        Message::RefreshSystem,
                    ),
                ]
                .align_y(iced::Alignment::Center),
            ]
            .spacing(17)
            .into()
        }

        // ─────────────────────────────────────────────────────
        // FASTFLAGS
        // ─────────────────────────────────────────────────────

        Page::FastFlags => {
            let mut list = column![].spacing(9);

            if state.flags.is_empty() {
                list = list.push(
                    container(
                        column![
                            text("Nothing here yet.")
                            .size(17)
                            .color(WHITE),
                              text("Your saved configuration entries will appear here.")
                              .size(11)
                              .color(MUTED),
                        ]
                        .spacing(7),
                    )
                    .padding(22)
                    .width(Length::Fill)
                    .style(glass_style),
                );
            } else {
                for (index, flag) in
                    state.flags.iter().enumerate()
                    {
                        list = list.push(
                            container(
                                row![
                                    column![
                                        text(&flag.key)
                                        .size(13)
                                        .color(WHITE),
                                      text(&flag.value)
                                      .size(11)
                                      .color(MUTED),
                                    ]
                                    .spacing(5),

                                      Space::new().width(Length::Fill),

                                      action_button(
                                          "Remove",
                                          Message::RemoveFlag(index),
                                      ),
                                ]
                                .align_y(iced::Alignment::Center),
                            )
                            .padding(13)
                            .width(Length::Fill)
                            .style(glass_style),
                        );
                    }
            }

            column![
                section_heading(
                    "FastFlags",
                    "Edits are written straight to the runtime's fflags.json.",
                ),

                container(
                    column![
                        text("FLAGS FILE")
                        .size(10)
                        .color(CYAN),

                          text(state.flags_path.display().to_string())
                          .size(12)
                          .color(WHITE),

                          text(
                              "Restart the runtime after changing flags. Roblox only honors flags on its allowlist and silently ignores the rest. true/false and numbers are saved as JSON booleans and numbers, anything else as text. Wrong path? Change it in Settings."
                          )
                          .size(11)
                          .color(MUTED),
                    ]
                    .spacing(8),
                )
                .padding(19)
                .width(Length::Fill)
                .style(glass_style),

                container(
                    column![
                        text("NEW CONFIGURATION ENTRY")
                        .size(10)
                        .color(CYAN),

                          text_input(
                              "Flag name",
                              &state.flag_key,
                          )
                          .on_input(Message::FlagKeyChanged)
                          .padding(12),

                          text_input(
                              "Flag value",
                              &state.flag_value,
                          )
                          .on_input(Message::FlagValueChanged)
                          .padding(12),

                          primary_button(
                              "Add and save entry",
                              Message::AddFlag,
                          ),
                    ]
                    .spacing(11),
                )
                .padding(19)
                .width(Length::Fill)
                .style(glass_style),

                row![
                    text("SAVED ENTRIES")
                    .size(10)
                    .color(MUTED),

                    Space::new().width(Length::Fill),

                    action_button(
                        "Reload from file",
                        Message::ReloadFlags,
                    ),
                ]
                .align_y(iced::Alignment::Center),

                scrollable(list).height(Length::Fill),
            ]
            .spacing(15)
            .into()
        }

        // ─────────────────────────────────────────────────────
        // OPTIMIZATION
        // ─────────────────────────────────────────────────────

        Page::Optimization => column![
            section_heading(
                "Optimization",
                "System information and runtime configuration groundwork.",
            ),

            row![
                glass_card(
                    "SYSTEM MEMORY",
                    &state.memory_status,
                    "Read from /proc/meminfo",
                ),

                glass_card(
                    "FPS CONTROL",
                    "Not configured",
                    "Runtime-specific support required",
                ),
            ]
            .spacing(13),

            row![
                text("SYSTEM INFORMATION")
                .size(10)
                .color(MUTED),

                Space::new().width(Length::Fill),

                action_button(
                    "Refresh",
                    Message::RefreshSystem,
                ),
            ]
            .align_y(iced::Alignment::Center),

            container(
                column![
                    text("CONFIGURATION NOTES")
                    .size(10)
                    .color(CYAN),

                      text(
                          "FPS unlock and graphics behavior depend on the selected runtime and Roblox client version. Poseidon does not claim to apply settings that the runtime has not confirmed."
                      )
                      .size(12)
                      .color(MUTED),
                ]
                .spacing(11),
            )
            .padding(20)
            .width(Length::Fill)
            .style(glass_style),

            container(
                column![
                    text("CURRENT APPROACH")
                    .size(10)
                    .color(CYAN),

                      text("Safe configuration first.")
                      .size(18)
                      .color(WHITE),

                      text(
                          "This section currently displays system information. It does not automatically modify system settings or apply unverified performance tweaks."
                      )
                      .size(12)
                      .color(MUTED),
                ]
                .spacing(9),
            )
            .padding(20)
            .width(Length::Fill)
            .style(glass_style),
        ]
        .spacing(16)
        .into(),

        // ─────────────────────────────────────────────────────
        // RUNTIME MANAGER
        // ─────────────────────────────────────────────────────

        Page::Runtime => column![
            section_heading(
                "Runtime Manager",
                "Poseidon finds Mocktail on its own and launches it.",
            ),

            container(
                column![
                    text("DETECTED RUNTIME")
                    .size(10)
                    .color(CYAN),

                      text(state.runtime_label())
                      .size(20)
                      .color(WHITE),

                      row![
                          primary_button(
                              "Launch",
                              Message::LaunchRuntime,
                          ),

                          action_button(
                              "Re-detect",
                              Message::RedetectRuntime,
                          ),
                      ]
                      .spacing(11),
                ]
                .spacing(11),
            )
            .padding(22)
            .width(Length::Fill)
            .style(glass_style),

            container(
                column![
                    text("CUSTOM EXECUTABLE (OPTIONAL)")
                    .size(10)
                    .color(CYAN),

                      text_input(
                          "Leave empty to use the detected Mocktail",
                          &state.runtime_path,
                      )
                      .on_input(Message::RuntimePathChanged)
                      .padding(13),

                      text("LAUNCH ARGUMENTS")
                      .size(10)
                      .color(CYAN),

                      text_input(
                          "Optional arguments separated by spaces",
                          &state.launch_args,
                      )
                      .on_input(Message::LaunchArgsChanged)
                      .padding(13),

                      primary_button(
                          "Save configuration",
                          Message::SaveSettings,
                      ),
                ]
                .spacing(13),
            )
            .padding(22)
            .width(Length::Fill)
            .style(glass_style),

            container(
                column![
                    text("RUNTIME INFORMATION")
                    .size(10)
                    .color(CYAN),

                      text("Automatic by default")
                      .size(17)
                      .color(WHITE),

                      text(
                          "Poseidon looks for Mocktail from Flathub (space.bigrat.mocktail), then for a `mocktail` program on your PATH. Set a custom executable only to run something else. If Mocktail is missing, Poseidon offers to install it from Flathub, and only does so when you press Install."
                      )
                      .size(12)
                      .color(MUTED),
                ]
                .spacing(10),
            )
            .padding(20)
            .width(Length::Fill)
            .style(glass_style),
        ]
        .spacing(16)
        .into(),

        // ─────────────────────────────────────────────────────
        // SETTINGS
        // ─────────────────────────────────────────────────────

        Page::Settings => column![
            section_heading(
                "Settings",
                "Configure how Poseidon Client behaves.",
            ),

            container(
                column![
                    text("CUSTOM RUNTIME EXECUTABLE (OPTIONAL)")
                    .size(10)
                    .color(CYAN),

                      text_input(
                          "Leave empty to use the detected Mocktail",
                          &state.runtime_path,
                      )
                      .on_input(Message::RuntimePathChanged)
                      .padding(13),

                      text("DEFAULT LAUNCH ARGUMENTS")
                      .size(10)
                      .color(CYAN),

                      text_input(
                          "Optional launch arguments",
                          &state.launch_args,
                      )
                      .on_input(Message::LaunchArgsChanged)
                      .padding(13),

                      text("FASTFLAGS FILE (EMPTY = AUTO-DETECT)")
                      .size(10)
                      .color(CYAN),

                      text_input(
                          &state.flags_path.display().to_string(),
                          &state.flags_path_input,
                      )
                      .on_input(Message::FlagsPathChanged)
                      .padding(13),

                      primary_button(
                          "Save settings",
                          Message::SaveSettings,
                      ),
                ]
                .spacing(13),
            )
            .padding(22)
            .width(Length::Fill)
            .style(glass_style),

            container(
                column![
                    text("STORAGE LOCATION")
                    .size(10)
                    .color(CYAN),

                      text("Configuration directory")
                      .size(15)
                      .color(WHITE),

                      text(config_dir().display().to_string())
                      .size(11)
                      .color(MUTED),
                ]
                .spacing(9),
            )
            .padding(20)
            .width(Length::Fill)
            .style(glass_style),

            text("POSEIDON CLIENT  •  VERSION 0.2.0")
            .size(10)
            .color(MUTED),
        ]
        .spacing(16)
        .into(),
    };

    // Main workspace
    let workspace = container(column![
        topbar,
        container(
            column![
                scrollable(page).height(Length::Fill),
                container(
                    row![
                        text("●").size(9).color(CYAN),
                        text(&state.status).size(10).color(MUTED),
                        Space::new().width(Length::Fill),
                        text("POSEIDON CLIENT").size(9).color(MUTED),
                    ]
                    .align_y(iced::Alignment::Center),
                )
                .padding([11, 14])
                .width(Length::Fill)
                .style(glass_style),
            ]
            .spacing(14)
            .padding([5, 25]),
        )
        .width(Length::Fill)
        .height(Length::Fill),
    ])
    .width(Length::Fill)
    .height(Length::Fill);

    // Final desktop composition
    let base: Element<'_, Message> =
        container(row![rail, workspace,].spacing(13).padding(13))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(background_style)
            .into();

    match install_dialog(state) {
        Some(dialog) => modal(base, dialog),
        None => base,
    }
}

/// The "Mocktail isn't installed" dialog, or `None` when it should be hidden.
fn install_dialog(state: &Poseidon) -> Option<Element<'_, Message>> {
    let (title, body, buttons): (&str, String, Element<'_, Message>) = match &state.install {
        InstallState::Hidden => return None,

        InstallState::Prompt => (
            "Mocktail isn't installed",
            format!(
                "Poseidon needs Mocktail to run Roblox on Linux, and it wasn't found on this computer.\n\nInstall it now from Flathub? This runs:\n\nflatpak install --user flathub {MOCKTAIL_FLATPAK_ID}\n\nIt downloads the app, which can take a few minutes."
            ),
            row![
                primary_button("Install Mocktail", Message::InstallMocktail),
                action_button("Not now", Message::DismissInstall),
            ]
            .spacing(11)
            .into(),
        ),

        InstallState::Installing => (
            "Installing Mocktail...",
            "Downloading from Flathub. This can take a few minutes, so keep Poseidon open until it finishes.".into(),
            Space::new().height(0).into(),
        ),

        InstallState::Failed(error) => (
            "Couldn't install Mocktail",
            error.clone(),
            row![
                primary_button("Try again", Message::InstallMocktail),
                action_button("Close", Message::DismissInstall),
            ]
            .spacing(11)
            .into(),
        ),
    };

    Some(
        container(
            column![
                text(title).size(20).color(WHITE),
                text(body).size(12).color(MUTED),
                buttons,
            ]
            .spacing(16),
        )
        .padding(26)
        .width(480)
        .style(hero_style)
        .into(),
    )
}

/// Draws `dialog` centered over `base`, dimming everything behind it.
/// Clicking the dimmed area closes the dialog (ignored while installing).
fn modal<'a>(base: Element<'a, Message>, dialog: Element<'a, Message>) -> Element<'a, Message> {
    stack![
        base,
        opaque(
            mouse_area(center(opaque(dialog)).style(|_| container::Style {
                background: Some(Background::Color(Color::from_rgba8(0, 0, 0, 0.72))),
                ..Default::default()
            }))
            .on_press(Message::DismissInstall)
        )
    ]
    .into()
}

// ─────────────────────────────────────────────────────────────
// TESTS
// ─────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_file(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "poseidon-test-{}-{name}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        dir.join("mocktail").join("fflags.json")
    }

    fn flag(key: &str, value: &str) -> Flag {
        Flag {
            key: key.into(),
            value: value.into(),
        }
    }

    #[test]
    fn values_get_typed() {
        assert_eq!(parse_flag_value("true"), Value::Bool(true));
        assert_eq!(parse_flag_value(" False "), Value::Bool(false));
        assert_eq!(parse_flag_value("144"), Value::from(144));
        assert_eq!(parse_flag_value("-4"), Value::from(-4));
        assert_eq!(parse_flag_value("0.5"), Value::from(0.5));
        assert_eq!(parse_flag_value("Voxel"), Value::String("Voxel".into()));
        assert_eq!(parse_flag_value("NaN"), Value::String("NaN".into()));
    }

    #[test]
    fn missing_file_means_no_flags() {
        let path = temp_file("missing");
        assert!(load_flags(&path).unwrap().is_empty());
    }

    #[test]
    fn save_then_load_round_trips_as_flat_object() {
        let path = temp_file("roundtrip");
        let flags = vec![
            flag("FFlagDebugSkyGray", "true"),
            flag("DFIntTaskSchedulerTargetFps", "144"),
            flag("FStringSomething", "hello"),
        ];

        save_flags(&path, &flags).unwrap();

        let on_disk: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(on_disk["FFlagDebugSkyGray"], Value::Bool(true));
        assert_eq!(on_disk["DFIntTaskSchedulerTargetFps"], Value::from(144));
        assert_eq!(on_disk["FStringSomething"], Value::String("hello".into()));

        let mut loaded = load_flags(&path).unwrap();
        loaded.sort_by(|a, b| a.key.cmp(&b.key));
        let values: Vec<(&str, &str)> = loaded
            .iter()
            .map(|f| (f.key.as_str(), f.value.as_str()))
            .collect();
        assert_eq!(
            values,
            vec![
                ("DFIntTaskSchedulerTargetFps", "144"),
                ("FFlagDebugSkyGray", "true"),
                ("FStringSomething", "hello"),
            ]
        );
    }

    #[test]
    fn unreadable_file_is_backed_up_before_overwrite() {
        let path = temp_file("corrupt");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "{ not json").unwrap();

        assert!(load_flags(&path).is_err());

        save_flags(&path, &[flag("FFlagX", "true")]).unwrap();

        let backup = fs::read_to_string(path.with_extension("json.bak")).unwrap();
        assert_eq!(backup, "{ not json");
        assert_eq!(load_flags(&path).unwrap().len(), 1);
    }

    fn flatpak_spec() -> LaunchSpec {
        LaunchSpec {
            program: "flatpak".into(),
            args: vec!["run".into(), MOCKTAIL_FLATPAK_ID.into()],
            label: "Mocktail (Flatpak)".into(),
        }
    }

    #[test]
    fn find_in_path_only_returns_executables() {
        use std::os::unix::fs::PermissionsExt;

        let dir = std::env::temp_dir().join(format!("poseidon-test-{}-path", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        let plain = dir.join("mocktail");
        fs::write(&plain, "#!/bin/sh\n").unwrap();
        fs::set_permissions(&plain, fs::Permissions::from_mode(0o644)).unwrap();

        // Present but not executable: not a match.
        assert_eq!(find_in_path("mocktail", [dir.clone()]), None);

        fs::set_permissions(&plain, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(find_in_path("mocktail", [dir.clone()]), Some(plain));

        assert_eq!(find_in_path("not-there", [dir]), None);
    }

    #[test]
    fn detected_runtime_is_used_with_extra_args_appended() {
        let spec = build_launch("", "--foo  --bar", Some(&flatpak_spec())).unwrap();

        assert_eq!(spec.program, "flatpak");
        assert_eq!(spec.args, ["run", MOCKTAIL_FLATPAK_ID, "--foo", "--bar"]);
    }

    #[test]
    fn custom_executable_overrides_detection() {
        let spec = build_launch("  /opt/mocktail/bin/mocktail ", "", Some(&flatpak_spec())).unwrap();

        assert_eq!(spec.program, "/opt/mocktail/bin/mocktail");
        assert!(spec.args.is_empty());
    }

    #[test]
    fn nothing_found_tells_the_user_how_to_install() {
        let err = build_launch("   ", "", None).unwrap_err();

        assert!(err.contains("flatpak install flathub space.bigrat.mocktail"));
    }

    #[test]
    fn custom_path_wins_over_detection() {
        let config = AppConfig {
            flags_path: "/tmp/custom/fflags.json".into(),
            ..Default::default()
        };
        assert_eq!(
            resolve_flags_path(&config, Some(&flatpak_spec())),
            PathBuf::from("/tmp/custom/fflags.json")
        );
    }

    #[test]
    fn flatpak_runtime_uses_the_flatpak_flags_file() {
        // Needs $HOME to build the path; skip quietly if it isn't set.
        if home_dir().is_none() {
            return;
        }

        let path = resolve_flags_path(&AppConfig::default(), Some(&flatpak_spec()));

        assert!(path.ends_with(".var/app/space.bigrat.mocktail/config/mocktail/fflags.json"));
    }

    #[test]
    fn tail_lines_keeps_the_last_non_empty_lines() {
        let text = "one\n\ntwo\nthree\n\nfour\n";

        assert_eq!(tail_lines(text, 2), "three\nfour");
        assert_eq!(tail_lines(text, 10), "one\ntwo\nthree\nfour");
        assert_eq!(tail_lines("", 3), "");
    }

    #[test]
    fn install_dialog_can_be_dismissed_unless_installing() {
        let mut state = Poseidon::new();

        state.install = InstallState::Prompt;
        let _ = update(&mut state, Message::DismissInstall);
        assert_eq!(state.install, InstallState::Hidden);

        state.install = InstallState::Installing;
        let _ = update(&mut state, Message::DismissInstall);
        assert_eq!(state.install, InstallState::Installing);

        state.install = InstallState::Failed("boom".into());
        let _ = update(&mut state, Message::DismissInstall);
        assert_eq!(state.install, InstallState::Hidden);
    }

    #[test]
    fn failed_install_shows_the_error_and_allows_retry() {
        let mut state = Poseidon::new();
        state.install = InstallState::Installing;

        let _ = update(
            &mut state,
            Message::InstallFinished(Err("no network".into())),
        );

        assert_eq!(state.install, InstallState::Failed("no network".into()));
    }

    #[test]
    fn launching_with_nothing_installed_opens_the_prompt() {
        let mut state = Poseidon::new();
        state.detected = None;
        state.runtime_path.clear();
        state.install = InstallState::Hidden;

        let _ = update(&mut state, Message::LaunchRuntime);

        assert_eq!(state.install, InstallState::Prompt);
    }
}
