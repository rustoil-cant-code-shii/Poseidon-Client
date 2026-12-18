use iced::widget::{Space, button, column, container, row, scrollable, text, text_input};
use iced::{Background, Color, Element, Length, Theme};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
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
struct AppConfig {
    runtime_path: String,
    flags: Vec<Flag>,
    launch_args: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Flag {
    key: String,
    value: String,
}

struct Poseidon {
    page: Page,
    config: AppConfig,
    flag_key: String,
    flag_value: String,
    runtime_path: String,
    launch_args: String,
    status: String,
    memory_status: String,
}

#[derive(Debug, Clone)]
enum Message {
    Navigate(Page),
    FlagKeyChanged(String),
    FlagValueChanged(String),
    AddFlag,
    RemoveFlag(usize),
    RuntimePathChanged(String),
    LaunchArgsChanged(String),
    SaveSettings,
    LaunchRuntime,
    RefreshSystem,
    ExportFlags,
    ImportFlags,
}

impl Poseidon {
    fn new() -> Self {
        let config = load_config();

        let runtime_path = config.runtime_path.clone();
        let launch_args = config.launch_args.clone();
        let memory_status = memory_summary();

        Self {
            page: Page::Dashboard,
            config,
            flag_key: String::new(),
            flag_value: String::new(),
            runtime_path,
            launch_args,
            status: "System initialized".into(),
            memory_status,
        }
    }
}

// ─────────────────────────────────────────────────────────────
// FILE STORAGE
// ─────────────────────────────────────────────────────────────

fn config_dir() -> PathBuf {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));

    home.join(".config").join("poseidon-client")
}

fn config_path() -> PathBuf {
    config_dir().join("config.json")
}

fn flags_path() -> PathBuf {
    config_dir().join("fastflags.json")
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

fn save_flags(config: &AppConfig) -> Result<(), String> {
    fs::create_dir_all(config_dir()).map_err(|e| e.to_string())?;

    let json = serde_json::to_string_pretty(&config.flags).map_err(|e| e.to_string())?;

    fs::write(flags_path(), json).map_err(|e| e.to_string())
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

fn update(state: &mut Poseidon, message: Message) {
    match message {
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

            if state.config.flags.iter().any(|f| f.key == key) {
                state.status = "That flag already exists.".into();
                return;
            }

            state.config.flags.push(Flag {
                key,
                value: state.flag_value.clone(),
            });

            state.flag_key.clear();
            state.flag_value.clear();

            match save_flags(&state.config) {
                Ok(()) => state.status = "FastFlag saved.".into(),
                Err(e) => state.status = format!("Could not save flags: {e}"),
            }
        }

        Message::RemoveFlag(index) => {
            if index < state.config.flags.len() {
                state.config.flags.remove(index);

                match save_flags(&state.config) {
                    Ok(()) => state.status = "FastFlag removed.".into(),
                    Err(e) => state.status = format!("Could not save flags: {e}"),
                }
            }
        }

        Message::RuntimePathChanged(value) => {
            state.runtime_path = value;
        }

        Message::LaunchArgsChanged(value) => {
            state.launch_args = value;
        }

        Message::SaveSettings => {
            state.config.runtime_path = state.runtime_path.trim().to_string();

            state.config.launch_args = state.launch_args.clone();

            match save_config(&state.config) {
                Ok(()) => state.status = "Settings saved.".into(),
                Err(e) => state.status = format!("Could not save settings: {e}"),
            }
        }

        Message::LaunchRuntime => {
            let executable = state.runtime_path.trim();

            if executable.is_empty() {
                state.status = "Set the runtime executable path in Settings first.".into();
                return;
            }

            let args: Vec<&str> = state.launch_args.split_whitespace().collect();

            match Command::new(executable).args(args).spawn() {
                Ok(_) => state.status = "Runtime process started.".into(),
                Err(e) => state.status = format!("Launch failed: {e}"),
            }
        }

        Message::RefreshSystem => {
            state.memory_status = memory_summary();
            state.status = "System information refreshed.".into();
        }

        Message::ExportFlags => {
            let result = (|| -> Result<(), String> {
                fs::create_dir_all(config_dir()).map_err(|e| e.to_string())?;

                let json =
                    serde_json::to_string_pretty(&state.config.flags).map_err(|e| e.to_string())?;

                fs::write(flags_path(), json).map_err(|e| e.to_string())
            })();

            state.status = match result {
                Ok(()) => {
                    format!("Flags exported to {}", flags_path().display())
                }
                Err(e) => format!("Export failed: {e}"),
            };
        }

        Message::ImportFlags => {
            let result = fs::read_to_string(flags_path())
                .map_err(|e| e.to_string())
                .and_then(|s| serde_json::from_str::<Vec<Flag>>(&s).map_err(|e| e.to_string()));

            match result {
                Ok(flags) => {
                    state.config.flags = flags;

                    state.status =
                        format!("Loaded {} flags from local file.", state.config.flags.len());
                }

                Err(e) => state.status = format!("Import failed: {e}"),
            }
        }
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
                            if state.runtime_path.is_empty() {
                                "Not configured"
                            } else {
                                "Configured"
                            },
                            "Executable configuration",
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
                            format!("{} saved", state.config.flags.len()),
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

            if state.config.flags.is_empty() {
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
                    state.config.flags.iter().enumerate()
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
                    "Create and manage locally stored key/value entries.",
                ),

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
                        "Reload",
                        Message::ImportFlags,
                    ),

                    action_button(
                        "Export JSON",
                        Message::ExportFlags,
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
                "Configure and launch an installed compatible runtime.",
            ),

            container(
                column![
                    text("EXECUTABLE LOCATION")
                    .size(10)
                    .color(CYAN),

                      text_input(
                          "/path/to/runtime executable",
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

                      row![
                          primary_button(
                              "Save configuration",
                              Message::SaveSettings,
                          ),

                          action_button(
                              "Launch runtime",
                              Message::LaunchRuntime,
                          ),
                      ]
                      .spacing(11),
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

                      text("Manual runtime configuration")
                      .size(17)
                      .color(WHITE),

                      text(
                          "Poseidon launches the executable path you provide. It does not automatically download third-party binaries. Only run software from sources you trust."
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
                    text("RUNTIME EXECUTABLE")
                    .size(10)
                    .color(CYAN),

                      text_input(
                          "/path/to/runtime executable",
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
    container(row![rail, workspace,].spacing(13).padding(13))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(background_style)
        .into()
}
