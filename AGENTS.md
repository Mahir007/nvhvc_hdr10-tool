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
- Setup details for a test (env vars, default paths) go in a comment in
  the test, not the commit.
- Keep "(e.g. ...)" asides and quoted UI strings to the ones that matter,
  such as the exact error message being fixed.

## CI and release (GitHub Actions)

Use `ci.yml` and `release.yml` as the baseline, laid out as below. Add
workflows or split jobs when the project's needs call for it. The release
workflow should use CI to build the tag's version and publish CI's artifact,
rather than build it again.

### Versions

- SemVer. A release is `X.Y.Z`, and a pre-release `X.Y.Z-alpha.N`,
  `X.Y.Z-beta.N` or `X.Y.Z-rc.N`, with N counting from 1 for each version.
  No other pre-release words.
- The tag is the version with a `v`, such as `v1.2.0-beta.1`.
- A pre-release build adds the short commit hash, as a dev build does:
  `1.2.0-beta.1+abc1234`. A release build has the bare version. An archive
  name with the version in it has the built one.
- Choose the next version from the commits since the previous final
  release: a breaking change bumps the major version (the minor before
  1.0.0), a `feat` the minor, anything else the patch.

### Build profiles

A project with a compile step has two build profiles. Define both in the
project's build files (Cargo profiles, Makefile targets, .csproj
configurations), so a local build can use either and the workflow only
picks one.

- The build job picks the profile from the version. `0.0.0-dev+<sha7>`,
  alpha and beta builds use fast. Release candidates and final releases
  use release. Tests always use fast.
- Both profiles target the same minimum systems, so a pre-release runs
  wherever the release will:
  - macOS 12 or later: `MACOSX_DEPLOYMENT_TARGET=12.0`, or
    `-mmacosx-version-min=12.0`.
  - x86_64 CPUs from x86-64-v3 (AVX2): `-march=x86-64-v3`, Rust
    `-C target-cpu=x86-64-v3`, Go `GOAMD64=v3`, MSVC `/arch:AVX2`.
  - arm64 CPUs from ARMv8.2-A: `-march=armv8.2-a`, Rust
    `-C target-feature=+v8.2a`, Go `GOARM64=v8.2`, MSVC `/arch:armv8.2`.
    On macOS, use `-mcpu=apple-m1` instead, which every Apple silicon Mac
    supports. Rust already defaults to it there.
  - A local build targets the host's CPU family instead: `-march=znver2`
    on x86_64, and on arm64 `-mcpu=neoverse-n1` (`-mcpu=apple-m2` on a
    Mac) in place of `-march`, which would override it. Rust uses
    `-C target-cpu=<family>` on all of them. Find the family in the
    `native` line of `rustc --print target-cpus`, or on x86_64 with
    `gcc -march=native -Q --help=target | grep -m1 'march='`. Pass it on
    the command line or in an environment variable, not in the project's
    build files, and don't ship the result. Go and MSVC can't target a CPU
    family, so they keep the minimums above.
- fast: build time matters most. Binary size and speed don't.
  - No optimisation: `-O0`, Rust's `dev` profile, .NET `Debug`. No LTO,
    stripping or packing.
  - Full debug info (`-g`, Rust `debug = true`), so backtraces and
    debuggers work on any dev or pre-release build.
  - Use incremental builds, parallel codegen and a faster linker (lld,
    mold) where the toolchain supports them.
  - Cache the build output, keyed like the toolchain cache.
- release: small, fast binaries. Size comes first. Build time doesn't
  matter.
  - Optimise fully: `-O3`, Rust `opt-level = 3`. Add LTO across all code,
    one codegen unit, and dead-code removal
    (`-ffunction-sections -fdata-sections -Wl,--gc-sections`; on macOS,
    `-Wl,-dead_strip`). Rust also gets `panic = "abort"`.
  - Strip everything. Don't build or ship debug info, symbol tables or
    symbol files (`.pdb`, `.dSYM`, `.debug`). Go: `-trimpath -ldflags='-s -w'`.
    Rust: `strip = true`, `debug = false`. C and C++: `-s`, or
    `strip --strip-all`. On macOS the linker ignores `-s`, so run `strip`
    on the binary. Strip before code signing, because changing a signed
    file breaks its signature.
  - Pack with UPX `--best --lzma`. Pin UPX and cache it like any other
    tool. Skip packing on targets UPX doesn't support, and on macOS, where
    UPX output breaks code signing and needs `--force-macos`. Also skip it
    when the package format already compresses its contents (AppImage,
    Flatpak). The check job runs the packed binary, so a bad pack fails CI.

### ci.yml

- Triggers: `push` to all branches with `paths-ignore: ['**.md', LICENSE]`,
  `workflow_dispatch`, and `workflow_call` with a required `version` input.
  No `pull_request` trigger: with branch pushes it runs everything twice.
- `concurrency` cancels an older run on the same branch, but not when
  called from release.yml or for a tag:
  `cancel-in-progress: ${{ github.event_name != 'workflow_call' && !startsWith(github.ref, 'refs/tags/') }}`.
- `permissions: contents: read` at the top. `timeout-minutes` on every job.
- Runners are `ubuntu-latest`, `macos-latest`, `windows-latest`. Pin an
  older one only for a concrete reason, and say why in a comment.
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
    Uploads an artifact named `release` with the archives and their
    `.sha256` files, `retention-days: 1`, `if-no-files-found: error`.
  - check: `needs: build`, on the target platform. Extracts the archive with
    that system's own tools, as a user would, runs the binary or script and
    checks `--version` says the built version. On macOS, run both halves of
    a universal binary (x86_64 through Rosetta) and fail, not warn, when
    Rosetta is missing. If build already runs on the target, do this in
    build instead.
- The source says its version is `0.0.0-dev`; only built copies get a real
  one. Anything in the code that acts on its version (download URLs,
  release-only behaviour) must handle `0.0.0-dev+<sha7>` and
  `X.Y.Z-beta.N+<sha7>`. A pre-release build's tag is its version without
  the `+<sha7>`.
- Archives are reproducible (fixed order, owners and mtimes from the
  commit), with `.sha256` files in `sha256sum` format.
- Cache anything slow to install: toolchains, modules, downloaded packages.
  Pin tool and module versions and put them in the cache key. For large
  caches, restore with fallback `restore-keys` and save only on `main`.

### release.yml

- `on: push: tags: ['v*']`, three jobs:
  - version: checks the tag against
    `^v[0-9]+\.[0-9]+\.[0-9]+(-(alpha|beta|rc)\.[1-9][0-9]*)?$` and
    outputs the version without the `v`.
  - ci: `uses: ./.github/workflows/ci.yml` with that version.
  - release: `needs: [version, ci]`, with `contents: write`,
    `actions: write`, `id-token: write`, `attestations: write`. Checks out
    with `fetch-depth: 0` and fetches the tags again, since
    `actions/checkout` makes the pushed tag lightweight and loses its
    message. Downloads the `release` artifact, writes the notes (also to
    the step summary), attests the archives with `actions/attest`
    (`if: ${{ !github.event.repository.private }}`), then publishes and
    finally deletes the run's `release` artifact.
- Publish: the title is the tag, with its `v`; a version with a
  hyphen gets `--prerelease`; `--verify-tag`. If the release already
  exists, `gh release upload --clobber` and `gh release edit` instead of
  `create`, so a failed job can be re-run.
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
   - A reverted commit and its revert are both left out.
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
