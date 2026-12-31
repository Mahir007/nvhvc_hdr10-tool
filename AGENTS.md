# Agent rules for nvhvc_hdr10-tool

`CLAUDE.md` is a link to this file, so edit this one.

nvhvc patches HDR10 signalling into NVENC HEVC encodes without re-encoding: it rewrites the SPS
VUI colour fields and inserts mastering-display and content-light-level SEI. Crates:

- `nvhvc-core`: bitstream editing, tool discovery, probe/extract/remux pipeline, settings, and
  the presentation model both GUIs share (`uimodel`).
- `nvhvc`: the `nvhvc` binary: the command-line tool and the app, which it opens from `nvhvc-gtk`
  on Linux and `nvhvc-winui` on Windows.
- `nvhvc-gtk`: GTK4 + libadwaita GUI for Linux, a library. Empty elsewhere.
- `nvhvc-winui`: WinUI 3 GUI for Windows on windows-reactor (crates.io releases), a library. Empty
  elsewhere.

## Git and pull requests

The rules under Commit messages apply, with these additions:

- Descriptions have no trailing period.
- `style` is for formatting only, `build` for manifests, the lockfile, `build.rs` and dependency
  bumps, and `chore` for repo housekeeping such as `.gitattributes`.
- Scopes: `core`, `cli`, `gtk`, `winui`, `gui` for a change that lands in both GUIs together,
  `packaging` for the installer and Flatpak files, and `contributing` for contributor docs:
  `CONTRIBUTING.md`, `AGENTS.md` and the README's Contributing section. Repo-wide changes and the
  rest of the README take no scope. There are no other scopes.
- A change that fits more than one type is split into one commit per type. Keep each commit
  building: land a core API before the GUI or CLI commit that uses it.
- `Co-Authored-By:` stays the last trailer.
- Work lands on `main` through pull requests. Until 1.0, PRs are merged with a merge commit, not
  squashed or rebased, so each commit stays on `main` as written. PR titles are milestone names
  (`M10: ...`), matching the earlier PRs. This overrides the pull request title rule under Commit
  messages.
- From 1.0 on, PRs are squash-merged. The PR title becomes the commit subject, so it follows
  Conventional Commits and the milestone name moves to the PR body.
- Keep home-folder paths out of commits, PRs and release notes.

## Pipeline

- Preserve the encode's timing. The patch only touches non-VCL NAL units, so the original
  per-frame timestamps stay valid. Capture them (`mkvextract timestamps_v2`, or a v2 timecode file
  built from ffprobe packet PTS for MP4 inputs) and re-apply them at mux with mkvmerge. Never
  force a constant frame rate.
- MP4Box does all MP4 muxing. ffmpeg only extracts or converts pieces (raw HEVC, SRT, DTS core,
  raw audio, attachments). mkvmerge produces the retimed video-only intermediate MP4Box imports.
- A remux is a carbon copy of the encode with the video swapped: keep track names, languages,
  flags, display dimensions, chapters and cover art, convert what has an MP4 equivalent, and
  report every track that gets dropped.
- MP4Box rebases imported tracks to zero and its `:delay=` option is lossy. Write edit lists with
  `-edits` and `-timescale 1000`.

## GUIs

- GTK and WinUI stay at parity. A UI change lands in both in the same round unless it is
  platform-only (for example GTK's exported global menu). The implementation can differ; the
  behaviour should not.
- No em or en dashes in user-visible text (GUIs, CLI output, About dialogs). The GTK
  custom-executable editor dialogs keep theirs.
- Tool-status dots: green = on PATH, blue = custom path, purple = install-dir fallback,
  red = missing or custom path not found. Blue is a fixed colour, never the accent.
- Banners have a bold title with the body inline; the body drops below when it contains `\n` or
  the line gets long, as WinUI's InfoBar does. WinUI is the reference when the two differ.
- GTK preferences use read-only rows with a pencil that opens an `AdwAlertDialog` editor, not
  inline editing.
- Stage 2 has no container row. The container comes from the preference or the Save as
  extension.
- The store screenshots in `packaging/screenshots` show the GTK app. Retake them when a
  change shows in them; `CONTRIBUTING.md` says how they're made.

## Builds and releases

- `CONTRIBUTING.md` describes CI, how the builds are made, and how to release.
- The source's version is `0.0.0-dev`. Builds take theirs from `NVHVC_VERSION`, and code that
  acts on the version reads `nvhvc_core::VERSION`, which can be `0.0.0-dev+<sha7>` or
  `X.Y.Z-beta.N+<sha7>`.
- `nvhvc` prints the version with `--version`; CI checks every archive with it.
- CI builds dev, alpha and beta versions and the tests with the fast profile, which is Cargo's
  `dev`, and release candidates and releases with `release`. UPX packs the release build of
  `nvhvc.exe`, not the Flatpak.
- Both profiles build for x86-64-v3, set in `.cargo/config.toml`. A `RUSTFLAGS` variable replaces
  that and the static C runtime, so CI doesn't set one, and a build with `NVHVC_VERSION` set stops
  with an error if it doesn't target x86-64-v3. The Flatpak's bundled tools target x86-64-v3 too;
  a module added to its manifest has to take the manifest's C and C++ flags.
- The Flatpak carries its own ffmpeg, MKVToolNix and GPAC. The Windows builds use the ones on the
  system.
- The Flatpak build cache is saved on any branch whose manifest has no cache yet, not only on
  `main`. This is an exception to the caching rule under ci.yml, because rebuilding the bundled
  tools takes about 20 minutes.
- The app is for Windows 11 only, so its minimum is build 22000 (`MinVersion` in
  `packaging/inno/nvhvc.iss`), not 20348. The Windows jobs run on `windows-latest`, because the
  installer refuses to run on `windows-2022`.
- On Linux, type-check the Windows crates with
  `cargo clippy -p nvhvc -p nvhvc-winui --target x86_64-pc-windows-msvc` before building them on
  Windows.

## Reviews

- Review subagents can edit files even when asked only for findings. Scope them read-only, then
  read the full `git diff` afterwards and check each finding against the actual file.

## Writing style for READMEs and other docs

Write like a person documenting their own tool, not like a product page.

- Don't sell. State what the thing does and stop. No "exact", "precisely",
  "seamlessly", "effortlessly", "powerful", "without asking", or a colon
  followed by a list of features presented as if it were an achievement
  ("You choose the exact stream: video, audio, resolution and bitrate").
- Don't explain what the reader already knows (where a Downloads folder is,
  "use your package manager"). Don't describe obvious behaviour ("options can
  be combined").
- Say each thing once. If a table or a section already covers it, don't add a
  paragraph that restates it.
- Prefer short, direct sentences. No long clauses chained with "so that...,
  which...". No filler adjectives ("small", "simple", "robust").
- Little bold or italic emphasis. Don't use "bold lead-in: sentence" for
  list items or troubleshooting entries; use plain headings or plain text.
- README is for users: what it does, install, quick start, usage,
  troubleshooting. Build, CI, release and compression internals go in
  CONTRIBUTING.md, not docs/building.md.
- Put a short quick start near the top, before the full option reference.
- Merge overlapping lists and tables into one.
- Leave out implementation details (exit codes, internal file names, cache
  keys) unless a user would act on them.
- Check any claim in the docs against the code before writing it.

## Code comments

Default to no comment. Write one only for what a reader can't get from the
code: a reason, a constraint, a platform quirk, where a number came from, or
a link to a spec.

- No header that says what a file is or does ("The app that brings the
  extension to Safari"). This includes scripts, tests and workflows.
- Don't restate a name, a value or the next line
  (`let delivered = 0; // bytes passed to the player`). If a name needs
  explaining, rename it.
- Usage, environment variables and setup go in CONTRIBUTING.md.
- Put a comment next to the line it explains, and keep it to a line or two.
- When removing comments, keep the ones that give a reason. If a comment
  mixes a reason with a restatement, keep only the reason.
- Check the comments in the diff against these rules before committing.

## Commit messages

Use [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/)
unless the project or the user says otherwise.

- Types are `feat`, `fix`, `perf`, `docs`, `refactor`, `style`, `test`,
  `ci`, `build`, `chore` and `revert`.
- `feat` and `fix` are for changes users see. A change to tests, CI or the
  build uses `test`, `ci` or `build`, even when it adds or fixes something.
- A change to contributor docs is `docs(contributing)`.
- The description is in the imperative and starts in lower case:
  `fix: keep the log when setup fails`.
- Mark a breaking change with `!` and a `BREAKING CHANGE:` footer that says
  what users have to do differently.
- A revert's subject is `revert: ` followed by the reverted commit's
  subject. Keep the `This reverts commit <hash>.` line that `git revert`
  writes.
- A pull request title uses the same format, because a squash merge makes
  it the commit subject.

The writing rules for docs also apply to the body. A body says why the
change was made: the cause, the constraint, or a behaviour change the diff
doesn't make obvious.

- Skip the body if the subject says enough. Most docs commits need none.
- Don't restate the subject, the diff, or the content of the doc being
  committed. Findings go in the doc, not the commit.
- Don't list which files were updated ("PLAN.md and X are updated") or
  which tests were added. The diff shows both.
- Don't list every component or check a feature adds. Mention only the
  non-obvious design choice, if there is one.
- Setup details for a test (env vars, default paths) go in
  CONTRIBUTING.md, not the commit.
- Keep "(e.g. ...)" asides and quoted UI strings to the ones that matter,
  such as the exact error message being fixed.

## CI and release (GitHub Actions)

Use `ci.yml` and `release.yml` as the baseline, laid out as below. Add
workflows or split jobs when the project's needs call for it. Leave out
what doesn't apply, such as archives and `--version` for a library or web
app. The release workflow should use CI to build the tag's version and
publish CI's artifact, rather than build it again.

### Versions

- SemVer. A final release is `X.Y.Z`, and a pre-release `X.Y.Z-alpha.N`,
  `X.Y.Z-beta.N` or `X.Y.Z-rc.N`, with N counting from 1 for each version.
  No other pre-release words.
- The tag is the version with a `v`, such as `v1.2.0-beta.1`.
- A pre-release build adds the short commit hash, as a dev build does:
  `1.2.0-beta.1+abc1234`. A final release's build has the bare version.
  An archive name with the version in it has the built one.
- Choose the next version from the commits since the previous final
  release: a breaking change bumps the major version (the minor before
  1.0.0), a `feat` the minor, anything else the patch.

### Build profiles

A project with a compile step has two build profiles. Define both in the
project's build files (Cargo profiles, Makefile targets, .csproj
configurations), so a local build can use either and the workflow only
picks one.

- The build job picks the profile from the version. `0.0.0-dev+<sha7>`,
  alpha and beta builds use the fast profile. Release candidates and
  final releases use the release profile. Tests always use fast.
- Both profiles target the same minimum systems, so a pre-release runs
  wherever the release will:
  - macOS 12 or later: `MACOSX_DEPLOYMENT_TARGET=12.0`, or
    `-mmacosx-version-min=12.0`. Go and .NET have their own minimum: Go
    1.27 needs macOS 13 and .NET 11 needs macOS 14, so projects stay on
    Go 1.26 and .NET 10. The build machine doesn't set the minimum, so
    only the check needs an old runner: the oldest of each architecture,
    now `macos-15-intel` and `macos-15`.
  - Linux with glibc 2.39 or later (Ubuntu 24.04, Debian 13, Fedora 40).
    A binary needs at least the glibc it was built with, so Linux build
    and check jobs run on `ubuntu-24.04`, and on `ubuntu-24.04-arm` for
    arm64. A build in a container uses the container's glibc instead, so
    it can stay on the latest runner. Its image needs glibc 2.39 or older,
    unless the package brings its own glibc, as a Flatpak does. When
    GitHub retires `ubuntu-24.04`, raise the minimum to the glibc of the
    oldest Ubuntu runner left.
  - Windows build 20348 or later: Windows Server 2022 and every
    Windows 11. C and C++: `_WIN32_WINNT=0x0A00` and
    `NTDDI_VERSION=0x0A00000A` (`NTDDI_WIN10_FE`). .NET with a Windows
    target framework:
    `<SupportedOSPlatformVersion>10.0.20348.0</SupportedOSPlatformVersion>`.
    Rust and Go have no setting; their own minimum is older. The build
    machine doesn't set the minimum on Windows, so only the check needs
    an old runner: x64 on `windows-2022`, arm64 on `windows-11-arm`.
    When GitHub retires `windows-2022`, raise the minimum to the oldest
    Windows runner left.
  - Android 9 (API level 28) or later: the NDK's
    `aarch64-linux-android28-clang`, CMake `-DANDROID_PLATFORM=28`, Rust
    `cargo ndk --platform 28`.
  - x86_64 CPUs from x86-64-v3 (AVX2): `-march=x86-64-v3`, Rust
    `-C target-cpu=x86-64-v3`, Go `GOAMD64=v3`, MSVC `/arch:AVX2`, .NET
    Native AOT `<IlcInstructionSet>x86-64-v3</IlcInstructionSet>`.
    On macOS, x86-64-v2 instead (`-march=x86-64-v2`, Rust
    `-C target-cpu=x86-64-v2`, Go `GOAMD64=v2`, .NET `x86-64-v2`),
    because the 2013 Mac Pro runs macOS 12 and has no AVX2.
  - arm64 CPUs from ARMv8.2-A: `-march=armv8.2-a`, Rust
    `-C target-feature=+v8.2a`, Go `GOARM64=v8.2`, MSVC `/arch:armv8.2`,
    .NET Native AOT `<IlcInstructionSet>armv8.2-a</IlcInstructionSet>`.
    On macOS, use `-mcpu=apple-m1` instead, which every Apple silicon Mac
    supports. Rust already defaults to it there.
  - A local build targets the host's CPU family instead:
    `-march=<family>` on x86_64 (such as `znver2`), and on arm64
    `-mcpu=<family>` (such as `neoverse-n1`, or `apple-m2` on a Mac) in
    place of `-march`, which would override it. Rust uses
    `-C target-cpu=<family>` on all of them. Find the family in the
    `native` line of `rustc --print target-cpus`, or on x86_64 with
    `gcc -march=native -Q --help=target | grep -m1 'march='`. Pass it on
    the command line or in an environment variable, not in the project's
    build files, and don't ship the result. Go and MSVC can't target a CPU
    family, so they keep the minimums above.
- Link or bundle a runtime when the minimum system doesn't ship it:
  the Visual C++ runtime, MinGW's runtime DLLs (`-static`), Android's
  C++ library (`-DANDROID_STL=c++_static`) and the .NET runtime
  (`SelfContained`, which Native AOT already is). glibc, Android's libc,
  macOS's system libraries and Windows' UCRT stay dynamic.
- MSVC links the Visual C++ runtime statically and the UCRT dynamically:
  `/MT`, and `/NODEFAULTLIB:libucrt.lib /DEFAULTLIB:ucrt.lib` to link.
  Rust: `-C target-feature=+crt-static` and the same two linker arguments
  (`-C link-arg=…`), in both profiles, since Rust always uses the release
  runtime. C and C++ fast builds use `/MTd` alone, because Windows doesn't
  ship the debug UCRT.
- Nothing is signed with a certificate. On macOS, ad-hoc sign the
  binary with `codesign --force --sign -`, because Apple silicon won't
  run unsigned arm64 code. Do it after `lipo` and `strip` and before
  archiving, because changing a signed file breaks its signature.
  Gatekeeper blocks and SmartScreen warns about the download, so the
  README says how to open it on macOS and Windows.
- Builds don't record the build machine's paths or the build time. Set
  `SOURCE_DATE_EPOCH` to the commit time. C and C++:
  `-ffile-prefix-map=$PWD=.`. Rust: `--remap-path-prefix=$PWD=.` and
  `--remap-path-prefix=$CARGO_HOME=/cargo`. Go: `-trimpath`. MSVC:
  `/Brepro` to compile and link, and `/PDBALTPATH:%_PDB%` to link. MSVC
  has no documented way to remap source paths, so its binaries keep
  them.
- Rust flags go in `.cargo/config.toml` under `[target.'cfg(…)']` keys,
  with the ones for every target under `cfg(all())`. Cargo joins the
  flags of every target key that matches, but then ignores
  `build.rustflags`, so the config doesn't use it. CI adds the flags that
  need a value from the build, such as the path remaps and PGO's, to the
  same keys: `cargo --config "target.'cfg(all())'.rustflags=[…]"`.
  `RUSTFLAGS` replaces all of them, so CI doesn't use it. A local build
  that sets it has to repeat the config's flags it still needs.
- The runners' CPUs are above the CPU minimums, and the Windows runners
  have the Visual C++ runtime installed, so a build that lost either
  setting would still pass CI. Two guards catch it:
  - A build with a stamped version, which only CI makes, stops with an
    error when it isn't built for the CPU minimum. The build files
    check it, such as `build.rs` reading `CARGO_CFG_TARGET_FEATURE` or
    CMake comparing its `-march` value.
  - The build job fails when the binary imports a runtime that should
    be linked in: `vcruntime140.dll` or MinGW's DLLs on Windows,
    `libc++_shared.so` on Android. `llvm-objdump -p` lists the imports.
    The UCRT's `api-ms-win-crt-*.dll` imports are expected.
- fast: build time comes first, and debugging close behind. Binary size
  and speed don't matter.
  - No optimisation: `-O0`, Rust's `dev` profile, .NET `Debug`. No LTO,
    stripping or packing.
  - Full debug info (`-g`, Rust `debug = true`), so backtraces and
    debuggers work on any dev or pre-release build. Linux, Android,
    MinGW and Go binaries carry it inside. Elsewhere it's a separate
    file, so the archive ships it next to the binary: on Windows the
    `.pdb` the linker wrote, under its own name (Rust's has underscores
    for hyphens), and on macOS a `.dSYM` from `dsymutil`, run on the
    universal binary while the object files still exist. .NET:
    `<DebugType>embedded</DebugType>`.
  - Use parallel codegen and a faster linker (lld, mold) where the
    toolchain supports them. Use incremental builds locally but not in
    CI (Rust `CARGO_INCREMENTAL=0`), where their output is large and
    rarely reused from one commit to the next.
  - Cache the build output, keyed like the toolchain cache. For C and
    C++, that means sccache (`CMAKE_<LANG>_COMPILER_LAUNCHER=sccache`),
    with its folder saved like the other caches. MSVC needs `/Z7` for it
    (CMake 3.25 or later: `CMAKE_MSVC_DEBUG_INFORMATION_FORMAT=Embedded`),
    because sccache can't cache compiles that write to a shared `.pdb`.
- release: fast, small binaries. Speed comes first, and size close
  behind. Build time doesn't matter.
  - Optimise fully: `-O3`, Rust `opt-level = 3`, MSVC `/O2`. Add LTO
    across all code (MSVC `/GL` to compile, `/LTCG` to link), one codegen
    unit, dead-code removal
    (`-ffunction-sections -fdata-sections -Wl,--gc-sections`; on macOS,
    `-Wl,-dead_strip`; MSVC `/Gy /Gw` and `/OPT:REF`) and identical code
    folding with lld, mold or gold (`-Wl,--icf=all` for Rust,
    `-Wl,--icf=safe` for C and C++, where a dependency may compare
    function addresses; MSVC `/OPT:ICF`). Rust also gets
    `panic = "abort"`.
  - .NET: Native AOT (`PublishAot`), with `OptimizationPreference` set
    to `Speed`, and `InvariantGlobalization` unless the app needs culture
    data. Native AOT builds on the system it targets. An app that can't
    use it publishes single-file instead (`PublishSingleFile`), trimmed
    (`PublishTrimmed`) if it supports trimming.
  - Strip everything. Don't build or ship debug info, symbol tables or
    symbol files (`.pdb`, `.dSYM`, `.debug`, `.dbg`). Go: `-ldflags='-s -w'`.
    Rust: `strip = true`, `debug = false`. C and C++: `-s`, or
    `strip --strip-all`. On macOS the linker ignores `-s`, so run `strip`
    on the binary.
  - Pack with UPX `--best --lzma`. Pin UPX and cache it like any other
    tool. Skip packing for CLI apps, which would unpack on every start; on
    targets UPX doesn't support; and on macOS, where UPX output breaks
    code signing and needs `--force-macos`. Also skip it when the
    package format already compresses its contents (AppImage,
    Flatpak). The check job runs the packed binary, so a bad pack fails CI.
  - With lld from LLVM 21 or later (Linux and Android builds), try
    `-Wl,--bp-compression-sort=both` once per project. It puts similar
    functions and data next to each other, which can make the packed
    binary and the archive smaller. Keep it if it does.
  - Use profile-guided optimisation (PGO) only when the project has a
    workload that represents real use and PGO makes it measurably
    faster. The workload has to run every path whose speed matters,
    because code it doesn't run is optimised for size. Train on the
    target itself: build with `-fprofile-generate` (Rust
    `-C profile-generate`, MSVC `/GENPROFILE`), run the workload, merge
    the profiles with `llvm-profdata merge`, then build again with
    `-fprofile-use` (Rust `-C profile-use`, MSVC `/USEPROFILE`). Use the
    `llvm-profdata` from the compiler's own LLVM version (Rust: the
    `llvm-tools` component). GCC reads its `.gcda` files without a
    merge, and MSVC merges its `.pgc` files at link time.
    With Clang, add a context-sensitive round: build with
    `-fprofile-use=<profile> -fcs-profile-generate`, run the workload
    again, merge both profiles and build with the result. Go reads
    a committed `default.pgo` CPU profile instead. Skip PGO on any target
    CI can't run natively.

### ci.yml

- Triggers: `push` with `branches: ['**']` and
  `paths-ignore: ['**.md', LICENSE]`, `workflow_dispatch`, and
  `workflow_call` with a required `version` input. The `branches` filter
  keeps tag pushes out. Without it, a tag would also start a run of its
  own, since path filters don't apply to tags. No `pull_request` trigger:
  with branch pushes it runs everything twice. A project that takes outside
  contributions adds one, because a fork's pushes don't run CI in this
  repository, and gives every job
  `if: ${{ github.event_name != 'pull_request' || github.event.pull_request.head.repo.full_name != github.repository }}`,
  so only pull requests from forks run.
- `concurrency` cancels an older run on the same branch, but not a tag's
  run, which includes the one release.yml calls:
  `group: ci-${{ github.ref }}` and
  `cancel-in-progress: ${{ !startsWith(github.ref, 'refs/tags/') }}`.
  A called workflow gets the caller's `github` context, so `event_name`
  can't tell a call apart, and `github.workflow` is release.yml's name.
- `permissions: contents: read` at the top. `timeout-minutes` on every job.
- Runners depend on the job:
  - Linux builds outside a container, and Linux, macOS and Windows check
    jobs, use the runners named under the minimum systems.
  - Every other job, including container builds, Android builds and
    release.yml's own, uses `ubuntu-latest`, `macos-latest`,
    `windows-latest`, for arm64 `ubuntu-26.04-arm` and `windows-11-arm`,
    and for Intel Macs `macos-26-intel`. Arm64 Linux has no `-latest`
    label, so move it when `ubuntu-latest` moves. Intel Macs stay on
    `macos-26-intel`, because macOS 26 is the last release for them.
  - Pin any other job to an older runner only for a concrete reason, and
    say why in a comment.
- Jobs:
  - lint, on Linux: the language's linters, plus actionlint, pinned:
    `docker run --rm -v "$PWD:/repo" -w /repo rhysd/actionlint:<version> -color`.
  - test: a matrix with Linux and the platform(s) the project ships for.
    Add a job only when it tests something the others can't (an old shell
    version, a script that only runs on Linux in release.yml).
  - build: runs on every push and doesn't wait for lint or test, so every
    run has an artifact. Stamps `inputs.version`, with `+<sha7>` for a
    pre-release, or `0.0.0-dev+<sha7>` without one. Writes a step summary
    table (archive, size, SHA-256).
    Each build job uploads its archives and their `.sha256` files as an
    artifact named `release-<target>`, with `retention-days: 1` and
    `if-no-files-found: error`. Jobs can't add to a shared artifact.
  - check: `needs: build`, on the target platform. Extracts the archive with
    that system's own tools, as a user would, runs the binary or script and
    checks `--version` says the built version. On macOS, run each half of
    a universal binary on its own architecture. Without an Intel runner,
    run the x86_64 half through Rosetta, and fail, not warn, when Rosetta
    is missing. If build already runs on the target, do this in build
    instead.
- The source says its version is `0.0.0-dev`; only built copies get a real
  one. Anything in the code that acts on its version (download URLs,
  release-only behaviour) must handle `0.0.0-dev+<sha7>` and pre-releases
  such as `X.Y.Z-beta.N+<sha7>`. A pre-release build's tag is its version
  without the `+<sha7>`.
- Archives are reproducible (fixed order, owners and mtimes from the
  commit), with `.sha256` files written by `sha256sum --text` (two
  spaces before the name).
- Cache anything slow to install: toolchains, modules, downloaded packages.
  Pin tool and module versions and put them in the cache key. For large
  caches, restore with fallback `restore-keys` and save only on `main`.
  On Linux, a cache that holds compiled files also needs the system they
  were built on (such as `ubuntu-24.04`, not `ubuntu-latest`) and the
  architecture in its key and `restore-keys`.

### release.yml

- `on: push: tags: ['v*']`, three jobs:
  - version: checks the tag against
    `^v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(-(alpha|beta|rc)\.[1-9][0-9]*)?$` and
    outputs the version without the `v`.
  - ci: `uses: ./.github/workflows/ci.yml` with that version.
  - release: `needs: [version, ci]`, with `contents: write`,
    `actions: write`, `id-token: write`, `attestations: write`. Checks out
    with `fetch-depth: 0` and fetches the tags again, since
    `actions/checkout` makes the pushed tag lightweight and loses its
    message. Downloads the `release-*` artifacts into one folder
    (`pattern: release-*`, `merge-multiple: true`), writes the notes (also
    to the step summary), attests the archives with `actions/attest`
    (`if: ${{ !github.event.repository.private }}`), then publishes and
    finally deletes the run's `release-*` artifacts.
- Publish: the title is the tag, with its `v`; a version with a
  hyphen gets `--prerelease`; `--verify-tag`. If the release already
  exists, `gh release upload --clobber` and `gh release edit` instead of
  `create`, so a failed job can be re-run. Re-running only the failed
  job works for a day, while the artifacts last. After that, re-run all
  jobs.
- Tag a release with `git tag -a vX.Y.Z -m "vX.Y.Z"`. A second `-m` adds a
  summary to the top of the release notes.

### Release notes

A script in the repo writes them, in the project's own language. It takes
the tag, the repository and the release's `.sha256` files. Every project's
notes have these parts, in this order, and leave out a part with nothing
in it:

1. For a pre-release, this warning:

   ```
   > [!WARNING]
   > This is a pre-release, for trying things out before X.Y.Z is final. Please report problems in [Issues](<repo URL>/issues).
   ```

2. The tag's message without its first line, if it has more lines.
3. `## Download`: a `| System | Download |` table of the archives named in
   the `.sha256` files, with one row for each system (Windows, macOS, Linux
   or Android) and that system's links, separated by ` · `, such as
   `| Windows | [x64](<link>) · [arm64](<link>) |`. For each kind of file
   the project ships, the script lists a glob, its system, and its link
   text, or none to show the file's name; a file that matches none is an
   error. Rows and links follow the script's list. A project can give a
   system's row a longer name, such as `macOS (Apple silicon and Intel)`.
   Then
   `For how to install it, see [<heading>](<link>) in the README.`, linking
   the README at the tag at its first `##` or `###` heading about a quick
   start, installing or downloading. Without one, it's
   `For how to install it, see the [README](<link>).`
4. `## What's changed`:
   - A pre-release lists the commits since the previous tag; a final
     release lists everything since the previous final release. Oldest
     first, without merges.
   - `### ⚠️ Breaking changes`, `### ✨ Features` (`feat`),
     `### 🐛 Fixes` (`fix`), `### ⚡ Performance` (`perf`) and
     `### 📖 Documentation` (`docs`). A breaking change is listed only
     under breaking changes, with its `BREAKING CHANGE:` text, or its
     description when it only has a `!`.
   - Everything else, including `docs(contributing)` and commits that
     don't follow Conventional Commits, in a `<details>` block with
     `<summary>🧰 Other changes (N)</summary>`.
   - An entry under a heading is the description without its type,
     capitalised, after `**scope:**` if there is one. Other changes show
     the whole subject. Each entry ends with ``([`abc1234`](<commit link>))``.
   - A reverted commit and its revert are both left out when both are in
     the notes' range. Otherwise the revert is listed under other changes.
   - `No user-facing changes.` when nothing has a heading and every commit
     has a type.
   - `**Full changelog:** [vA...vB](<compare link>)`, or
     `**Full changelog:** [all commits](<commits link>)` for the first
     release.
5. A `<details>` block with `<summary>🔒 SHA-256</summary>`:
   `Download the file's .sha256 too, and run its line in the folder with both. It prints OK or True if the file is intact.`
   (with `.sha256`, `OK` and `True` in code), then for each system in the
   order of the table, `<system>:` and a code block with a line per file:

   - `Windows, in PowerShell:` (`powershell`):
     `$hash, $file = (Get-Content '<file>.sha256') -split '\s+'; (Get-FileHash $file).Hash -eq $hash`
   - `macOS:` (`sh`): `shasum -a 256 -c '<file>.sha256'`
   - `Linux:` and `Android:` (`sh`): `sha256sum -c '<file>.sha256'`

Parts are separated by one blank line. Tests cover each part, with a
temporary repository for the commit ranges and the tag's message.
