use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum OsFamily {
    Debian,
    RedHat,
    Arch,
    Suse,
    Unknown(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackageAction {
    Install,
    Uninstall,
    UpdateAll,
    UpgradeAll,
}

impl std::fmt::Display for OsFamily {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OsFamily::Debian => write!(f, "Debian"),
            OsFamily::RedHat => write!(f, "RedHat"),
            OsFamily::Arch => write!(f, "Arch"),
            OsFamily::Suse => write!(f, "Suse"),
            OsFamily::Unknown(value) => write!(f, "{value}"),
        }
    }
}

impl OsFamily {
    pub fn from_os_release(data: &str) -> Self {
        let id = parse_os_release_value(data, "ID");
        let id_like = parse_os_release_value(data, "ID_LIKE");
        let pretty_name =
            parse_os_release_value(data, "PRETTY_NAME").unwrap_or_else(|| "Unknown".to_string());

        let identifiers = format!(
            "{} {}",
            id.clone().unwrap_or_default().to_lowercase(),
            id_like.clone().unwrap_or_default().to_lowercase()
        );

        if identifiers.contains("ubuntu") || identifiers.contains("debian") {
            OsFamily::Debian
        } else if identifiers.contains("raspbian")
            || identifiers.contains("linuxmint")
            || identifiers.contains("pop")
            || identifiers.contains("kali")
        {
            OsFamily::Debian
        } else if identifiers.contains("rhel")
            || identifiers.contains("fedora")
            || identifiers.contains("centos")
            || identifiers.contains("redhat")
            || identifiers.contains("rocky")
            || identifiers.contains("almalinux")
            || identifiers.contains("amzn")
        {
            OsFamily::RedHat
        } else if identifiers.contains("arch") || identifiers.contains("manjaro") {
            OsFamily::Arch
        } else if identifiers.contains("suse") || identifiers.contains("opensuse") {
            OsFamily::Suse
        } else {
            OsFamily::Unknown(pretty_name)
        }
    }

    pub fn command_for(&self, action: PackageAction) -> Option<&'static str> {
        match (self, action) {
            (OsFamily::Debian, PackageAction::Install) => Some("apt-get install -y"),
            (OsFamily::Debian, PackageAction::Uninstall) => Some("apt-get remove -y"),
            (OsFamily::Debian, PackageAction::UpdateAll) => Some("apt-get update"),
            (OsFamily::Debian, PackageAction::UpgradeAll) => Some("apt-get upgrade -y"),
            (OsFamily::RedHat, PackageAction::Install) => Some("dnf install -y"),
            (OsFamily::RedHat, PackageAction::Uninstall) => Some("dnf remove -y"),
            (OsFamily::RedHat, PackageAction::UpdateAll) => Some("dnf makecache --refresh"),
            (OsFamily::RedHat, PackageAction::UpgradeAll) => Some("dnf upgrade -y"),
            (OsFamily::Arch, PackageAction::Install) => Some("pacman -S --noconfirm"),
            (OsFamily::Arch, PackageAction::Uninstall) => Some("pacman -R --noconfirm"),
            (OsFamily::Arch, PackageAction::UpdateAll) => Some("pacman -Sy"),
            (OsFamily::Arch, PackageAction::UpgradeAll) => Some("pacman -Syu --noconfirm"),
            (OsFamily::Suse, PackageAction::Install) => Some("zypper install -y"),
            (OsFamily::Suse, PackageAction::Uninstall) => Some("zypper remove -y"),
            (OsFamily::Suse, PackageAction::UpdateAll) => Some("zypper refresh"),
            (OsFamily::Suse, PackageAction::UpgradeAll) => Some("zypper update -y"),
            (OsFamily::Unknown(_), _) => None,
        }
    }
}

pub fn copy_to_remote_string(username: &str, ip: &str, dst_path: &str) -> String {
    format!("{}@{}:{}", username, ip, dst_path)
}

pub fn representing_labels_as_string(vector: &[String]) -> String {
    vector.join(", ")
}

pub fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\"'\"'"))
}

pub fn shell_quote_words(value: &str) -> String {
    value
        .split_whitespace()
        .map(shell_quote)
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn wrap_remote_command(command: &str, use_sudo: bool) -> String {
    if use_sudo {
        format!("sudo -S -p '' sh -c {}", shell_quote(command))
    } else {
        format!("sh -c {}", shell_quote(command))
    }
}

fn parse_os_release_value(data: &str, key: &str) -> Option<String> {
    data.lines().find_map(|line| {
        let prefix = format!("{key}=");
        line.strip_prefix(&prefix)
            .map(|value| value.trim().trim_matches('"').to_string())
    })
}

#[cfg(test)]
mod tests {
    use super::{
        copy_to_remote_string, shell_quote, shell_quote_words, wrap_remote_command, OsFamily,
        PackageAction,
    };

    #[test]
    fn parse_ubuntu_os_release_as_debian_family() {
        let data = r#"NAME="Ubuntu"
VERSION="22.04.4 LTS (Jammy Jellyfish)"
ID=ubuntu
ID_LIKE=debian
PRETTY_NAME="Ubuntu 22.04.4 LTS""#;

        assert_eq!(OsFamily::from_os_release(data), OsFamily::Debian);
    }

    #[test]
    fn parse_fedora_os_release_as_redhat_family() {
        let data = r#"NAME=Fedora Linux
ID=fedora
PRETTY_NAME="Fedora Linux 40""#;

        assert_eq!(OsFamily::from_os_release(data), OsFamily::RedHat);
    }

    #[test]
    fn unknown_os_release_keeps_pretty_name() {
        let data = r#"PRETTY_NAME="Mystery Linux""#;

        assert_eq!(
            OsFamily::from_os_release(data),
            OsFamily::Unknown("Mystery Linux".to_string())
        );
    }

    #[test]
    fn shell_quote_escapes_single_quotes() {
        assert_eq!(shell_quote("it's ok"), "'it'\"'\"'s ok'");
    }

    #[test]
    fn shell_quote_words_supports_multiple_packages() {
        assert_eq!(shell_quote_words("git curl"), "'git' 'curl'");
    }

    #[test]
    fn wrap_remote_command_uses_sudo_when_requested() {
        let command = wrap_remote_command("apt-get update", true);
        assert!(command.starts_with("sudo -S -p '' sh -c "));
    }

    #[test]
    fn copy_to_remote_builder_formats_target() {
        assert_eq!(
            copy_to_remote_string("ubuntu", "127.0.0.1", "/tmp"),
            "ubuntu@127.0.0.1:/tmp"
        );
    }

    #[test]
    fn package_commands_are_resolved_by_os_family() {
        assert_eq!(
            OsFamily::Debian.command_for(PackageAction::Install),
            Some("apt-get install -y")
        );
        assert_eq!(
            OsFamily::Unknown("x".to_string()).command_for(PackageAction::Install),
            None
        );
    }
}
