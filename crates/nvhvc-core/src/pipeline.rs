use std::path::{Path, PathBuf};

use crate::error::{Error, Result};
use crate::hevc::patch::{Hdr10Metadata, patch_stream};
use crate::probe::{ProbedHdr10, probe_hdr10};
use crate::tools::{Tool, Toolset};
use crate::{extract, remux, timing};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Container {
    #[default]
    Mkv,
    Mp4,
}

impl Container {
    /// In display order.
    pub const ALL: [Container; 2] = [Container::Mkv, Container::Mp4];

    pub fn from_path(path: &Path) -> Option<Container> {
        match path
            .extension()
            .and_then(|e| e.to_str())?
            .to_ascii_lowercase()
            .as_str()
        {
            "mkv" => Some(Container::Mkv),
            "mp4" => Some(Container::Mp4),
            _ => None,
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Container::Mkv => "mkv",
            Container::Mp4 => "mp4",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Container::Mkv => "Matroska (.mkv)",
            Container::Mp4 => "MP4 (.mp4)",
        }
    }

    /// An unknown value is Mkv.
    pub fn from_setting(s: Option<&str>) -> Container {
        match s {
            Some("mp4") => Container::Mp4,
            _ => Container::Mkv,
        }
    }

    pub fn as_setting(self) -> &'static str {
        self.extension()
    }
}

#[derive(Debug, Clone, Default)]
pub struct PipelineOptions {
    /// `None` keeps the encode's own.
    pub chroma_loc: Option<u32>,
    pub keep_intermediates: bool,
    /// Replaces the probed metadata. The source is still probed for the report.
    pub metadata_override: Option<Hdr10Metadata>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Probing,
    Extracting,
    Patching,
    CapturingTiming,
    Remuxing,
    Done,
}

impl Stage {
    pub fn label(self) -> &'static str {
        match self {
            Stage::Probing => "Probing source metadata",
            Stage::Extracting => "Extracting HEVC stream",
            Stage::Patching => "Patching bitstream",
            Stage::CapturingTiming => "Capturing timing",
            Stage::Remuxing => "Remuxing",
            Stage::Done => "Done",
        }
    }
}

#[derive(Debug, Clone)]
pub struct PipelineReport {
    pub probed: ProbedHdr10,
    /// The probed metadata, or the caller's override.
    pub injected: Hdr10Metadata,
    pub sps_patched: usize,
    /// Zero means every IRAP already had an HDR10 SEI.
    pub sei_insertions: usize,
    pub frames: Option<usize>,
    pub tracks: Option<crate::timing::MkvTracks>,
    /// MP4 only, such as `["2 PGS subtitles", "1 attachment"]`.
    pub dropped_tracks: Vec<String>,
    pub output: PathBuf,
}

/// `output`'s extension picks the container.
pub fn run(
    tools: &Toolset,
    source: &Path,
    encoded: &Path,
    output: &Path,
    opts: &PipelineOptions,
) -> Result<PipelineReport> {
    run_with_progress(tools, source, encoded, output, opts, &mut |_| {})
}

pub fn run_with_progress(
    tools: &Toolset,
    source: &Path,
    encoded: &Path,
    output: &Path,
    opts: &PipelineOptions,
    progress: &mut dyn FnMut(Stage),
) -> Result<PipelineReport> {
    let ffprobe = tools.require(Tool::Ffprobe)?;
    let ffmpeg = tools.require(Tool::Ffmpeg)?;

    progress(Stage::Probing);
    let mut probed = probe_hdr10(ffprobe, source)?;
    if let Some(chroma) = opts.chroma_loc {
        probed.color.chroma_loc = Some(chroma);
    }
    // The user's override (if any) wins over the probe; an explicit chroma_loc wins over both.
    let mut metadata = opts
        .metadata_override
        .unwrap_or_else(|| probed.to_metadata());
    if let Some(chroma) = opts.chroma_loc {
        metadata.color.chroma_loc = Some(chroma);
    }

    let container = Container::from_path(output).ok_or_else(|| Error::Probe {
        what: "output container",
        detail: format!(
            "output must be .mkv or .mp4 (got {:?})",
            output.extension().and_then(|e| e.to_str()).unwrap_or("")
        ),
    })?;

    let work = make_workdir()?;
    let extracted = work.join("extracted.hevc");
    let patched = work.join("patched.hevc");
    let timecodes = work.join("timestamps.txt");

    // MP4 output reads the encode end to end several more times (timing capture, packet spans,
    // track extraction, MP4Box's audio imports). On a network or VM mount that took most of the
    // run, so the encode is copied to the workdir first. That's also faster on a local disk when
    // the file is larger than the page cache. Matroska output reads it only a couple of times.
    progress(Stage::Extracting);
    let staged;
    let encoded: &Path = if container == Container::Mp4 {
        let name = match encoded.extension().and_then(|e| e.to_str()) {
            Some(ext) => format!("encode.{ext}"),
            None => "encode".to_owned(),
        };
        staged = work.join(name);
        std::fs::copy(encoded, &staged)?;
        &staged
    } else {
        encoded
    };
    extract::extract_hevc(ffmpeg, encoded, &extracted)?;

    progress(Stage::Patching);
    let input = std::fs::read(&extracted)?;
    let (patched_bytes, patch_report) = patch_stream(&input, &metadata)?;
    std::fs::write(&patched, &patched_bytes)?;

    // Only mkvmerge can re-apply the captured timing, so MKVToolNix is always needed. mkvextract
    // only reads Matroska, so other encodes' timing comes from ffprobe's packet timestamps.
    let matroska_input = timing::is_matroska(encoded);
    let mkvmerge = tools.require(Tool::Mkvmerge)?;
    progress(Stage::CapturingTiming);
    let mkv_tracks = timing::identify_mkv(mkvmerge, encoded)?;
    if matroska_input {
        let mkvextract = tools.require(Tool::Mkvextract)?;
        timing::extract_timestamps_mkv(mkvextract, encoded, mkv_tracks.video_track_id, &timecodes)?;
    } else {
        timing::extract_timestamps_ffprobe(ffprobe, encoded, &timecodes)?;
    }
    // One timestamp per frame, plus one: the v2 file ends with the final frame's end
    // timestamp (so its duration survives the remux). Skip the "# timestamp format
    // v2" header and blank lines, then subtract that trailing end marker.
    let frames = std::fs::read_to_string(&timecodes).ok().map(|t| {
        t.lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .count()
            .saturating_sub(1)
    });
    progress(Stage::Remuxing);
    let (tracks, dropped_tracks) = match container {
        Container::Mkv => {
            remux::remux_mkv(
                mkvmerge,
                &patched,
                encoded,
                &timecodes,
                &mkv_tracks.video,
                &metadata,
                output,
            )?;
            (Some(mkv_tracks), Vec::new())
        }
        Container::Mp4 => {
            // mkvmerge retimes the video into a Matroska file, then MP4Box builds the MP4 from it
            // and the encode's other tracks. MP4Box moves every import to zero, so the start offset
            // comes from the timecode file.
            let mp4box = tools.require(Tool::Mp4box)?;
            let retimed = work.join("retimed.mkv");
            remux::remux_mkv_video_only(mkvmerge, &patched, &timecodes, &retimed)?;
            let mut plan = crate::probe::mp4_stream_plan(ffprobe, encoded)?;
            let spans = crate::probe::stream_spans(ffprobe, encoded)?;
            let (first_ms, end_ms) = timing::v2_span(&timecodes)?;
            let items = build_mp4_items(
                ffmpeg,
                encoded,
                &work,
                remux::Mp4Source::File(retimed),
                Some((first_ms, end_ms - first_ms)),
                &mut plan,
                &spans,
            )?;
            let chapters = prepare_mp4_chapters(
                tools,
                mp4box,
                encoded,
                &work,
                matroska_input,
                &mkv_tracks,
                &mut plan,
            );
            // Apple players read HDR10 from the container's mdcv and clli boxes instead of the SEI.
            let hdr_xml = match &metadata.mastering_display {
                Some(md) => {
                    let xml = work.join("hdr.xml");
                    remux::write_hdr_xml(md, metadata.content_light_level.as_ref(), &xml)?;
                    Some(xml)
                }
                None => None,
            };
            // MP4Box seeks and rewrites a lot, and the steps below rewrite the whole file again. On
            // a network share or VM mount that takes minutes, so the file is built in the workdir
            // and moved once.
            let assembled = work.join("assembled.mp4");
            remux::remux_mp4box(
                mp4box,
                &items,
                chapters.as_deref(),
                hdr_xml.as_deref(),
                &assembled,
            )?;
            // Cover art and track titles never fail the run. The import-time `:name=` only sets the
            // handler name, which players don't show. The track IDs are read back, because GPAC
            // doesn't number them in `-add` order.
            apply_mp4_cover(ffmpeg, mp4box, encoded, &work, &plan, &assembled);
            if let Ok(ids) = crate::probe::mp4_track_ids(ffprobe, &assembled) {
                let _ = remux::mp4box_set_track_names(mp4box, &assembled, &items, &ids);
            }
            move_into_place(&assembled, output)?;
            let carried = plan.tracks_summary(mkv_tracks.video_track_id);
            (Some(carried), plan.dropped)
        }
    };

    if !opts.keep_intermediates {
        let _ = std::fs::remove_dir_all(&work);
    }

    progress(Stage::Done);
    Ok(PipelineReport {
        probed,
        injected: metadata,
        sps_patched: patch_report.sps_patched,
        sei_insertions: patch_report.sei_insertions,
        frames,
        tracks,
        dropped_tracks,
        output: output.to_path_buf(),
    })
}

/// A rename fails across mounts, and on Windows when the target exists.
fn move_into_place(from: &Path, to: &Path) -> Result<()> {
    if std::fs::rename(from, to).is_ok() {
        return Ok(());
    }
    std::fs::copy(from, to)?;
    let _ = std::fs::remove_file(from);
    Ok(())
}

fn make_workdir() -> Result<PathBuf> {
    let base = std::env::temp_dir().join(format!("nvhvc-{}", std::process::id()));
    std::fs::create_dir_all(&base)?;
    Ok(base)
}

/// So a front-end can say what's missing before the run.
pub fn required_tools(encoded: &Path, container: Container) -> Vec<Tool> {
    let mut required = vec![Tool::Ffprobe, Tool::Ffmpeg, Tool::Mkvmerge];
    if timing::is_matroska(encoded) {
        required.push(Tool::Mkvextract);
    }
    if container == Container::Mp4 {
        required.push(Tool::Mp4box);
    }
    required
}

/// An explicit file writes both kinds of chapters (chpl and a QuickTime chapter track) and replaces
/// the stray chapter track GPAC's Matroska demuxer adds next to direct audio imports. A failed
/// extraction becomes a dropped-track note.
fn prepare_mp4_chapters(
    tools: &Toolset,
    mp4box: &Path,
    encoded: &Path,
    work: &Path,
    matroska_input: bool,
    mkv_tracks: &crate::timing::MkvTracks,
    plan: &mut crate::probe::Mp4Plan,
) -> Option<PathBuf> {
    let chap_file = work.join("chapters.txt");
    if matroska_input {
        if mkv_tracks.chapters == 0 {
            return None;
        }
        match tools
            .require(Tool::Mkvextract)
            .and_then(|mkvextract| extract::extract_chapters_ogm(mkvextract, encoded, &chap_file))
        {
            Ok(()) => Some(chap_file),
            Err(_) => {
                plan.dropped.push("chapters".to_owned());
                None
            }
        }
    } else {
        // MP4/MOV inputs never carry chapters through track imports; dump whatever exists.
        let dumped = remux::mp4box_dump_chapters(mp4box, encoded, &chap_file);
        if !dumped && plan.chapter_candidates > 0 {
            plan.dropped.push("chapters".to_owned());
        }
        dumped.then_some(chap_file)
    }
}

/// `(start_ms, media_duration_ms)`, if the track starts late. MP4Box moves imports to zero. A start
/// under 1 ms counts as zero.
fn span_edit(spans: &[crate::probe::StreamSpan], index: u64) -> Option<(f64, f64)> {
    let span = spans.iter().find(|s| s.index == index)?;
    let start = span.start_ms.max(0.0);
    (start >= 1.0).then_some((start, span.end_ms - start))
}

/// The patched video comes first. A track that can't be extracted becomes a dropped-track note
/// instead of failing the run.
fn build_mp4_items(
    ffmpeg: &Path,
    encoded: &Path,
    work: &Path,
    video_source: remux::Mp4Source,
    video_edit: Option<(f64, f64)>,
    plan: &mut crate::probe::Mp4Plan,
    spans: &[crate::probe::StreamSpan],
) -> Result<Vec<remux::Mp4Add>> {
    use crate::probe::Mp4Import;
    let mut items = vec![remux::Mp4Add {
        source: video_source,
        lang: plan.video_lang.clone(),
        name: plan.video_name.clone(),
        edit: video_edit,
    }];
    // If the single pass fails, each track is extracted on its own below, so only the bad one is
    // dropped.
    let pieces: Vec<(u64, std::path::PathBuf, Mp4Import)> = plan
        .tracks
        .iter()
        .filter_map(|t| match t.import {
            Mp4Import::AudioRaw { ext, .. } => Some((
                t.index,
                work.join(format!("audio_{}.{ext}", t.index)),
                t.import,
            )),
            Mp4Import::AudioDtsCore => Some((
                t.index,
                work.join(format!("core_{}.dts", t.index)),
                t.import,
            )),
            Mp4Import::TextSub => {
                Some((t.index, work.join(format!("sub_{}.srt", t.index)), t.import))
            }
            Mp4Import::AudioDirect => None,
        })
        .collect();
    let jobs: Vec<extract::ExtractJob> = pieces
        .iter()
        .map(|(index, out, import)| match import {
            Mp4Import::AudioRaw { muxer, .. } => extract::ExtractJob::Audio {
                index: *index,
                muxer,
                out,
            },
            Mp4Import::AudioDtsCore => extract::ExtractJob::DtsCore { index: *index, out },
            _ => extract::ExtractJob::Srt { index: *index, out },
        })
        .collect();
    let combined = !jobs.is_empty() && extract::extract_many(ffmpeg, encoded, &jobs).is_ok();
    // Disjoint borrows: the loop reads `tracks` while extraction failures append to `dropped`.
    let crate::probe::Mp4Plan {
        tracks, dropped, ..
    } = plan;
    for track in tracks.iter() {
        let source = match track.import {
            Mp4Import::AudioDirect => Some(remux::Mp4Source::Track {
                file: encoded.to_path_buf(),
                num: track.index + 1,
            }),
            Mp4Import::AudioRaw { muxer, ext } => {
                let out = work.join(format!("audio_{}.{ext}", track.index));
                if combined
                    || extract::extract_audio_raw(ffmpeg, encoded, track.index, muxer, &out).is_ok()
                {
                    Some(remux::Mp4Source::File(out))
                } else {
                    // The direct import is slower, but just as exact.
                    Some(remux::Mp4Source::Track {
                        file: encoded.to_path_buf(),
                        num: track.index + 1,
                    })
                }
            }
            Mp4Import::AudioDtsCore => {
                let out = work.join(format!("core_{}.dts", track.index));
                if combined || extract::extract_dts_core(ffmpeg, encoded, track.index, &out).is_ok()
                {
                    Some(remux::Mp4Source::File(out))
                } else {
                    dropped.push("1 DTS audio track (core extraction failed)".to_owned());
                    None
                }
            }
            Mp4Import::TextSub => {
                let out = work.join(format!("sub_{}.srt", track.index));
                if combined || extract::extract_srt(ffmpeg, encoded, track.index, &out).is_ok() {
                    Some(remux::Mp4Source::File(out))
                } else {
                    dropped.push("1 subtitle (extraction failed)".to_owned());
                    None
                }
            }
        };
        if let Some(source) = source {
            // SRT cue times are absolute, so subtitles need no edit.
            let edit = match track.import {
                Mp4Import::TextSub => None,
                _ => span_edit(spans, track.index),
            };
            items.push(remux::Mp4Add {
                source,
                lang: track.lang.clone(),
                name: track.name.clone(),
                edit,
            });
        }
    }
    Ok(items)
}

fn apply_mp4_cover(
    ffmpeg: &Path,
    mp4box: &Path,
    encoded: &Path,
    work: &Path,
    plan: &crate::probe::Mp4Plan,
    output: &Path,
) {
    let Some((index, ext)) = plan.cover else {
        return;
    };
    let img = work.join(format!("cover.{ext}"));
    if extract::extract_cover(ffmpeg, encoded, index, &img) {
        let _ = remux::mp4box_set_cover(mp4box, output, &img);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn container_from_path_maps_known_extensions() {
        assert_eq!(
            Container::from_path(Path::new("/x/out.mkv")),
            Some(Container::Mkv)
        );
        assert_eq!(
            Container::from_path(Path::new(r"C:\x\OUT.MP4")),
            Some(Container::Mp4)
        );
        assert_eq!(Container::from_path(Path::new("/x/out.avi")), None);
        assert_eq!(Container::from_path(Path::new("/x/out")), None);
    }

    #[test]
    fn container_setting_roundtrip() {
        assert_eq!(Container::from_setting(Some("mp4")), Container::Mp4);
        assert_eq!(Container::from_setting(Some("mkv")), Container::Mkv);
        assert_eq!(Container::from_setting(Some("bogus")), Container::Mkv);
        assert_eq!(Container::from_setting(None), Container::Mkv);
        for c in Container::ALL {
            assert_eq!(Container::from_setting(Some(c.as_setting())), c);
        }
    }
}
