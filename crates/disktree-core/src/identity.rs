//! Identity captured on the scanned machine, never inferred from an alias.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostIdentity {
    pub hostname: String,
    pub machine_id: Option<String>,
}

impl HostIdentity {
    pub fn current() -> Option<Self> {
        let hostname = if cfg!(target_os = "linux") {
            std::fs::read_to_string("/proc/sys/kernel/hostname").ok()?
        } else if cfg!(windows)
            && let Ok(name) = std::env::var("COMPUTERNAME")
            && !name.trim().is_empty()
        {
            name
        } else {
            let mut command = std::process::Command::new("hostname");
            #[cfg(windows)]
            std::os::windows::process::CommandExt::creation_flags(
                &mut command,
                0x0800_0000, // CREATE_NO_WINDOW
            );
            String::from_utf8(command.output().ok()?.stdout).ok()?
        };
        let hostname = hostname.trim().to_owned();
        if hostname.is_empty()
            || !hostname
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || ".-_".contains(c))
        {
            return None;
        }
        let machine_id = std::fs::read_to_string("/etc/machine-id")
            .ok()
            .map(|id| id.trim().to_owned())
            .filter(|id| {
                id.len() == 32 && id.bytes().all(|c| c.is_ascii_hexdigit())
            });
        Some(Self {
            hostname,
            machine_id,
        })
    }
}
