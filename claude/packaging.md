---
description: "Debian and Windows packaging with Git provenance filenames, MSYS2 dependencies, and GitHub Actions releases. Always loaded; enforced only when a project builds, publishes, or releases .deb packages or Windows packages."
---

# Debian and Windows Packaging

## Requirement

This rule is always loaded. It SHALL be enforced only when a project builds, publishes, or releases packages for Debian-based Linux or for Windows, including local builds, CI, and release pipelines.

| Platform | Package | Extension |
| --- | --- | --- |
| Debian-based Linux (Debian, Ubuntu, and derivatives) | Debian package | `.deb` |
| Windows | Self-extracting archive | `.exe` |

A project with no packaging for a platform SHALL NOT add packaging for that platform to satisfy this rule. A project that packages for one platform SHALL follow this rule for that platform only.

When a project produces packages for a platform, every existing and future package target for that platform SHALL emit the filename below. The Git provenance suffix is mandatory.

`<name>` is the existing unversioned artifact stem. `powerpc-vle-llvm.deb` and `powerpc-vle-llvm.exe` are that stem only. Generated artifacts SHALL NOT keep the bare name.

## Filename

Both platforms SHALL use the same filename scheme. Only the extension differs.

```
<name>[-<tag>]~git<YYYYMMDD>.<commit>[.dirty].<ext>
```

`<ext>` is `deb` for Debian-based Linux and `exe` for Windows.

The tag is copied as Git records it, including a leading `v`.

| Git state | Generated filename |
| --- | --- |
| Untagged, clean | `powerpc-vle-llvm~git20261208.fa4c65502927.deb` |
| Untagged, dirty | `powerpc-vle-llvm~git20261208.fa4c65502927.dirty.deb` |
| Tagged, clean | `powerpc-vle-llvm-v1.0.0~git20261208.fa4c65502927.deb` |
| Tagged, dirty | `powerpc-vle-llvm-v1.0.0~git20261208.fa4c65502927.dirty.deb` |
| Untagged, clean | `powerpc-vle-llvm~git20261208.fa4c65502927.exe` |
| Untagged, dirty | `powerpc-vle-llvm~git20261208.fa4c65502927.dirty.exe` |
| Tagged, clean | `powerpc-vle-llvm-v1.0.0~git20261208.fa4c65502927.exe` |
| Tagged, dirty | `powerpc-vle-llvm-v1.0.0~git20261208.fa4c65502927.dirty.exe` |

## Enforcement

- **One implementation.** A project that packages for both platforms SHALL compute both filenames with one shared script or build step, and SHALL use the same `<name>` for the same product on both.
- **Tag.** Include `-<tag>` only when that exact commit is tagged. SHALL NOT use `git describe` or any ancestor tag. If several tags point at that commit, the build SHALL fail until one tag is selected explicitly.
- **Automation tags.** Tags that the release workflow creates for itself SHALL be ignored when choosing `<tag>`, so that rebuilding a released commit gives the same filename.
- **Date.** `<YYYYMMDD>` SHALL be the committer date in UTC. SHALL NOT use the author date or the build clock.
- **Commit.** `<commit>` SHALL be exactly 12 lowercase hexadecimal digits, the leading digits of the object id. This applies to both SHA-1 and SHA-256 repositories.
- **Dirty.** Append `.dirty` when the worktree has staged, unstaged, untracked, or submodule changes. Build outputs and generated packages SHALL be ignored by Git so that they do not mark a clean checkout dirty.
- **Missing Git metadata.** The packaging target SHALL fail. SHALL NOT invent a date, commit, tag, or `0` revision.
- **Windows characters.** In a project that packages for Windows, if `<name>` or `<tag>` contains a character that Windows forbids in filenames (`< > : " / \ | ? *`), the build SHALL fail on every platform. SHALL NOT rewrite the name silently.

## Debian-Based Linux

- **Format.** The package SHALL be a `.deb` that installs with `apt install ./<file>.deb`.
- **Debian metadata.** The filename does not replace control data. `Package`, `Version`, and `Architecture` inside the `.deb` SHALL stay valid Debian fields.
- **Dependencies.** Runtime dependencies SHALL be declared in `Depends` or bundled inside the package.
- **Local build.** A user SHALL be able to build the `.deb` from a Git checkout with one documented command, such as `make deb`.
- **Target release.** The project SHALL name the oldest Debian or Ubuntu release it supports. The package SHALL be built on that release or an older one, because binaries linked against a newer C library do not start on an older system.

## Windows

### Self-Extracting Archive

- **Format.** The Windows package SHALL be a single self-extracting `.exe` archive that holds the built programs and the files they need.
- **Extraction.** Running the `.exe` SHALL extract its contents without a separate archiver. The user SHALL be able to choose the destination folder. The `.exe` SHALL also accept command-line options that extract it unattended to a given folder, so that CI can test it.
- **Privileges.** Extraction to a folder the user can write SHALL NOT require administrator rights.
- **Standalone.** The extracted programs SHALL run on a Windows machine without MSYS2. Every DLL they need that Windows does not provide SHALL be bundled beside them or linked statically.
- **Tooling.** The tool that creates the archive SHALL come from `C:\msys64`. NSIS (`mingw-w64-ucrt-x86_64-nsis`) is the recommended choice. The MSYS2 7-Zip package ships only the console module `7zCon.sfx`, which does not ask the user for a folder.

### Local Build

- **User build.** A user SHALL be able to build the `.exe` on their own Windows machine from a Git checkout with one documented command, such as `make win`. Building the `.exe` SHALL NOT depend on CI, on a secret, or on a Linux host.
- **Same command.** The GitHub Actions workflow SHALL build the `.exe` with the same command that a user runs locally.
- **Documentation.** The project SHALL document the build command and the exact `pacman -S --needed ...` line that installs its dependencies.
- **Shell.** The build SHOULD also start from PowerShell or Command Prompt, for example through a launcher that runs `C:\msys64\usr\bin\bash.exe` by its full path. This keeps the `bash.exe` of WSL or Git for Windows from being picked up.

### MSYS2 Dependencies

- **Location.** Every Windows build in a project covered by this rule, local or in CI, SHALL take its dependencies from the MSYS2 installation at `C:\msys64`. This includes builds that do not produce a package.
- **Coverage.** The compiler, linker, build tools, archiver, native libraries, and `git` used by the build SHALL be installed under `C:\msys64` with `pacman`. The build SHALL NOT take them from Chocolatey, vcpkg, Visual Studio, or tools preinstalled elsewhere on a CI runner.
- **Language packages.** Source dependencies fetched by a language package manager, such as Cargo crates or Python packages, MAY come from that manager. The manager and its toolchain SHALL themselves come from `C:\msys64`.
- **Environment.** The project SHALL name one MSYS2 environment, such as `UCRT64`, and SHALL use it for every Windows build.
- **Missing dependencies.** If `C:\msys64` or a required package is missing, the build SHALL fail and name what is missing. It SHALL NOT fall back to another location.

## GitHub Actions Releases

Each platform that a project packages for SHALL be built and released by a GitHub Actions workflow under `.github/workflows/`. Both platforms MAY share one workflow with a job for each, or have one workflow each.

### Build

- **Debian runner.** The Debian job SHALL run on a pinned Ubuntu runner or in a pinned Debian or Ubuntu container, such as `ubuntu-24.04`.
- **Windows runner.** The Windows job SHALL run on a Windows runner and SHALL use MSYS2 at `C:\msys64`. `msys2/setup-msys2` installs elsewhere by default, so the workflow SHALL set `release: false` to use the installation at `C:\msys64`.
- **Git metadata.** The checkout SHALL include every tag that points at the built commit, for example with `fetch-depth: 0`. A shallow checkout of a branch can miss those tags.
- **Naming.** Each job SHALL produce the filename defined above and SHALL fail if the package is missing or its name ends in `.dirty`.
- **Smoke test.** Before release, the Debian job SHALL install the `.deb` and run a packaged program. The Windows job SHALL extract the `.exe` and run a packaged program with `C:\msys64` removed from `PATH`.

### Release

- **Trigger.** The project SHALL define which event publishes a release. Pushed version tags such as `v*` are recommended. Releasing every push replaces all three kept releases within a few commits.
- **Publication.** The workflow SHALL publish the built packages as assets of a GitHub release. SHALL NOT publish from pull requests.
- **Permissions.** Only the release job SHALL have `contents: write`. Build jobs SHALL have `contents: read`.
- **Tilde.** GitHub replaces `~` with `.` in the names of release assets, so the downloaded file has `.git` where the built file has `~git`. The workflow SHALL upload the file unchanged and SHALL set the asset label to the exact filename, for example `gh release create <tag> "<path>#<filename>"`.
- **Shared release.** When both platforms share one release, it SHALL be published only after both builds succeed, so that each release holds both packages.
- **Separate releases.** When each platform has its own release, each SHALL use its own automation tag, because one Git tag can carry only one release.
- **Automation tags.** A release that is not attached to an existing version tag SHALL use a tag with a reserved prefix, such as `ci-deb-<YYYYMMDD>-<commit>` or `ci-win-<YYYYMMDD>-<commit>`, and SHALL target the built commit. Git does not allow `~` in tag names. The release title SHALL be the exact filename without its extension.
- **Reruns.** Rerunning the workflow for a release that already exists SHALL replace its assets and SHALL NOT create a second release for the same platform.

### Retention

- **Limit.** After each successful release, the workflow SHALL keep the three newest releases of each platform and delete the older ones. Three shared releases, or three releases per platform, both satisfy this.
- **Order.** Releases SHALL be ordered by publication time, newest first.
- **Scope.** The workflow SHALL delete only releases that this automation published. It SHALL NOT delete drafts or releases that people created by hand.
- **Failure.** A failed build or upload SHALL NOT delete any release.
- **Tags.** Deleting a release SHALL also delete its automation tag. It SHALL NOT delete a version tag or any other tag that a person created.
- **Concurrency.** Publishing and pruning SHALL run in one concurrency group that does not cancel a run in progress.

Example for shared releases on `v*` tags, where every such release comes from this workflow:

```sh
gh release list --exclude-drafts --limit 100 --json tagName,publishedAt \
  --jq '[.[] | select(.tagName | startswith("v"))] | sort_by(.publishedAt) | reverse | .[3:][].tagName' |
  xargs -r -n 1 gh release delete --yes
```

For automation tags, match the reserved prefix and add `--cleanup-tag`.

## Verification

A project that builds packages SHALL have automated tests covering:

- The four filename states above for each platform it packages: untagged clean, untagged dirty, tagged clean, and tagged dirty.
- Rejection of an ancestor tag.
- Failure when several tags point at the exact commit and none has been selected.
- Failure when Git metadata is missing.
- Ignoring automation tags, when the workflow creates them.
- Identical filenames apart from the extension, when the project packages for both platforms.
- Retention that keeps the three newest releases and leaves unrelated releases alone, when the selection logic lives in a project script.
