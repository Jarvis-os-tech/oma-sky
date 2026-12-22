//! Safe, shell-free Linux launcher for `open "..."` commands.
//!
//! Only safe HTTP(S)/mailto URLs, existing local paths/directories (with `~/`
//! expansion), valid desktop IDs (`gtk-launch`), or exact executable names on
//! `$PATH` are spawned. No shell (`sh -c`) is ever invoked.

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenKind {
    /// `http://`, `https://`, or `mailto:` URL handed to `xdg-open`.
    Url(String),
    /// Existing local file or directory handed to `xdg-open`.
    Path(PathBuf),
    /// `.desktop` ID handed to `gtk-launch`.
    DesktopId(String),
    /// Bare app name resolved against desktop entries or exact `$PATH` lookup.
    AppName(String),
}

fn expand_home(raw: &str, home: Option<&Path>) -> PathBuf {
    if raw == "~"
        && let Some(h) = home
    {
        return h.to_path_buf();
    }
    if let Some(rest) = raw.strip_prefix("~/")
        && let Some(h) = home
    {
        return h.join(rest);
    }
    PathBuf::from(raw)
}

fn is_safe_desktop_id(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('-')
        && !s.contains('/')
        && !s.contains('\\')
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
}

pub fn classify_target(raw: &str, home: Option<&Path>) -> Result<OpenKind, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("bad_command: empty open target".into());
    }
    if trimmed.chars().any(|c| c.is_control()) {
        return Err("bad_command: control character in open target".into());
    }
    if trimmed.starts_with('-') {
        return Err("bad_command: open target cannot start with '-'".into());
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("https://") || lower.starts_with("http://") || lower.starts_with("mailto:") {
        return Ok(OpenKind::Url(trimmed.to_string()));
    }
    if let Some((scheme, _)) = lower.split_once(':')
        && !scheme.is_empty()
        && scheme
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
        && !trimmed.starts_with('/')
        && !trimmed.starts_with('~')
    {
        return Err(format!("bad_command: unsupported URL scheme '{scheme}:'"));
    }
    if trimmed.starts_with('/') || trimmed.starts_with("~/") || trimmed == "~" || trimmed.starts_with("./") {
        let path = expand_home(trimmed, home);
        if path.exists() {
            return Ok(OpenKind::Path(path));
        }
        return Err(format!("open_failed: path does not exist: {trimmed}"));
    }
    if let Some(id) = trimmed.strip_suffix(".desktop") {
        if is_safe_desktop_id(id) {
            return Ok(OpenKind::DesktopId(id.to_string()));
        }
        return Err("bad_command: invalid desktop entry id".into());
    }
    // Check common well-known folder names under $HOME (e.g., `open "Downloads"`).
    if let Some(h) = home
        && matches!(
            lower.as_str(),
            "downloads" | "documents" | "desktop" | "pictures" | "videos" | "music"
        )
    {
        let capitalized = {
            let mut chars = lower.chars();
            match chars.next() {
                Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
                None => String::new(),
            }
        };
        let candidate = h.join(&capitalized);
        if candidate.is_dir() {
            return Ok(OpenKind::Path(candidate));
        }
    }
    if !is_safe_desktop_id(trimmed)
        && !trimmed
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.'))
    {
        return Err("bad_command: unsupported characters in app name".into());
    }
    Ok(OpenKind::AppName(trimmed.to_string()))
}

#[cfg(target_os = "linux")]
pub fn open_target(raw: &str) -> Result<&'static str, String> {
    use std::process::{Command, Stdio};

    let home = std::env::var_os("HOME").map(PathBuf::from);
    let kind = classify_target(raw, home.as_deref())?;
    let mut cmd = match kind {
        OpenKind::Url(url) => {
            let mut c = Command::new("xdg-open");
            c.arg("--").arg(url);
            c
        }
        OpenKind::Path(path) => {
            let mut c = Command::new("xdg-open");
            c.arg("--").arg(path);
            c
        }
        OpenKind::DesktopId(id) => {
            let mut c = Command::new("gtk-launch");
            c.arg(id);
            c
        }
        OpenKind::AppName(name) => {
            // Try matching `.desktop` id (or [Desktop Entry] Name=) via gtk-launch
            // first; if the binary exists on $PATH, spawn it directly.
            let slug = name.to_ascii_lowercase().replace(' ', "-");
            if let Some(desktop_id) = find_desktop_entry(&name, &slug) {
                let mut c = Command::new("gtk-launch");
                c.arg(desktop_id);
                c
            } else if let Some(bin) = find_in_path(&slug).or_else(|| find_in_path(&name)) {
                Command::new(bin)
            } else {
                return Err(format!("open_failed: could not find app '{name}'"));
            }
        }
    };
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    cmd.spawn().map_err(|err| format!("open_failed: {err}"))?;
    Ok("linux-open")
}

#[cfg(target_os = "linux")]
fn find_in_path(name: &str) -> Option<PathBuf> {
    use std::os::unix::fs::PermissionsExt;
    if name.contains('/') || name.is_empty() || name.starts_with('-') {
        return None;
    }
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        if !dir.is_absolute() {
            continue;
        }
        let candidate = dir.join(name);
        if let Ok(meta) = std::fs::metadata(&candidate)
            && meta.is_file()
            && meta.permissions().mode() & 0o111 != 0
        {
            return Some(candidate);
        }
    }
    None
}

#[cfg(target_os = "linux")]
fn desktop_entry_name(content: &str) -> Option<&str> {
    let mut in_entry = false;
    for line in content.lines() {
        let t = line.trim();
        if t.starts_with('[') && t.ends_with(']') {
            in_entry = t == "[Desktop Entry]";
            continue;
        }
        if in_entry && let Some(name) = t.strip_prefix("Name=") {
            return Some(name.trim());
        }
    }
    None
}

#[cfg(target_os = "linux")]
fn find_desktop_entry(name: &str, slug: &str) -> Option<String> {
    let mut dirs = Vec::new();
    if let Some(home) = std::env::var_os("XDG_DATA_HOME").filter(|s| !s.is_empty()) {
        dirs.push(PathBuf::from(home).join("applications"));
    } else if let Some(home) = std::env::var_os("HOME").filter(|s| !s.is_empty()) {
        dirs.push(PathBuf::from(home).join(".local/share/applications"));
    }
    let data_dirs = std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    for d in data_dirs.split(':').filter(|s| !s.is_empty()) {
        dirs.push(PathBuf::from(d).join("applications"));
    }
    let exact_lower = name.to_ascii_lowercase();
    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            let Some(file_name) = path.file_name().and_then(|s| s.to_str()) else {
                continue;
            };
            let Some(id) = file_name.strip_suffix(".desktop") else {
                continue;
            };
            if !is_safe_desktop_id(id) {
                continue;
            }
            if id.eq_ignore_ascii_case(name) || id.eq_ignore_ascii_case(slug) {
                return Some(id.to_string());
            }
            if let Ok(content) = std::fs::read_to_string(&path)
                && desktop_entry_name(&content).is_some_and(|n| n.to_ascii_lowercase() == exact_lower)
            {
                return Some(id.to_string());
            }
        }
    }
    None
}

#[cfg(not(target_os = "linux"))]
pub fn open_target(_raw: &str) -> Result<&'static str, String> {
    Err("bad_command: Linux launcher runs on Linux only".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_urls_paths_desktop_ids_and_rejects_unsafe_targets() {
        let tmp = std::env::temp_dir().join(format!("freefall-launch-test-{}", std::process::id()));
        let dl = tmp.join("Downloads");
        std::fs::create_dir_all(&dl).unwrap();

        assert_eq!(
            classify_target("https://omarchy.org", Some(&tmp)),
            Ok(OpenKind::Url("https://omarchy.org".into()))
        );
        assert_eq!(
            classify_target("http://127.0.0.1:8000", Some(&tmp)),
            Ok(OpenKind::Url("http://127.0.0.1:8000".into()))
        );
        assert_eq!(
            classify_target("mailto:hello@example.com", Some(&tmp)),
            Ok(OpenKind::Url("mailto:hello@example.com".into()))
        );
        assert_eq!(classify_target("Downloads", Some(&tmp)), Ok(OpenKind::Path(dl.clone())));
        assert_eq!(
            classify_target("~/Downloads", Some(&tmp)),
            Ok(OpenKind::Path(dl.clone()))
        );
        assert_eq!(
            classify_target("org.gnome.Nautilus.desktop", Some(&tmp)),
            Ok(OpenKind::DesktopId("org.gnome.Nautilus".into()))
        );
        assert_eq!(
            classify_target("org.mozilla.firefox", Some(&tmp)),
            Ok(OpenKind::AppName("org.mozilla.firefox".into()))
        );
        assert_eq!(
            classify_target("python3.12", Some(&tmp)),
            Ok(OpenKind::AppName("python3.12".into()))
        );
        assert_eq!(
            classify_target("chromium", Some(&tmp)),
            Ok(OpenKind::AppName("chromium".into()))
        );

        #[cfg(target_os = "linux")]
        {
            let entry = "[Desktop Action NewWindow]\nName=Fake\n[Desktop Entry]\nName=RealApp\n";
            assert_eq!(desktop_entry_name(entry), Some("RealApp"));
        }

        for bad in [
            "",
            "   ",
            "-rf /",
            "file:///etc/passwd",
            "javascript:alert(1)",
            "foo\nbar",
            "app; rm -rf /",
            "~/does-not-exist-xyz",
        ] {
            assert!(classify_target(bad, Some(&tmp)).is_err(), "expected err for {bad:?}");
        }
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
