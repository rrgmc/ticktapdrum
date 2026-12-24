# TickTapDrum: repository guide

TickTapDrum is a drum machine for people with little music knowledge. The design is in
[`docs/DESIGN.md`](docs/DESIGN.md); its "Proof-of-concept milestones" section says what has been
done so far. How to build and run it is in [`BUILDING.md`](BUILDING.md).
[`README.md`](README.md) is for people who use the app, so keep build details out of it.

## Commands

Tasks are in `Taskfile.yml` (`task --list`); BUILDING.md has the setup and the details.

- `task check`: format check, clippy and tests. Run it before calling a change done.
- `task run`: run the desktop app.
- `task build:android` / `task build:ios`: build the Android APK / the iOS app (macOS only).
- `tools/changelog/changelog.sh preview`: show how the `changelog.d/` entries will read.

## How the user wants the work done

- **Do not start implementing until the user asks.** Discussing, researching and writing up
  designs are fine; code waits for an explicit go-ahead, usually "start the next milestone".
- **Act as the coordinator.** Split work into independent pieces and delegate them to subagents,
  at most 3 at a time. Keep integration, review, testing and commits in the main session. Each
  subagent that writes code works in its own crate or folder (or its own worktree) so no two write
  the same files, and does not commit.
- **Commit as you go**, one focused commit per piece. Push and merge only when the user asks.
- **Check on a real target before calling something done**, and say plainly what was not checked
  (for example, sound nobody has listened to). Record findings in `docs/DESIGN.md`.

## Worktrees

**Always work in a git worktree.** Before the first edit to a tracked file, call `EnterWorktree`
instead of `git checkout -b`. Never edit the main checkout directly. Worktrees live under
`.claude/worktrees/`, which git ignores.

## Platform code

**Keep code only one platform compiles in files of its own**, never in `#[cfg]` blocks inside
shared code, and add each such file to the platform lists in `ci.yml`'s "changes" job: pull
requests run Windows, macOS and iOS only when their own files change. `cfg!()` expressions that
compile everywhere may stay in shared code. Label a risky change inside shared code `ci:full`.

## Swift code

**Before writing or changing Swift code, or the iOS build**, read the
[Swift guide](https://github.com/RangelReale/personal-ai-shared/blob/master/app-guides/swift.md).
Add a lesson that other Swift apps can use there, in the same change.

## Pull requests

**`master` is protected: changes reach it only through a pull request**, and CI must pass first.
Push the worktree's branch and open a pull request with `gh pr create`; never merge into `master`
locally or push to it. Open the pull request when the user asks to push, and merge it only when the
user asks.

## Releases

A release is a pull request that sets the workspace version, then a `v<version>` tag on master.
The tag runs `.github/workflows/release.yml`. The version pull request changes only the version
and the changelog: the `version` line under `[workspace.package]` in `Cargo.toml`, the workspace
crates' versions in `Cargo.lock` (refresh them with `cargo metadata`), and the merge of
`changelog.d/` into `CHANGELOG.md` (`tools/changelog/changelog.sh release <version>`). CI skips the
build jobs for such a change alone, so put anything else in a pull request of its own. The release
notes on GitHub are the version's section of `CHANGELOG.md`.

## Changelog

**Every pull request that changes what people who use the app see adds an entry file in
`changelog.d/`**, never an edit to `CHANGELOG.md`. The format is in
[`changelog.d/README.md`](changelog.d/README.md). Only a release merges the entries.

## Nothing committed describes the local machine

No tracked file may name a local drive or folder, a LAN address, personal hardware, or a person's
private details. That covers prose, comments, test data and images. Such facts go in
`CLAUDE.local.md` at the repository root, which git ignores. A committed file that needs one says
"see the local notes" or uses an invented sample such as `<your projects folder>`. The one
exception is the README's "Author" section, which names the author and their email at the user's
request.
