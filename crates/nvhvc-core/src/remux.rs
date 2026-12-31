use std::path::{Path, PathBuf};

use crate::error::Result;
use crate::hevc::patch::Hdr10Metadata;
use crate::hevc::sei::{ContentLightLevel, MasteringDisplay};
use crate::timing::VideoProps;
use crate::tools::{self, Tool, path_arg};

/// The HDR10 metadata also goes into the track's `Colour` element, for players that read it from
/// the container instead of the stream.
pub fn remux_mkv(
    mkvmerge: &Path,
    patched_hevc: &Path,
    original: &Path,
    timestamps: &Path,
    video: &VideoProps,
    hdr: &Hdr10Metadata,
    out: &Path,
) -> Result<()> {
    let mut args: Vec<String> = vec![
        "-o".to_owned(),
        path_arg(out)?.to_owned(),
        "--timestamps".to_owned(),
        format!("0:{}", path_arg(timestamps)?),
    ];
    if let Some(lang) = &video.language {
        args.push("--language".to_owned());
        args.push(format!("0:{lang}"));
    }
    if let Some(name) = &video.name {
        args.push("--track-name".to_owned());
        args.push(format!("0:{name}"));
    }
    if let Some(default) = video.default {
        args.push("--default-track-flag".to_owned());
        args.push(format!("0:{}", if default { "yes" } else { "no" }));
    }
    if let Some(forced) = video.forced {
        args.push("--forced-display-flag".to_owned());
        args.push(format!("0:{}", if forced { "yes" } else { "no" }));
    }
    if let Some(dims) = &video.display_dimensions {
        args.push("--display-dimensions".to_owned());
        args.push(format!("0:{dims}"));
    }
    args.extend(mkv_colour_args(hdr));
    args.extend(mkv_colour_args(hdr));
    args.push(path_arg(patched_hevc)?.to_owned());
    args.push("--no-video".to_owned());
    args.push(path_arg(original)?.to_owned());
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    tools::run(mkvmerge, Tool::Mkvmerge, &refs)
}

/// Primaries, transfer and matrix use the VUI's H.273 codes. mkvmerge wants chromaticity in CIE
/// 1931 coordinates (SEI value × 0.00002) and luminance in cd/m² (SEI value × 0.0001).
fn mkv_colour_args(hdr: &Hdr10Metadata) -> Vec<String> {
    let c = &hdr.color;
    let mut a = vec![
        "--colour-matrix-coefficients".to_owned(),
        format!("0:{}", c.matrix_coeffs),
        "--colour-primaries".to_owned(),
        format!("0:{}", c.colour_primaries),
        "--colour-transfer-characteristics".to_owned(),
        format!("0:{}", c.transfer_characteristics),
        // mkvmerge colour range: 1 = broadcast/limited, 2 = full.
        "--colour-range".to_owned(),
        format!("0:{}", if c.video_full_range { 2 } else { 1 }),
    ];
    if let Some(md) = &hdr.mastering_display {
        // The SEI primary order is green(0), blue(1), red(2); mkvmerge wants red, green, blue.
        let xy = |v: u16| (f64::from(v) / 50_000.0).to_string();
        let lum = |v: u32| (f64::from(v) / 10_000.0).to_string();
        a.push("--chromaticity-coordinates".to_owned());
        a.push(format!(
            "0:{},{},{},{},{},{}",
            xy(md.primaries_x[2]),
            xy(md.primaries_y[2]),
            xy(md.primaries_x[0]),
            xy(md.primaries_y[0]),
            xy(md.primaries_x[1]),
            xy(md.primaries_y[1]),
        ));
        a.push("--white-colour-coordinates".to_owned());
        a.push(format!(
            "0:{},{}",
            xy(md.white_point_x),
            xy(md.white_point_y)
        ));
        a.push("--max-luminance".to_owned());
        a.push(format!("0:{}", lum(md.max_luminance)));
        a.push("--min-luminance".to_owned());
        a.push(format!("0:{}", lum(md.min_luminance)));
    }
    if let Some(cll) = &hdr.content_light_level {
        a.push("--max-content-light".to_owned());
        a.push(format!("0:{}", cll.max_cll));
        a.push("--max-frame-light".to_owned());
        a.push(format!("0:{}", cll.max_fall));
    }
    a
}

/// For MP4 output, since only mkvmerge can re-apply a per-frame timecode file. Matroska's 1 ms
/// timestamps read back exactly as written, so nothing is lost.
pub fn remux_mkv_video_only(
    mkvmerge: &Path,
    patched_hevc: &Path,
    timestamps: &Path,
    out: &Path,
) -> Result<()> {
    let ts_spec = format!("0:{}", path_arg(timestamps)?);
    tools::run(
        mkvmerge,
        Tool::Mkvmerge,
        &[
            "-o",
            path_arg(out)?,
            "--timestamps",
            &ts_spec,
            path_arg(patched_hevc)?,
        ],
    )
}

/// The first item is always the patched video.
#[derive(Debug, Clone)]
pub struct Mp4Add {
    pub source: Mp4Source,
    /// ISO 639.
    pub lang: Option<String>,
    pub name: Option<String>,
    /// `(start_ms, media_duration_ms)`. MP4Box moves every imported track to zero, and its `:delay`
    /// rounds to the default 600-tick timescale (up to about 1.7 ms off), so the start offset is an
    /// edit list.
    pub edit: Option<(f64, f64)>,
}

#[derive(Debug, Clone)]
pub enum Mp4Source {
    File(PathBuf),
    /// 1-based, so ffprobe's stream index + 1.
    Track {
        file: PathBuf,
        num: u64,
    },
}

/// A timescale of 1000 makes the edit lists exact to the millisecond. MP4Box writes `hvc1` sample
/// entries by default, which Apple players need, and keeps the in-band SEI.
///
/// Chapters are written twice: `-chap` (chpl) for ffmpeg and VLC, and `-chapqt` for Apple players.
/// An explicit chapter file also replaces the stray chapter track GPAC's Matroska demuxer adds next
/// to direct audio imports. `-hdr` does nothing unless the file is being written, which `-new`
/// always does.
pub fn remux_mp4box(
    mp4box: &Path,
    items: &[Mp4Add],
    chapters: Option<&Path>,
    hdr_xml: Option<&Path>,
    out: &Path,
) -> Result<()> {
    let mut args: Vec<String> = vec!["-timescale".to_owned(), "1000".to_owned()];
    let mut edits: Vec<String> = Vec::new();
    for (i, item) in items.iter().enumerate() {
        args.push("-add".to_owned());
        args.push(format_add(item)?);
        // Tracks are numbered from 1 in `-add` order. A start under 1 ms rounds away, and the
        // Matroska intermediate is in whole milliseconds anyway.
        if let Some((start_ms, media_dur_ms)) = item.edit
            && start_ms >= 1.0
            && media_dur_ms > 0.0
        {
            edits.push(format!(
                "{}=re0-{d}e{d}-{m},0",
                i + 1,
                d = fmt_seconds(start_ms),
                m = fmt_seconds(media_dur_ms),
            ));
        }
    }
    for e in &edits {
        args.push("-edits".to_owned());
        args.push(e.clone());
    }
    if let Some(chap) = chapters {
        args.push("-chap".to_owned());
        args.push(path_arg(chap)?.to_owned());
        args.push("-chapqt".to_owned());
        args.push(path_arg(chap)?.to_owned());
    }
    if let Some(xml) = hdr_xml {
        args.push("-hdr".to_owned());
        args.push(path_arg(xml)?.to_owned());
    }
    args.push("-new".to_owned());
    args.push(path_arg(out)?.to_owned());
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    tools::run(mp4box, Tool::Mp4box, &refs)
}

/// For MP4Box's `-hdr`. Apple players read HDR10 from the `mdcv` and `clli` boxes rather than the
/// SEI. The units are the SEI's.
pub fn write_hdr_xml(
    md: &MasteringDisplay,
    cll: Option<&ContentLightLevel>,
    out: &Path,
) -> Result<()> {
    // GPAC's parser wants `<HDR><Track>` with lowercase `<mdcv>` and `<clli>`. The primaries are in
    // the SEI's order: green, blue, red.
    let mut xml = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<HDR>\n <Track>\n");
    xml.push_str(&format!(
        "  <mdcv display_primaries_0_x=\"{}\" display_primaries_0_y=\"{}\" \
         display_primaries_1_x=\"{}\" display_primaries_1_y=\"{}\" \
         display_primaries_2_x=\"{}\" display_primaries_2_y=\"{}\" \
         white_point_x=\"{}\" white_point_y=\"{}\" \
         max_display_mastering_luminance=\"{}\" min_display_mastering_luminance=\"{}\"/>\n",
        md.primaries_x[0],
        md.primaries_y[0],
        md.primaries_x[1],
        md.primaries_y[1],
        md.primaries_x[2],
        md.primaries_y[2],
        md.white_point_x,
        md.white_point_y,
        md.max_luminance,
        md.min_luminance,
    ));
    if let Some(cll) = cll {
        xml.push_str(&format!(
            "  <clli max_content_light_level=\"{}\" max_pic_average_light_level=\"{}\"/>\n",
            cll.max_cll, cll.max_fall,
        ));
    }
    xml.push_str(" </Track>\n</HDR>\n");
    std::fs::write(out, xml)?;
    Ok(())
}

pub fn mp4box_set_cover(mp4box: &Path, file: &Path, image: &Path) -> Result<()> {
    let tag = format!("cover={}", path_arg(image)?);
    tools::run(mp4box, Tool::Mp4box, &["-itags", &tag, path_arg(file)?])
}

/// Players and ffprobe read a track's name from its `udta` `name` box. The import-time `:name=`
/// only sets the handler name. `track_ids` have to be read back from the finished file: GPAC
/// doesn't number tracks in `-add` order, and the first text import can get ID 65535.
pub fn mp4box_set_track_names(
    mp4box: &Path,
    file: &Path,
    items: &[Mp4Add],
    track_ids: &[u64],
) -> Result<()> {
    let mut args: Vec<String> = Vec::new();
    for (item, id) in items.iter().zip(track_ids) {
        // GPAC puts its import options and version in every track's handler name
        // ("mkv:lang=eng@GPAC…"), and MediaInfo shows that as the title.
        args.push("-name".to_owned());
        args.push(format!("{id}="));
        if let Some(name) = &item.name {
            args.push("-udta".to_owned());
            args.push(format!("{id}:type=name:str={}", sanitize_opt(name)));
        }
    }
    if args.is_empty() {
        return Ok(());
    }
    args.push(path_arg(file)?.to_owned());
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    tools::run(mp4box, Tool::Mp4box, &refs)
}

/// MP4 and MOV inputs don't bring their chapters along the way Matroska imports do. Returns whether
/// there were any.
pub fn mp4box_dump_chapters(mp4box: &Path, input: &Path, out_txt: &Path) -> bool {
    let (Ok(input), Ok(out)) = (path_arg(input), path_arg(out_txt)) else {
        return false;
    };
    let _ = tools::run(
        mp4box,
        Tool::Mp4box,
        &["-dump-chap-ogg", "-out", out, input],
    );
    std::fs::metadata(out_txt)
        .map(|m| m.len() > 0)
        .unwrap_or(false)
}

/// `path[#N][:lang=L][:name=S]`
fn format_add(item: &Mp4Add) -> Result<String> {
    let mut arg = match &item.source {
        Mp4Source::File(p) => path_arg(p)?.to_owned(),
        Mp4Source::Track { file, num } => format!("{}#{num}", path_arg(file)?),
    };
    if let Some(lang) = item
        .lang
        .as_deref()
        .filter(|l| l.chars().all(|c| c.is_ascii_alphabetic()))
    {
        arg.push_str(&format!(":lang={lang}"));
    }
    if let Some(name) = &item.name {
        arg.push_str(&format!(":name={}", sanitize_opt(name)));
    }
    Ok(arg)
}

/// Strips the characters MP4Box's colon-separated option parser would trip on.
fn sanitize_opt(s: &str) -> String {
    s.chars()
        .map(|c| if matches!(c, ':' | '=' | '#') { ' ' } else { c })
        .collect()
}

/// Trimmed seconds: 1084 is "1.084", 500 is "0.5".
fn fmt_seconds(ms: f64) -> String {
    let s = format!("{:.3}", ms / 1000.0);
    s.trim_end_matches('0').trim_end_matches('.').to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_arg_shapes() {
        let item = Mp4Add {
            source: Mp4Source::Track {
                file: PathBuf::from("C:/x/encode.mkv"),
                num: 2,
            },
            lang: Some("eng".to_owned()),
            name: Some("Original: 6-Track #Mix".to_owned()),
            edit: None,
        };
        assert_eq!(
            format_add(&item).unwrap(),
            "C:/x/encode.mkv#2:lang=eng:name=Original  6-Track  Mix"
        );
        let file = Mp4Add {
            source: Mp4Source::File(PathBuf::from("/w/sub_2.srt")),
            lang: None,
            name: None,
            edit: None,
        };
        assert_eq!(format_add(&file).unwrap(), "/w/sub_2.srt");
    }

    #[test]
    fn seconds_formatting() {
        assert_eq!(fmt_seconds(1084.0), "1.084");
        assert_eq!(fmt_seconds(500.0), "0.5");
        assert_eq!(fmt_seconds(59142.0), "59.142");
        assert_eq!(fmt_seconds(60000.0), "60");
    }

    #[test]
    fn mkv_colour_args_map_hdr10() {
        use crate::hevc::sps::VuiColorEdit;
        let hdr = Hdr10Metadata {
            color: VuiColorEdit {
                video_format: 5,
                video_full_range: false,
                colour_primaries: 9,
                transfer_characteristics: 16,
                matrix_coeffs: 9,
                chroma_loc: None,
            },
            mastering_display: Some(MasteringDisplay {
                primaries_x: [13250, 7500, 34000], // G, B, R
                primaries_y: [34500, 3000, 16000],
                white_point_x: 15635,
                white_point_y: 16450,
                max_luminance: 40_000_000,
                min_luminance: 50,
            }),
            content_light_level: Some(ContentLightLevel {
                max_cll: 1000,
                max_fall: 400,
            }),
        };
        let a = mkv_colour_args(&hdr);
        let joined = a.join(" ");
        assert!(joined.contains("--colour-primaries 0:9"));
        assert!(joined.contains("--colour-transfer-characteristics 0:16"));
        assert!(joined.contains("--colour-matrix-coefficients 0:9"));
        assert!(joined.contains("--colour-range 0:1")); // limited
        // Chromaticity reordered to red,green,blue and scaled to CIE 1931 units.
        assert!(joined.contains("--chromaticity-coordinates 0:0.68,0.32,0.265,0.69,0.15,0.06"));
        assert!(joined.contains("--white-colour-coordinates 0:0.3127,0.329"));
        assert!(joined.contains("--max-luminance 0:4000")); // 40000000 * 0.0001
        assert!(joined.contains("--min-luminance 0:0.005"));
        assert!(joined.contains("--max-content-light 0:1000"));
        assert!(joined.contains("--max-frame-light 0:400"));
    }

    #[test]
    fn hdr_xml_maps_sei_values() {
        let md = MasteringDisplay {
            primaries_x: [13250, 7500, 34000], // G, B, R
            primaries_y: [34500, 3000, 16000],
            white_point_x: 15635,
            white_point_y: 16450,
            max_luminance: 40_000_000,
            min_luminance: 50,
        };
        let dir = std::env::temp_dir().join(format!("nvhvc-hdr-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();

        let p = dir.join("md.xml");
        write_hdr_xml(&md, None, &p).unwrap();
        let xml = std::fs::read_to_string(&p).unwrap();
        assert!(xml.contains("<HDR>") && xml.contains("<Track>") && xml.contains("<mdcv "));
        assert!(xml.contains("display_primaries_0_x=\"13250\""));
        assert!(xml.contains("display_primaries_2_y=\"16000\""));
        assert!(xml.contains("white_point_x=\"15635\""));
        assert!(xml.contains("max_display_mastering_luminance=\"40000000\""));
        assert!(xml.contains("min_display_mastering_luminance=\"50\""));
        assert!(!xml.contains("<clli"));

        let p2 = dir.join("both.xml");
        write_hdr_xml(
            &md,
            Some(&ContentLightLevel {
                max_cll: 1000,
                max_fall: 400,
            }),
            &p2,
        )
        .unwrap();
        let xml2 = std::fs::read_to_string(&p2).unwrap();
        assert!(xml2.contains("max_content_light_level=\"1000\""));
        assert!(xml2.contains("max_pic_average_light_level=\"400\""));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
