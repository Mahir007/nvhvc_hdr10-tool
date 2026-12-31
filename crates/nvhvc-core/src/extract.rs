use std::path::Path;

use crate::error::Result;
use crate::tools::{self, Tool, path_arg};

/// `hevc_mp4toannexb` turns the container's length-prefixed NALs (hvcC) into Annex B start codes.
pub fn extract_hevc(ffmpeg: &Path, encoded: &Path, out_hevc: &Path) -> Result<()> {
    tools::run(
        ffmpeg,
        Tool::Ffmpeg,
        &[
            "-y",
            "-loglevel",
            "error",
            "-i",
            path_arg(encoded)?,
            "-map",
            "0:v:0",
            "-c:v",
            "copy",
            "-bsf:v",
            "hevc_mp4toannexb",
            "-f",
            "hevc",
            path_arg(out_hevc)?,
        ],
    )
}

/// MP4Box imports the SRT natively as tx3g. ASS and SSA lose their styling.
pub fn extract_srt(ffmpeg: &Path, input: &Path, index: u64, out_srt: &Path) -> Result<()> {
    let map = format!("0:{index}");
    tools::run(
        ffmpeg,
        Tool::Ffmpeg,
        &[
            "-y",
            "-loglevel",
            "error",
            "-i",
            path_arg(input)?,
            "-map",
            &map,
            "-c:s",
            "srt",
            "-f",
            "srt",
            path_arg(out_srt)?,
        ],
    )
}

/// Lossless: self-framing codecs byte for byte, and AAC with ADTS framing that can be removed
/// again. MP4Box imports the raw file far faster than it selects the track out of the original
/// container.
pub fn extract_audio_raw(
    ffmpeg: &Path,
    input: &Path,
    index: u64,
    muxer: &str,
    out: &Path,
) -> Result<()> {
    let map = format!("0:{index}");
    tools::run(
        ffmpeg,
        Tool::Ffmpeg,
        &[
            "-y",
            "-loglevel",
            "error",
            "-i",
            path_arg(input)?,
            "-map",
            &map,
            "-c:a",
            "copy",
            "-f",
            muxer,
            path_arg(out)?,
        ],
    )
}

/// Lossless for plain DTS. For DTS-HD MA/HRA it's the core, the only part MP4 can hold.
pub fn extract_dts_core(ffmpeg: &Path, input: &Path, index: u64, out_dts: &Path) -> Result<()> {
    let map = format!("0:{index}");
    tools::run(
        ffmpeg,
        Tool::Ffmpeg,
        &[
            "-y",
            "-loglevel",
            "error",
            "-i",
            path_arg(input)?,
            "-map",
            &map,
            "-c:a",
            "copy",
            "-bsf:a",
            "dca_core",
            "-f",
            "dts",
            path_arg(out_dts)?,
        ],
    )
}

pub enum ExtractJob<'a> {
    Audio {
        index: u64,
        muxer: &'static str,
        out: &'a Path,
    },
    DtsCore {
        index: u64,
        out: &'a Path,
    },
    Srt {
        index: u64,
        out: &'a Path,
    },
}

/// One ffmpeg run reads the input once. A run per track reads the whole file each time, which took
/// most of a multi-track MP4 run. One bad track fails the whole pass, so callers then fall back to
/// the per-track extractors.
pub fn extract_many(ffmpeg: &Path, input: &Path, jobs: &[ExtractJob]) -> Result<()> {
    if jobs.is_empty() {
        return Ok(());
    }
    let mut args: Vec<String> = ["-y", "-loglevel", "error", "-i", path_arg(input)?]
        .map(str::to_owned)
        .into();
    for job in jobs {
        match job {
            ExtractJob::Audio { index, muxer, out } => args.extend([
                "-map".to_owned(),
                format!("0:{index}"),
                "-c:a".to_owned(),
                "copy".to_owned(),
                "-f".to_owned(),
                (*muxer).to_owned(),
                path_arg(out)?.to_owned(),
            ]),
            ExtractJob::DtsCore { index, out } => args.extend([
                "-map".to_owned(),
                format!("0:{index}"),
                "-c:a".to_owned(),
                "copy".to_owned(),
                "-bsf:a".to_owned(),
                "dca_core".to_owned(),
                "-f".to_owned(),
                "dts".to_owned(),
                path_arg(out)?.to_owned(),
            ]),
            ExtractJob::Srt { index, out } => args.extend([
                "-map".to_owned(),
                format!("0:{index}"),
                "-c:s".to_owned(),
                "srt".to_owned(),
                "-f".to_owned(),
                "srt".to_owned(),
                path_arg(out)?.to_owned(),
            ]),
        }
    }
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    tools::run(ffmpeg, Tool::Ffmpeg, &args)
}

/// OGM is the format MP4Box's `-chap` takes.
pub fn extract_chapters_ogm(mkvextract: &Path, input: &Path, out_txt: &Path) -> Result<()> {
    tools::run(
        mkvextract,
        crate::tools::Tool::Mkvextract,
        &[path_arg(input)?, "chapters", "--simple", path_arg(out_txt)?],
    )
}

/// Tries the attachment dump first, because Matroska attachments aren't packet streams, then a
/// one-frame stream copy for attached pictures. Cover art never fails the pipeline, so this only
/// returns whether a file appeared.
pub fn extract_cover(ffmpeg: &Path, input: &Path, index: u64, out_img: &Path) -> bool {
    let dump = format!("-dump_attachment:{index}");
    // ffmpeg exits non-zero after a dump, because it has no output file. So the file is checked.
    let _ = tools::run(
        ffmpeg,
        Tool::Ffmpeg,
        &[
            "-y",
            "-loglevel",
            "error",
            &dump,
            &out_img.display().to_string(),
            "-i",
            &input.display().to_string(),
        ],
    );
    if out_img.exists() {
        return true;
    }
    let map = format!("0:{index}");
    tools::run(
        ffmpeg,
        Tool::Ffmpeg,
        &[
            "-y",
            "-loglevel",
            "error",
            "-i",
            &input.display().to_string(),
            "-map",
            &map,
            "-frames:v",
            "1",
            "-c",
            "copy",
            &out_img.display().to_string(),
        ],
    )
    .is_ok()
        && out_img.exists()
}
