use std::path::PathBuf;

use nvhvc_core::config::Settings;
use nvhvc_core::hevc::patch::Hdr10Metadata;
use nvhvc_core::pipeline::{Container, Stage as PipeStage};
use nvhvc_core::probe::{ProbedHdr10, VideoInfo};
use nvhvc_core::uimodel::Draft;

#[derive(Clone)]
pub struct FileInfo {
    pub path: PathBuf,
    pub size_bytes: u64,
    pub info: VideoInfo,
    pub hdr: ProbedHdr10,
}

impl FileInfo {
    /// Such as `"path · 518 MB · 3840×2160 · HEVC · HDR10"`.
    pub fn detail(&self) -> String {
        let mut s = format!(
            "{} · {}",
            nvhvc_core::uimodel::compact_path(&self.path.display().to_string()),
            nvhvc_core::uimodel::human_size(self.size_bytes)
        );
        if self.info.width > 0 {
            s.push_str(&format!(" · {}×{}", self.info.width, self.info.height));
        }
        if !self.info.codec.is_empty() {
            s.push_str(&format!(" · {}", self.info.codec.to_uppercase()));
        }
        if self.hdr.has_hdr10() {
            s.push_str(" · HDR10");
        }
        s
    }
}

#[derive(Clone)]
pub struct RunOutcome {
    pub output: PathBuf,
    pub sps_patched: usize,
    pub sei_insertions: usize,
    pub frames: Option<usize>,
    pub tracks: Option<nvhvc_core::timing::MkvTracks>,
    /// MP4 only.
    pub dropped_tracks: Vec<String>,
}

#[derive(Default)]
pub struct AppState {
    /// 1 = source, 2 = encode, 3 = result.
    pub stage: u8,
    pub source: Option<FileInfo>,
    pub src_probing: bool,
    pub src_error: Option<String>,
    pub encode: Option<FileInfo>,
    pub enc_probing: bool,
    pub enc_error: Option<String>,
    pub output: Option<PathBuf>,
    /// Picked in the save dialog, which already warns about overwriting. Auto-derived names get our
    /// own prompt.
    pub output_user_chosen: bool,
    /// Starts at the saved default. A save dialog pick that ends in .mkv or .mp4 changes it.
    pub container: Container,
    /// `None` keeps the detected values.
    pub overrides: Option<Hdr10Metadata>,
    /// The open editor's row index and draft.
    pub editing: Option<(usize, Draft)>,
    /// `Some` during a run.
    pub processing: Option<PipeStage>,
    pub run_error: Option<String>,
    pub result: Option<RunOutcome>,
    /// Lets a newer pick discard a stale probe result.
    pub probe_seq: u64,
}

impl AppState {
    pub fn new() -> Self {
        AppState {
            stage: 1,
            container: Container::from_setting(Settings::load().default_container.as_deref()),
            ..Default::default()
        }
    }

    pub fn detected(&self) -> Option<Hdr10Metadata> {
        self.source.as_ref().map(|f| f.hdr.to_metadata())
    }

    /// The overrides win over the detected values.
    pub fn effective(&self) -> Option<Hdr10Metadata> {
        self.overrides.or_else(|| self.detected())
    }

    /// `probe_seq` can go back to zero: this runs from the result screen, where no probe is in
    /// flight, and `start_probe` raises it before the next one.
    pub fn reset_wizard(&mut self) {
        *self = AppState::new();
    }
}
