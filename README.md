<div align="center">

<img src="packaging/icons/io.github.Mahir007.NvhvcHdr10Tool.svg" width="112" alt="">

# HDR10 Patcher

Adds HDR10 metadata to NVENC HEVC encodes without re-encoding them.

[![CI](https://github.com/Mahir007/nvhvc_hdr10-tool/actions/workflows/ci.yml/badge.svg)](https://github.com/Mahir007/nvhvc_hdr10-tool/actions/workflows/ci.yml)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue)](LICENSE)
![Platform: Windows x64, Linux x86_64](https://img.shields.io/badge/platform-Windows%20x64%20%7C%20Linux%20x86__64-informational)

[![Get it for Windows](docs/assets/windows-badge.svg)](https://github.com/Mahir007/nvhvc_hdr10-tool/releases)
&nbsp;
[![Get it as a Flatpak](docs/assets/flatpak-badge.svg)](https://github.com/Mahir007/nvhvc_hdr10-tool/releases)

<img src="packaging/screenshots/source.png" width="260" alt="Step 1: reading the HDR10 metadata from the source">
<img src="packaging/screenshots/encode.png" width="260" alt="Step 2: choosing the encode to patch and where to save it">
<img src="packaging/screenshots/result.png" width="260" alt="Step 3: what the patch wrote and which tracks it kept">

</div>

HDR10 Patcher reads the HDR10 metadata from a source video and writes it into an HEVC encode of
that source. It rewrites the colour fields in the encode's sequence parameter set and inserts
mastering-display and content-light-level SEI. The video frames are left as they are. The result
is remuxed to MKV or MP4 with the encode's other tracks, chapters and per-frame timestamps.

## Install

Downloads are on the [releases page](https://github.com/Mahir007/nvhvc_hdr10-tool/releases). They
need a CPU with AVX2: Intel from Haswell (2013) or AMD from Excavator (2015), apart from some
Pentium, Celeron and Atom models.

### Windows

There are two downloads:

| File | |
| --- | --- |
| `nvhvc-<version>-windows-x64-setup.exe` | Installs the app for your account, without admin rights, with a Start menu entry. It can also add a desktop shortcut and put `nvhvc` on your `PATH`. |
| `nvhvc-<version>-windows-x64.exe` | The portable app. Start it from Explorer, or run it in a terminal as the command-line tool. |

Neither is signed, so SmartScreen warns about them. Choose More info, then Run anyway.

Both need Microsoft's Windows App Runtime 2.4 or later. The installer downloads it (about 125 MB)
if it's missing. The portable app offers the download page instead, or you can run
`winget install Microsoft.WindowsAppRuntime.2`.

They also need ffmpeg and MKVToolNix, and GPAC for MP4 output:

```powershell
winget install Gyan.FFmpeg MoritzBunkus.MKVToolNix GPAC.GPAC
```

### Linux

The Flatpak has ffmpeg, MKVToolNix and GPAC built in. It needs the Flathub remote for its GNOME
runtime.

```sh
flatpak install --user nvhvc-*-x86_64.flatpak
flatpak run io.github.Mahir007.NvhvcHdr10Tool gui
```

GNOME Software can also install the `.flatpak` when you open it.

To build from source, see [CONTRIBUTING.md](CONTRIBUTING.md).

## Usage

You need the HDR10 source and your HEVC encode of it, each an MKV or MP4. Open each file with its
button, or drop it on the window.

1. Open the source. The app reads its HDR10 metadata and shows it. The pencil next to a value
   changes it, such as when the source doesn't signal a content light level.
2. Open the encode. The output goes next to it, with ` [HDR10]` added to the name, or wherever you
   choose under Save as. Its extension, `.mkv` or `.mp4`, picks the container.
3. Select Patch HDR10. The last step shows what was written, and lists any track that MP4 can't
   hold.

Preferences, in the main menu, set the default container, folder and file name suffix for the
output. They also show where each media tool was found, and take a custom path for one.

## MKV and MP4

MKV output keeps every track. MP4 output keeps what MP4 can hold and lists the rest when it's
done:

| | Kept in MP4 | Dropped |
| --- | --- | --- |
| Audio | AAC, AC-3, E-AC-3, MP2, MP3, Opus, FLAC, ALAC, and DTS | TrueHD, PCM, Vorbis and others. DTS-HD and DTS:X keep only their DTS core. |
| Subtitles | SRT, ASS, SSA and WebVTT, as plain MP4 text subtitles | PGS, VobSub and DVB |
| Other | Chapters, and the first image attachment as cover art | Fonts, other attachments, extra video tracks |

## Command line

The installer's `nvhvc` on `PATH`, the portable exe and the Flatpak take the same commands. For the
Flatpak, use `flatpak run io.github.Mahir007.NvhvcHdr10Tool` in place of `nvhvc`.

```sh
nvhvc run "Coastline UHD.mkv" Coastline.mkv "Coastline [HDR10].mkv"
```

| Command | |
| --- | --- |
| `nvhvc run SOURCE ENCODE OUTPUT` | Patch `ENCODE` with `SOURCE`'s metadata and save it as `OUTPUT`. The extension picks MKV or MP4. |
| `nvhvc probe SOURCE` | Print the source's HDR10 metadata. |
| `nvhvc tools` | List the media tools and where they were found. |
| `nvhvc gui` | Open the app. |

| Option | |
| --- | --- |
| `--chroma-loc 0-5` | With `run`, write this chroma sample location instead of keeping the encode's. |
| `--keep-intermediates` | With `run`, keep the extracted stream, the patched stream and the timecode file, in an `nvhvc-<number>` folder in the temp folder. |
| `--ffmpeg`, `--ffprobe`, `--mkvmerge`, `--mkvextract`, `--mp4box` | Use this copy of the tool. |

## Troubleshooting

### A media tool is missing

The app says which tool it can't find, and Preferences show each one with a coloured dot: green
when it's on `PATH`, blue for a custom path, purple when it was found in its install folder under
`Program Files`, and red when it's missing. Install it, or set its path in Preferences. ffmpeg,
ffprobe and mkvmerge are always needed, mkvextract for MKV encodes, and MP4Box for MP4 output.

### GNOME Software says the licence is unknown, or the app is unsafe

Before it's installed, GNOME Software shows only the Flatpak's name, summary and age rating. The
description, screenshots, licence and links appear once it's installed. It rates the app
potentially unsafe because the app can read and write all your files. It needs that to read an
encode by its path and write the output next to it.

### Reporting a problem

Open an [issue](https://github.com/Mahir007/nvhvc_hdr10-tool/issues) with what you did and the
output of the same run with `NVHVC_TRACE=1` set, which logs each media tool command. It works with
`gui` too, in a terminal.

```sh
NVHVC_TRACE=1 nvhvc run SOURCE ENCODE OUTPUT
flatpak run --env=NVHVC_TRACE=1 io.github.Mahir007.NvhvcHdr10Tool run SOURCE ENCODE OUTPUT
```

```powershell
$env:NVHVC_TRACE = 1; nvhvc run SOURCE ENCODE OUTPUT
```

For a crash, also set `RUST_BACKTRACE=1`. On Windows, an alpha or beta's backtrace shows
function names when `nvhvc.pdb` is next to the exe. The installer puts it there; for the portable
exe, it's a separate download in the same release.

## Contributing

[CONTRIBUTING.md](CONTRIBUTING.md) covers building from source, the checks to run, CI and
releases. [AGENTS.md](AGENTS.md) has the commit and pull request rules.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
