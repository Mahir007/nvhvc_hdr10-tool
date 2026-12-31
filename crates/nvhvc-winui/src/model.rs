use nvhvc_core::probe::{ProbedHdr10, VideoInfo};

pub use nvhvc_core::pipeline::Container;
pub use nvhvc_core::uimodel::{
    DEFAULT_OUTPUT_SUFFIX, Draft, MATRIX_OPTS, META_ROWS, PRIMARIES_OPTS, TRANSFER_OPTS,
    code_label, colour_summary, compact_path, container_pref_enabled, container_pref_note,
    default_output, file_name, human_size, normalize_output_pick, row_overridden, row_value,
};

/// The stored path with `container`'s extension. The stored path's own extension is never shown or
/// used.
pub fn effective_output(output: &str, container: Container) -> String {
    if output.is_empty() {
        return String::new();
    }
    std::path::Path::new(output)
        .with_extension(container.extension())
        .display()
        .to_string()
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Stage {
    #[default]
    Source,
    Encode,
    Result,
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
}

impl ThemeMode {
    pub fn from_setting(s: Option<&str>) -> Self {
        match s {
            Some("light") => ThemeMode::Light,
            Some("dark") => ThemeMode::Dark,
            _ => ThemeMode::System,
        }
    }

    pub fn as_setting(self) -> &'static str {
        match self {
            ThemeMode::System => "system",
            ThemeMode::Light => "light",
            ThemeMode::Dark => "dark",
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct FileProbe {
    /// Guards against stale results after Change.
    pub path: String,
    pub size_bytes: u64,
    pub info: VideoInfo,
    pub hdr: ProbedHdr10,
}

impl FileProbe {
    /// Whether it has a mastering-display SEI.
    pub fn has_hdr10(&self) -> bool {
        self.hdr.has_hdr10()
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct RunSummary {
    pub output: String,
    pub sps_patched: usize,
    pub sei_insertions: usize,
    pub frames: Option<usize>,
    /// Such as `"11 · Opus + 9 subtitles"`. `None` when the container wasn't inspected.
    pub tracks: Option<String>,
    /// MP4 only.
    pub dropped_tracks: Vec<String>,
}

#[derive(Clone, PartialEq)]
pub struct EditState {
    pub row: usize,
    pub draft: Draft,
}

#[derive(Clone, Default, PartialEq)]
pub enum Probe {
    #[default]
    Idle,
    Loading,
    Ready(FileProbe),
    Failed(String),
}

impl Probe {
    pub fn ready(&self) -> Option<&FileProbe> {
        match self {
            Probe::Ready(p) => Some(p),
            _ => None,
        }
    }
}

#[derive(Clone, Default, PartialEq)]
pub enum Run {
    #[default]
    Idle,
    /// From 0 to 5, where 5 holds the finished state before the result screen.
    Running {
        token: u32,
        stage: usize,
    },
    Failed(String),
    /// Until Back or "Patch another" dismisses it.
    Done(RunSummary),
}

/// Such as `"~\…\scratch\source.mkv · 518 MB · 3840×2160 · HEVC · HDR10"`.
pub fn file_detail(path: &str, probe: Option<&FileProbe>) -> String {
    let path = compact_path(path);
    match probe {
        Some(p) => {
            let mut s = format!("{path} · {}", human_size(p.size_bytes));
            if p.info.width > 0 {
                s.push_str(&format!(" · {}×{}", p.info.width, p.info.height));
            }
            if !p.info.codec.is_empty() {
                s.push_str(&format!(" · {}", p.info.codec.to_uppercase()));
            }
            if p.has_hdr10() {
                s.push_str(" · HDR10");
            }
            s
        }
        None => path,
    }
}
