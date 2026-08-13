use std::fs;

#[derive(Debug, Clone)]
pub struct OsInfo {
    pub id: String,
    pub name: String,
}

pub fn detect() -> OsInfo {
    let content = fs::read_to_string("/etc/os-release").unwrap_or_default();

    let mut id = String::from("linux");
    let mut name = String::from("Linux");

    for line in content.lines() {
        if let Some(value) = line.strip_prefix("ID=") {
            id = value.trim_matches('"').to_lowercase();
        }

        if let Some(value) = line.strip_prefix("PRETTY_NAME=") {
            name = value.trim_matches('"').trim_matches('\'').to_string();
        }
    }

    OsInfo { id, name }
}
