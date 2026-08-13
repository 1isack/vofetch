mod logos;
mod os;

use std::env;
use std::process::Command;

fn command_output(command: &str, args: &[&str]) -> String {
    Command::new(command)
        .args(args)
        .output()
        .ok()
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
        .unwrap_or_default()
}

fn username() -> String {
    env::var("USER").unwrap_or_else(|_| "unknown".into())
}

fn hostname() -> String {
    command_output("hostname", &[])
}

fn kernel() -> String {
    command_output("uname", &["-sr"])
}

fn uptime() -> String {
    command_output("uptime", &["-p"])
        .strip_prefix("up ")
        .unwrap_or("")
        .to_string()
}

fn shell() -> String {
    env::var("SHELL")
        .ok()
        .and_then(|s| s.rsplit('/').next().map(str::to_string))
        .unwrap_or_else(|| "unknown".into())
}

fn has_command(command: &str) -> bool {
    Command::new("sh")
        .args(["-c", &format!("command -v {command} >/dev/null 2>&1")])
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

fn package_count(command: &str) -> String {
    command_output("sh", &["-c", command])
}

fn command_exists(command: &str) -> bool {
    Command::new("sh")
        .args(["-c", &format!("command -v {command} >/dev/null 2>&1")])
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

fn count_command(command: &str, args: &[&str]) -> Option<String> {
    if !command_exists(command) {
        return None;
    }

    let count = command_output(command, args);

    if count.is_empty() || count == "0" {
        None
    } else {
        Some(count)
    }
}

fn packages() -> String {
    let mut packages = Vec::new();

    // Native package managers
    if let Some(n) = count_command(
        "sh",
        &[
            "-c",
            "emerge --info >/dev/null 2>&1 && qlist -I 2>/dev/null | wc -l",
        ],
    ) {
        packages.push(format!("{n} (emerge)"));
    }

    if let Some(n) = count_command("sh", &["-c", "pacman -Q 2>/dev/null | wc -l"]) {
        packages.push(format!("{n} (pacman)"));
    }

    if let Some(n) = count_command(
        "sh",
        &[
            "-c",
            "dpkg-query -W -f '${binary:Package}\\n' 2>/dev/null | wc -l",
        ],
    ) {
        packages.push(format!("{n} (dpkg)"));
    }

    if let Some(n) = count_command("sh", &["-c", "rpm -qa 2>/dev/null | wc -l"]) {
        packages.push(format!("{n} (rpm)"));
    }

    if let Some(n) = count_command("sh", &["-c", "xbps-query -l 2>/dev/null | wc -l"]) {
        packages.push(format!("{n} (xbps)"));
    }

    if let Some(n) = count_command(
        "sh",
        &[
            "-c",
            "nix-store -q --requisites /run/current-system 2>/dev/null | wc -l",
        ],
    ) {
        packages.push(format!("{n} (nix)"));
    }

    // Flatpak
    if let Some(n) = count_command("sh", &["-c", "flatpak list --system 2>/dev/null | wc -l"]) {
        packages.push(format!("{n} (flatpak-system)"));
    }

    if let Some(n) = count_command("sh", &["-c", "flatpak list --user 2>/dev/null | wc -l"]) {
        packages.push(format!("{n} (flatpak-user)"));
    }

    // Python
    if let Some(n) = count_command(
        "sh",
        &[
            "-c",
            "pip list --format=freeze 2>/dev/null | tail -n +3 | wc -l",
        ],
    ) {
        packages.push(format!("{n} (pip)"));
    }

    if let Some(n) = count_command(
        "sh",
        &["-c", "pipx list 2>/dev/null | grep '^  package ' | wc -l"],
    ) {
        packages.push(format!("{n} (pipx)"));
    }

    // Rust
    if let Some(n) = count_command(
        "sh",
        &[
            "-c",
            "cargo install --list 2>/dev/null | grep -E '^[^ ]+ v[0-9]' | wc -l",
        ],
    ) {
        packages.push(format!("{n} (cargo)"));
    }

    // Node.js
    if let Some(n) = count_command(
        "sh",
        &[
            "-c",
            "npm list -g --depth=0 2>/dev/null | tail -n +2 | wc -l",
        ],
    ) {
        packages.push(format!("{n} (npm)"));
    }

    if let Some(n) = count_command(
        "sh",
        &[
            "-c",
            "pnpm list -g --depth=0 2>/dev/null | tail -n +2 | wc -l",
        ],
    ) {
        packages.push(format!("{n} (pnpm)"));
    }

    if let Some(n) = count_command(
        "sh",
        &[
            "-c",
            "yarn global list --depth=0 2>/dev/null | grep -E '^info.*─' | wc -l",
        ],
    ) {
        packages.push(format!("{n} (yarn)"));
    }

    // Ruby
    if let Some(n) = count_command("sh", &["-c", "gem list --local 2>/dev/null | wc -l"]) {
        packages.push(format!("{n} (gem)"));
    }

    // Snap
    if let Some(n) = count_command("sh", &["-c", "snap list 2>/dev/null | tail -n +2 | wc -l"]) {
        packages.push(format!("{n} (snap)"));
    }

    // Steam
    let steam_paths = [
        "$HOME/.steam/steam/steamapps",
        "$HOME/.local/share/Steam/steamapps",
    ];

    for path in steam_paths {
        let command = format!(
            "find {path} -maxdepth 1 -type f -name 'appmanifest_*.acf' 2>/dev/null | wc -l"
        );

        if let Some(n) = count_command("sh", &["-c", &command]) {
            packages.push(format!("{n} (steam)"));
            break;
        }
    }

    if packages.is_empty() {
        "unknown".into()
    } else {
        packages.join(" | ")
    }
}

fn print_info(os: &os::OsInfo) {
    let user = username();
    let host = hostname();

    println!("{user}@{host}");
    println!("OS:        {}", os.name);
    println!("KERNEL:    {}", kernel());
    println!("UPTIME:    {}", uptime());
    println!("PACKAGES:  {}", packages());
    println!("SHELL:     {}", shell());
}

fn terminal_colors() -> String {
    let colors = [
        "\x1b[40m  \x1b[0m",
        "\x1b[41m  \x1b[0m",
        "\x1b[42m  \x1b[0m",
        "\x1b[43m  \x1b[0m",
        "\x1b[44m  \x1b[0m",
        "\x1b[45m  \x1b[0m",
        "\x1b[46m  \x1b[0m",
        "\x1b[47m  \x1b[0m",
    ];

    colors.join("")
}

fn colorize_logo(logo: &str) -> String {
    logo.replace("${c0}", "\x1b[34m")
        .replace("${c1}", "\x1b[36m")
        .replace("${c2}", "\x1b[32m")
        .replace("${reset}", "\x1b[0m")
}

fn visible_width(s: &str) -> usize {
    let mut width = 0;
    let mut chars = s.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '\x1b' {
            if chars.peek() == Some(&'[') {
                chars.next();

                while let Some(c) = chars.next() {
                    if c == 'm' {
                        break;
                    }
                }
            }
        } else {
            width += 1;
        }
    }

    width
}

fn format_info(os: &os::OsInfo) -> String {
    let user_color = "\x1b[36m";
    let label_color = "\x1b[34m";
    let value_color = "\x1b[37m";
    let reset = "\x1b[0m";

    format!(
        "{user_color}{}@{}{reset}\n\
{label_color}OS:        {value_color}{}{reset}\n\
{label_color}KERNEL:    {value_color}{}{reset}\n\
{label_color}UPTIME:    {value_color}{}{reset}\n\
{label_color}PACKAGES:  {value_color}{}{reset}\n\
{label_color}SHELL:     {value_color}{}{reset}\n\
{label_color}COLORS:    {value_color}{}{reset}",
        username(),
        hostname(),
        os.name,
        kernel(),
        uptime(),
        packages(),
        shell(),
        terminal_colors(),
    )
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    let logo_name = args
        .iter()
        .position(|arg| arg == "-l" || arg == "--logo")
        .and_then(|i| args.get(i + 1))
        .map(String::as_str);

    let os = os::detect();

    let raw_logo = match logo_name {
        Some(name) => logos::get(name).unwrap_or(""),
        None => logos::get(&os.id)
            .or_else(|| logos::get("linux"))
            .unwrap_or(""),
    };

    let logo = colorize_logo(raw_logo);
    let info = format_info(&os);

    let logo_lines: Vec<&str> = logo.lines().collect();
    let info_lines: Vec<&str> = info.lines().collect();

    let logo_width = logo_lines
        .iter()
        .map(|line| visible_width(line))
        .max()
        .unwrap_or(0);

    let info_column = logo_width + 4;

    let rows = logo_lines.len().max(info_lines.len());

    for i in 0..rows {
        let left = logo_lines.get(i).copied().unwrap_or("");
        let right = info_lines.get(i).copied().unwrap_or("");

        let left_width = visible_width(left);
        let padding = info_column.saturating_sub(left_width);

        println!("{}{}{}", left, " ".repeat(padding), right);
    }
}
