# Contributing

Commits follow [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/), and a UI
change goes into both GUIs. [AGENTS.md](AGENTS.md) has the full rules, scopes included.

## Layout

| Path | What it is |
| --- | --- |
| `crates/nvhvc-core` | Bitstream editing, tool discovery, the probe/extract/patch/remux pipeline, settings, and the presentation model both GUIs use (`uimodel`). |
| `crates/nvhvc` | The `nvhvc` binary: the command-line tool and the app. |
| `crates/nvhvc-gtk` | GTK 4 + libadwaita app, a library that `nvhvc` opens. Empty on anything but Linux. |
| `crates/nvhvc-winui` | WinUI 3 app on [windows-reactor](https://crates.io/crates/windows-reactor), a library that `nvhvc` opens. Empty on anything but Windows. |
| `xtask` | `cargo xtask release-notes`, which writes the release notes. |
| `packaging` | Flatpak manifest, Inno Setup script, desktop file, metainfo, icons and store screenshots. |
| `docs/assets` | The README's download buttons. |

The app crates are empty on the other platform, so `cargo build` and `cargo test` work for the
whole workspace on either.

## Requirements

- Rust 1.92 or later, 1.95 for `nvhvc`. Install it with rustup; distribution packages are
  often older.
- Linux: GTK 4.18 or later, libadwaita 1.8 or later, pkg-config, and gcc as the linker.
- Windows: Visual Studio 2022 Build Tools with the C++ workload (MSVC and the Windows SDK).
- The media tools the pipeline runs. They're needed to run the app and the pipeline examples, not
  to build.

| Tool | Package | Needed for |
| --- | --- | --- |
| ffmpeg, ffprobe | FFmpeg | everything |
| mkvmerge, mkvextract | MKVToolNix | everything |
| MP4Box | GPAC | MP4 output |

Tools are found through a custom path in settings, then `PATH`, then the default install folders
under `Program Files` on Windows.

## Windows setup

winget:

```powershell
winget install Rustlang.Rustup Git.Git Gyan.FFmpeg MoritzBunkus.MKVToolNix GPAC.GPAC
winget install Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

Chocolatey (elevated shell):

```powershell
choco install rustup.install git ffmpeg mkvtoolnix gpac visualstudio2022-workload-vctools
```

Scoop (it has no package for the Build Tools, so they come from the second winget command):

```powershell
scoop bucket add extras
scoop install rustup git ffmpeg mkvtoolnix gpac
```

Then, in a new terminal:

```powershell
rustup default stable
```

## Linux setup

apt (Debian 14 or later, Ubuntu 25.10 or later):

```sh
sudo apt install gcc git rustup pkg-config libgtk-4-dev libadwaita-1-dev ffmpeg mkvtoolnix
rustup default stable
```

Debian and Ubuntu don't package GPAC. For MP4 output, install [Homebrew](https://brew.sh) and run
`brew install gpac`.

dnf (Fedora 43 or later, with [RPM Fusion](https://rpmfusion.org/Configuration) enabled):

```sh
sudo dnf install --allowerasing gcc git rustup gtk4-devel libadwaita-devel ffmpeg mkvtoolnix gpac
rustup-init -y && . ~/.cargo/env
```

Fedora's own `ffmpeg-free` has no HEVC decoder, and the probe decodes HEVC frames.
`--allowerasing` lets RPM Fusion's `ffmpeg` replace it.

pacman (Arch):

```sh
sudo pacman -S --needed gcc git rustup pkgconf gtk4 libadwaita ffmpeg mkvtoolnix-cli gpac
rustup default stable
```

### Homebrew

Use Homebrew if your distribution ships a GTK older than 4.18 or a libadwaita older than 1.8.
Homebrew's GTK needs glibc 2.38, and a compiler on an older glibc can't link it, so this installs
Homebrew's glibc and compiler too. It uses `rust` rather than `rustup`, whose toolchain runs on
the distribution's glibc and can't load the proc macros that Homebrew's compiler links.

```sh
brew install glibc gcc rust gtk4 libadwaita pkgconf ffmpeg mkvtoolnix gpac
```

Set this before the cargo commands in the next sections. `brew list --versions gcc` shows the
version for `gcc-16`.

```sh
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=gcc-16
```

## Building and running

```sh
git clone https://github.com/Mahir007/nvhvc_hdr10-tool
cd nvhvc_hdr10-tool
cargo run -p nvhvc -- gui        # the app
cargo run -p nvhvc -- tools      # the command-line tool; arguments go after --
```

`cargo build` uses the fast profile and `cargo build --release` the release one, which is slow to
build. [Build profiles](#build-profiles) has the details.

The first Windows build of `nvhvc` downloads the Windows App SDK runtime from nuget.org and copies
it into the target directory next to the exe. The app runs from there without a system-wide runtime.
To move the exe, move those files with it.

## Checks

```sh
cargo fmt --all
cargo clippy --workspace --all-targets
cargo test --workspace
```

The unit tests are in `nvhvc-core` and don't need the media tools.

With rustup, the Windows app can be type-checked from Linux:

```sh
rustup target add x86_64-pc-windows-msvc
cargo clippy -p nvhvc -p nvhvc-winui --target x86_64-pc-windows-msvc
```

Linking and running it needs Windows.

## Debugging

`NVHVC_TRACE=1` logs every external tool command and its duration to stderr. It works with the CLI
and both GUIs.

`nvhvc run --keep-intermediates` keeps the extracted stream, the patched stream and the timecode
file.

`nvhvc-core` has examples for working on one stage at a time:

| Example | Does |
| --- | --- |
| `dump_nals FILE.hevc` | Lists the NAL units in an Annex B stream and prints SPS bytes. |
| `patch_file IN.hevc OUT.hevc` | Patches a raw stream with a fixed HDR10 metadata set. |
| `probe SOURCE` | Prints what ffprobe reports for a source. |
| `run SOURCE ENCODE OUTPUT [CHROMA_LOC]` | Runs the whole pipeline. |

```sh
cargo run -p nvhvc-core --example dump_nals -- stream.hevc
```

## CI

`.github/workflows/ci.yml` runs on every push to a branch:

| Job | Does |
| --- | --- |
| lint | actionlint, shellcheck, ruff, rustfmt, and clippy for Linux and for the Windows target, and validates the desktop file and metainfo |
| test-linux, test-windows | `cargo test --workspace` on each system |
| build-windows | The installer and the portable exe. Checks that `nvhvc.exe` doesn't need the Visual C++ runtime, installs each, and checks `--version` and opens the app's window from each. Uninstalls the installer's copy. |
| build-flatpak | The Flatpak bundle, built in the GNOME SDK |
| check-flatpak | Installs the bundle on Ubuntu 24.04, checks `--version` and that the five media tools are in it |

Every run uploads its archives with their `.sha256` files as `release-*` artifacts, kept for a
day. Rust's version is pinned as `RUST_VERSION`.

The Flatpak build keeps `.flatpak-builder` in the Actions cache, once for each version of the
manifest. A branch that changes the manifest rebuilds the bundled tools from the first one that
changed, about 20 minutes for all of them, and saves its own cache for its later pushes. Other
branches use `main`'s.

## Versions

The source's version is `0.0.0-dev`. A build gets its version from `NVHVC_VERSION` at compile
time, and every front-end reports `nvhvc_core::VERSION`. CI sets it to the tag's version for a
release, adds `+<short commit>` for a pre-release, and uses `0.0.0-dev+<short commit>` otherwise.

## Build profiles

`Cargo.toml` sets up two profiles, and CI picks one from the version:

| Profile | Used for | What it does |
| --- | --- | --- |
| fast, which is Cargo's `dev` | Dev, alpha and beta builds, and the tests | No optimisation and full debug info. The installer carries `nvhvc.pdb`, the downloads list it beside the portable exe, and the Flatpak keeps the debug info in its binaries. |
| `release` | Release candidates and releases | `opt-level = 3`, LTO, one codegen unit, stripped, `panic = "abort"`. UPX 5.3.0 packs `nvhvc.exe`, and CI runs the packed one. |

The fast profile is Cargo's own `dev` rather than a custom one. windows-reactor-setup finds the
folder to copy the Windows App SDK runtime into by the profile's name, and only knows `debug` and
`release`.

UPX doesn't pack the Flatpak: its bundle is compressed already, and packed binaries would make
OSTree's deltas between updates much larger.

On Linux with glibc, which covers the tests and the Flatpak, Rust links with rust-lld by default.
The Windows builds keep link.exe. `crates/nvhvc/build.rs` has it merge `nvhvc.manifest` with the
manifest windows-reactor-setup adds, which hasn't been tried with rust-lld. Cargo can't set the
linker for one profile, so rust-lld would change the release build too, and the Windows builds
link in seconds as it is.

Both profiles build for x86-64-v3 CPUs, the ones with AVX2, so a pre-release runs wherever the
release will. On Windows, they also link the C runtime into `nvhvc.exe`, so it runs without the
Visual C++ Redistributable. Only the UCRT stays a DLL, because Windows ships it. Both settings are
in `.cargo/config.toml`, and a `RUSTFLAGS` variable replaces them. So a build with `NVHVC_VERSION` set stops with an error if it doesn't target
x86-64-v3, and CI checks the exe's imports with `check-crt.ps1`.

A local build can target your CPU family instead of x86-64-v3. The `native` line of
`rustc --print target-cpus` names it, such as `znver2`. `RUSTFLAGS` replaces both settings in
`.cargo/config.toml`, so on Windows it adds the static C runtime back:

```sh
# Linux
export RUSTFLAGS="-C target-cpu=znver2"
```

```powershell
# Windows
$env:RUSTFLAGS = "-C target-cpu=znver2 -C target-feature=+crt-static"
```

## Packaging

### One binary

`nvhvc` is both the command-line tool and the app, on Windows and Linux. `nvhvc gui` opens the app,
and the Linux desktop file runs that. `nvhvc-winui` and `nvhvc-gtk` are libraries it calls.

On Windows, `nvhvc.exe` is a console program, so a terminal waits for it and shows its output.
Starting it with no arguments outside a terminal, from Explorer, the Start menu or a shortcut,
opens the app too. `crates/nvhvc/build.rs`
embeds `nvhvc.manifest`, whose `consoleAllocationPolicy` stops Windows 11 24H2 and later from
opening a console window for such a start. Older Windows opens one, and the exe closes it at once.

### Flatpak

`packaging/flatpak/io.github.Mahir007.NvhvcHdr10Tool.yml` builds ffmpeg, MKVToolNix (with the parts
of Qt and Boost it needs) and GPAC, since the sandbox can't run the host's. The app gets the host
file system, because the tools read the encode by its path and write the output beside it. Its
temporary files go to `/var/tmp`, which is on disk, rather than `/tmp`.

The bundled tools are built for x86-64-v3 as well. The manifest adds `-march=x86-64-v3` to the
SDK's C and C++ flags, and passes it to Boost's b2 and to GPAC's configure, which don't read
those. GMP is configured for Haswell, because it otherwise picks its assembly for the CPU that
builds it.

```sh
flatpak install --user flathub org.gnome.Sdk//51 org.freedesktop.Sdk.Extension.rust-stable//26.08
flatpak-builder --user --install --force-clean build-flatpak packaging/flatpak/io.github.Mahir007.NvhvcHdr10Tool.yml
```

The first build takes most of an hour. Later ones rebuild only what changed. Run the app from it
with `flatpak run io.github.Mahir007.NvhvcHdr10Tool gui`.

`packaging/flatpak/metainfo.py` fills in the metainfo template: the releases from the tags, and
the commit the screenshot links point at. CI runs it before flatpak-builder, which leaves out
`.git`. A local build without it gets no releases, and screenshots from `main`.

flatpak-builder's `appstreamcli compose` drops a screenshot it can't download, so a build of a
commit that isn't on GitHub has none. CI fails the build if one is missing.

The screenshots in `packaging/screenshots` show the GTK app at its default size, in GNOME's
default light style, at 2x, with the window's shadow on a transparent background. Each one is
captured on a headless sway over black and over white, and the alpha comes from the difference.
Retake them when a change shows in them.

### Installer

`packaging/inno/nvhvc.iss` builds the installer with Inno Setup 7, whose version CI pins as
`INNO_VERSION`. It installs for the current user, in `%LOCALAPPDATA%\Programs\nvhvc`, and never asks
for admin rights. Its `nvhvc.exe` is built with `NVHVC_WINUI_RUNTIME=framework`:

```powershell
$env:NVHVC_WINUI_RUNTIME = 'framework'
cargo build --release -p nvhvc
iscc /DVersion=0.0.0-dev "/O$PWD\dist" packaging\inno\nvhvc.iss
```

At the Ready page, Setup runs its `nvhvc.exe check-runtime`, which asks Windows for the runtime the
way the app does when it starts. If it's missing, Setup downloads Microsoft's runtime installer,
checks its SHA-256, runs it with `--quiet` and checks again. Without admin rights, that installs
the runtime for the current user. The URL and hash are at the top of the script. Any 2.x from 2.4
on runs the app, so they only need updating for a newer runtime.

Adding `nvhvc` to `PATH` is an optional task. It adds or removes only the app's folder in the
user's `Path`, and the uninstaller takes it off again.

CI installs it silently with the `PATH` task, checks `--version`, the runtime, `PATH` and the app's
window, and uninstalls it.

The icon in `packaging/icons` is a placeholder. `nvhvc.ico`, for Setup and the shortcuts, is a
render of the SVG:

```sh
svg=packaging/icons/io.github.Mahir007.NvhvcHdr10Tool.svg
for n in 16 20 24 32 40 48 64 256; do rsvg-convert -w $n -h $n $svg -o /tmp/icon-$n.png; done
magick /tmp/icon-{16,20,24,32,40,48,64,256}.png packaging/icons/nvhvc.ico
```

### Portable exe

The portable download is the `nvhvc.exe` the installer carries, built with
`NVHVC_WINUI_RUNTIME=framework`, as `nvhvc-<version>-windows-x64.exe`. It uses the Windows App
Runtime installed on the system; when that's missing, windows-reactor shows Microsoft's dialog
with a link to the download page. A fast build's `nvhvc.pdb` is a separate download. Backtraces
find it next to the exe under that name, whatever the exe is called.

## Releases

Pushing a tag starts `.github/workflows/release.yml`. It checks the tag is a version
(`v1.2.0`, or `v1.2.0-alpha.1`, `-beta.1` or `-rc.1`), runs CI for that version, and publishes
CI's archives as a GitHub release. A version with a hyphen is a pre-release.

```sh
git tag -a v1.2.0-beta.1 -m "v1.2.0-beta.1"
git push origin v1.2.0-beta.1
```

A second `-m` adds a summary to the top of the release notes. It's also the release's description
in the Flatpak's metainfo, which software centres show, so keep it to sentences and `- ` lists.
The rest of the notes come from `cargo xtask release-notes`, which groups the commits since the
previous tag (for a pre-release) or the previous release by their Conventional Commits type. To
see them before tagging, tag locally and run it:

```sh
cargo xtask release-notes v1.2.0-beta.1 Mahir007/nvhvc_hdr10-tool
```

The download table and checksums need the release's `.sha256` files as further arguments.

Pick the next version from the commits since the last release: a breaking change bumps the minor
version until 1.0 and the major after it, a `feat` the minor, anything else the patch.
