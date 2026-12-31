//! A custom path always wins over `PATH`, and `PATH` over the well-known install folders.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tool {
    Ffmpeg,
    Ffprobe,
    Mkvmerge,
    Mkvextract,
    Mp4box,
}

impl Tool {
    pub fn label(self) -> &'static str {
        match self {
            Tool::Ffmpeg => "ffmpeg",
            Tool::Ffprobe => "ffprobe",
            Tool::Mkvmerge => "mkvmerge",
            Tool::Mkvextract => "mkvextract",
            Tool::Mp4box => "MP4Box",
        }
    }

    pub fn install_hint(self) -> &'static str {
        match self {
            Tool::Ffmpeg => "install ffmpeg",
            Tool::Ffprobe => "install ffmpeg (provides ffprobe)",
            Tool::Mkvmerge | Tool::Mkvextract => "install MKVToolNix",
            Tool::Mp4box => "install GPAC (MP4Box)",
        }
    }

    /// For messages outside Preferences, where a tool's row has the path editor next to it.
    pub fn missing_hint(self) -> String {
        format!("{} or set a custom path in settings", self.install_hint())
    }

    fn program_names(self) -> &'static [&'static str] {
        match self {
            Tool::Ffmpeg => &["ffmpeg"],
            Tool::Ffprobe => &["ffprobe"],
            Tool::Mkvmerge => &["mkvmerge"],
            Tool::Mkvextract => &["mkvextract"],
            Tool::Mp4box => &["MP4Box", "mp4box"],
        }
    }

    /// MKVToolNix and GPAC don't add themselves to `PATH` on Windows.
    fn common_locations(self) -> Vec<PathBuf> {
        let mut out = Vec::new();
        let program_files: Vec<PathBuf> = ["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432"]
            .iter()
            .filter_map(std::env::var_os)
            .map(PathBuf::from)
            .collect();
        match self {
            Tool::Mkvmerge | Tool::Mkvextract => {
                let exe = format!("{}.exe", self.label());
                for pf in &program_files {
                    out.push(pf.join("MKVToolNix").join(&exe));
                }
            }
            Tool::Mp4box => {
                for pf in &program_files {
                    out.push(pf.join("GPAC").join("MP4Box.exe"));
                    out.push(pf.join("GPAC").join("mp4box.exe"));
                }
            }
            Tool::Ffmpeg | Tool::Ffprobe => {
                let exe = format!("{}.exe", self.label());
                for pf in &program_files {
                    out.push(pf.join("ffmpeg").join("bin").join(&exe));
                }
            }
        }
        out
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Resolution {
    Override(PathBuf),
    OnPath(PathBuf),
    Fallback(PathBuf),
    /// Set, but not an executable. Kept so the UI can warn about it instead of silently using
    /// `PATH`.
    OverrideMissing(PathBuf),
    #[default]
    NotFound,
}

impl Resolution {
    pub fn path(&self) -> Option<&Path> {
        match self {
            Resolution::Override(p) | Resolution::OnPath(p) | Resolution::Fallback(p) => Some(p),
            Resolution::OverrideMissing(_) | Resolution::NotFound => None,
        }
    }

    pub fn is_found(&self) -> bool {
        self.path().is_some()
    }
}

/// `override_path` is the executable or a folder that has it.
pub fn resolve_detailed(tool: Tool, override_path: Option<&Path>) -> Resolution {
    if let Some(p) = override_path {
        if p.is_file() {
            return Resolution::Override(p.to_path_buf());
        }
        if p.is_dir() {
            for name in tool.program_names() {
                for candidate in [p.join(name), p.join(format!("{name}.exe"))] {
                    if candidate.is_file() {
                        return Resolution::Override(candidate);
                    }
                }
            }
        }
        return Resolution::OverrideMissing(p.to_path_buf());
    }

    for name in tool.program_names() {
        if let Ok(found) = which::which(name) {
            return Resolution::OnPath(found);
        }
    }

    if let Some(found) = tool.common_locations().into_iter().find(|c| c.is_file()) {
        return Resolution::Fallback(found);
    }

    Resolution::NotFound
}

pub fn resolve(tool: Tool, override_path: Option<&Path>) -> Option<PathBuf> {
    resolve_detailed(tool, override_path)
        .path()
        .map(Path::to_path_buf)
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Overrides {
    pub ffmpeg: Option<PathBuf>,
    pub ffprobe: Option<PathBuf>,
    pub mkvmerge: Option<PathBuf>,
    pub mkvextract: Option<PathBuf>,
    pub mp4box: Option<PathBuf>,
}

impl Overrides {
    fn for_tool(&self, tool: Tool) -> Option<&Path> {
        match tool {
            Tool::Ffmpeg => self.ffmpeg.as_deref(),
            Tool::Ffprobe => self.ffprobe.as_deref(),
            Tool::Mkvmerge => self.mkvmerge.as_deref(),
            Tool::Mkvextract => self.mkvextract.as_deref(),
            Tool::Mp4box => self.mp4box.as_deref(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Toolset {
    ffmpeg: Resolution,
    ffprobe: Resolution,
    mkvmerge: Resolution,
    mkvextract: Resolution,
    mp4box: Resolution,
}

impl Toolset {
    pub fn discover(overrides: &Overrides) -> Self {
        let r = |t: Tool| resolve_detailed(t, overrides.for_tool(t));
        Self {
            ffmpeg: r(Tool::Ffmpeg),
            ffprobe: r(Tool::Ffprobe),
            mkvmerge: r(Tool::Mkvmerge),
            mkvextract: r(Tool::Mkvextract),
            mp4box: r(Tool::Mp4box),
        }
    }

    pub fn resolution(&self, tool: Tool) -> &Resolution {
        match tool {
            Tool::Ffmpeg => &self.ffmpeg,
            Tool::Ffprobe => &self.ffprobe,
            Tool::Mkvmerge => &self.mkvmerge,
            Tool::Mkvextract => &self.mkvextract,
            Tool::Mp4box => &self.mp4box,
        }
    }

    /// In display order.
    pub fn all(&self) -> [(Tool, &Resolution); 5] {
        [
            (Tool::Ffmpeg, &self.ffmpeg),
            (Tool::Ffprobe, &self.ffprobe),
            (Tool::Mkvmerge, &self.mkvmerge),
            (Tool::Mkvextract, &self.mkvextract),
            (Tool::Mp4box, &self.mp4box),
        ]
    }

    pub fn require(&self, tool: Tool) -> Result<&Path> {
        self.resolution(tool).path().ok_or(Error::ToolNotFound {
            tool: tool.label(),
            hint: tool.missing_hint(),
        })
    }

    pub fn has(&self, tool: Tool) -> bool {
        self.resolution(tool).is_found()
    }

    #[cfg(test)]
    pub(crate) fn set(&mut self, tool: Tool, resolution: Resolution) {
        match tool {
            Tool::Ffmpeg => self.ffmpeg = resolution,
            Tool::Ffprobe => self.ffprobe = resolution,
            Tool::Mkvmerge => self.mkvmerge = resolution,
            Tool::Mkvextract => self.mkvextract = resolution,
            Tool::Mp4box => self.mp4box = resolution,
        }
    }
}

pub fn path_arg(p: &Path) -> Result<&str> {
    p.to_str().ok_or_else(|| Error::Probe {
        what: "file path",
        detail: format!("{} is not valid UTF-8", p.display()),
    })
}

/// With `NVHVC_TRACE` set, logs each command and how long it took to stderr.
pub fn run_capture(program: &Path, tool: Tool, args: &[&str]) -> Result<Vec<u8>> {
    let trace = std::env::var_os("NVHVC_TRACE").is_some_and(|v| !v.is_empty());
    let started = trace.then(std::time::Instant::now);
    let mut cmd = Command::new(program);
    cmd.args(args);
    // Without this, each tool opens a console window when the parent is a GUI app. All output is
    // piped, so none needs a console.
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let output = cmd.output()?;
    if let Some(started) = started {
        eprintln!(
            "[nvhvc-trace] {:>8.2}s  {} {}",
            started.elapsed().as_secs_f64(),
            tool.label(),
            args.join(" ")
        );
    }
    if !output.status.success() {
        return Err(Error::CommandFailed {
            tool: tool.label(),
            status: output.status.to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        });
    }
    Ok(output.stdout)
}

pub fn run(program: &Path, tool: Tool, args: &[&str]) -> Result<()> {
    run_capture(program, tool, args).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_are_stable() {
        assert_eq!(Tool::Ffprobe.label(), "ffprobe");
        assert_eq!(Tool::Mkvmerge.label(), "mkvmerge");
    }

    #[test]
    fn nonexistent_override_is_reported_missing() {
        let bogus = Path::new("Z:/definitely/not/here/ffprobe.exe");
        assert_eq!(
            resolve_detailed(Tool::Ffprobe, Some(bogus)),
            Resolution::OverrideMissing(bogus.to_path_buf())
        );
        assert_eq!(resolve(Tool::Ffprobe, Some(bogus)), None);
    }

    #[test]
    fn require_reports_missing() {
        let empty = Toolset::default();
        let err = empty.require(Tool::Ffmpeg).unwrap_err();
        assert!(matches!(err, Error::ToolNotFound { tool: "ffmpeg", .. }));
        assert_eq!(
            err.to_string(),
            "could not find ffmpeg: install ffmpeg or set a custom path in settings"
        );
    }
}
