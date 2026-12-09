//! SigmaOS-install2 — unattended/preseed installer backend.
//!
//! Parses SigmaOS answer files (`key=value`), validates the
//! install plan (disk, locale, user, disk-encryption choice),
//! and emits an ordered install-step checklist. Inspired by
//! Debian preseed and archinstall config conventions.

use std::collections::BTreeMap;
use std::path::Path;

/// Configuration for SigmaOS-install2
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub enabled: bool,
    pub version: String,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            enabled: true,
            version: String::from("0.1.0"),
        }
    }
}

pub fn init(config: Config) -> Result<String, String> {
    if !config.enabled {
        return Err(String::from("Component is disabled"));
    }
    Ok(format!("SigmaOS-install2 v{} initialised", config.version))
}

/// A parsed answer file.
#[derive(Debug, Default)]
pub struct AnswerFile {
    pub values: BTreeMap<String, String>,
}

impl AnswerFile {
    /// Parse `key=value` lines; `#` comments, optional quotes.
    pub fn parse(text: &str) -> Self {
        let mut af = Self::default();
        for line in text.lines() {
            let t = line.trim();
            if t.is_empty() || t.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = t.split_once('=') {
                af.values.insert(
                    k.trim().to_string(),
                    v.trim().trim_matches('"').trim_matches('\'').to_string(),
                );
            }
        }
        af
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        Ok(Self::parse(&text))
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(|s| s.as_str())
    }
}

/// Filesystem types the installer accepts.
pub const ALLOWED_FS: &[&str] = &["ext4", "btrfs", "xfs", "fat32", "vfat", "swap"];

/// Validated install plan.
#[derive(Debug, Clone)]
pub struct InstallPlan {
    pub disk: String, // e.g. /dev/nvme0n1 or "auto"
    pub locale: String,
    pub timezone: String,
    pub hostname: String,
    pub username: String,
    pub use_luks: bool,
    pub encryption_password_env: Option<String>,
    pub filesystem: String,
    pub packages_extra: Vec<String>,
    pub bootloader: String, // "systemd-boot" | "grub" | "auto"
}

impl InstallPlan {
    /// Build plan from answer file; returns problems list.
    pub fn from_answers(af: &AnswerFile) -> (Option<Self>, Vec<String>) {
        let mut problems = Vec::new();
        let disk = af.get("disk").unwrap_or("auto").to_string();
        let locale = af.get("locale").unwrap_or("en_US.UTF-8").to_string();
        let timezone = af.get("timezone").unwrap_or("UTC").to_string();
        let hostname = af.get("hostname").unwrap_or("sigmaos").to_string();
        let username = af.get("username").unwrap_or("user").to_string();
        let fs = af.get("filesystem").unwrap_or("ext4").to_string();
        let luks = af.get("encryption").unwrap_or("no") == "yes";
        let luks_pw = af.get("encryption_password_env").map(str::to_string);
        let bootloader = af.get("bootloader").unwrap_or("auto").to_string();
        let packages_extra: Vec<String> = af
            .get("packages")
            .map(|p| p.split_whitespace().map(str::to_string).collect())
            .unwrap_or_default();

        // validation
        if !ALLOWED_FS.contains(&fs.as_str()) {
            problems.push(format!("unsupported filesystem {fs}"));
        }
        if username.is_empty() || username.contains(' ') {
            problems.push(format!("invalid username {username:?}"));
        }
        if luks && luks_pw.is_none() {
            problems.push("encryption=yes requires encryption_password_env".into());
        }
        if !matches!(
            bootloader.as_str(),
            "auto" | "systemd-boot" | "grub" | "limine"
        ) {
            problems.push(format!("unknown bootloader {bootloader}"));
        }
        if disk.starts_with("/dev/") && !Path::new(&disk).exists() {
            problems.push(format!("disk {disk} not present"));
        }

        let plan = InstallPlan {
            disk,
            locale,
            timezone,
            hostname,
            username,
            use_luks: luks,
            encryption_password_env: luks_pw,
            filesystem: fs,
            packages_extra,
            bootloader,
        };
        if problems.is_empty() {
            (Some(plan), problems)
        } else {
            (None, problems)
        }
    }

    /// Ordered install steps (dry-run checklist).
    pub fn steps(&self) -> Vec<String> {
        let mut v = vec![
            format!("partition {}", self.disk),
            format!("create filesystems ({})", self.filesystem),
        ];
        if self.use_luks {
            v.push("setup LUKS encryption".into());
        }
        v.extend([
            "mount target".to_string(),
            format!("install base system (locale={})", self.locale),
            format!(
                "configure timezone {} hostname {}",
                self.timezone, self.hostname
            ),
            format!("create user {}", self.username),
            format!("install bootloader ({})", self.bootloader),
        ]);
        if !self.packages_extra.is_empty() {
            v.push(format!(
                "install extra packages: {}",
                self.packages_extra.join(" ")
            ));
        }
        v.push("reboot".into());
        v
    }

    /// Render an equivalent preseed file (round-trip).
    pub fn to_answer_file(&self) -> String {
        let mut s = String::new();
        let kv = [
            ("disk", self.disk.as_str()),
            ("locale", self.locale.as_str()),
            ("timezone", self.timezone.as_str()),
            ("hostname", self.hostname.as_str()),
            ("username", self.username.as_str()),
            ("filesystem", self.filesystem.as_str()),
            ("encryption", if self.use_luks { "yes" } else { "no" }),
            ("bootloader", self.bootloader.as_str()),
        ];
        for (k, v) in kv {
            s.push_str(&format!("{k}={v}\n"));
        }
        if !self.packages_extra.is_empty() {
            s.push_str(&format!("packages={}\n", self.packages_extra.join(" ")));
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_install2_config() {
        assert!(Config::default().enabled);
        assert!(init(Config::default()).is_ok());
    }

    #[test]
    fn parses_answer_file() {
        let af = AnswerFile::parse("# comment\ndisk=/dev/sda\nlocale=\"en_GB.UTF-8\"\n");
        assert_eq!(af.get("disk"), Some("/dev/sda"));
        assert_eq!(af.get("locale"), Some("en_GB.UTF-8"));
    }

    #[test]
    fn plan_validation() {
        let af = AnswerFile::parse("disk=auto\nusername=alice\nencryption=yes\n");
        let (plan, problems) = InstallPlan::from_answers(&af);
        assert!(plan.is_none());
        assert!(problems
            .iter()
            .any(|p| p.contains("encryption_password_env")));
    }

    #[test]
    fn plan_steps_and_roundtrip() {
        let af = AnswerFile::parse("username=bob\nlocale=C.UTF-8\nfilesystem=btrfs\n");
        let (plan, problems) = InstallPlan::from_answers(&af);
        assert!(problems.is_empty());
        let p = plan.unwrap();
        assert!(p.steps().iter().any(|s| s.contains("btrfs")));
        let af2 = AnswerFile::parse(&p.to_answer_file());
        assert_eq!(af2.get("username"), Some("bob"));
    }
}
