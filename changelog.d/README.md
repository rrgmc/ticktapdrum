# Changelog fragments

Every change that people who use the app would notice adds one file here, never an edit to
[`CHANGELOG.md`](../CHANGELOG.md). A release merges the fragments into `CHANGELOG.md` and deletes
them. Separate files keep two pull requests from editing the same lines, so they do not conflict.

- Name: `<branch or topic>.<type>.md`, where `type` is one of `added`, `changed`, `deprecated`,
  `removed`, `fixed`, `security` (the [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
  sections). A change of two types gets two files, such as `pattern-rename.added.md` and
  `pattern-rename.fixed.md`.
- Content: one or more bullets, written for people who use the app, with no heading:
  `- Rename in the pattern pop-up, to choose a pattern's letter.`
- A change that people who use the app would not notice (CI, tooling, a refactor, a test) adds no
  fragment. CI never fails for a missing fragment.

To see how the fragments will read once merged:

```sh
tools/changelog/changelog.sh preview
```

## At a release

The version pull request runs:

```sh
tools/changelog/changelog.sh release 1.2.0
```

This adds a `## [1.2.0] - <today>` section to `CHANGELOG.md`, with one `### <Type>` heading per
type in Keep a Changelog's order, updates its comparison links, and deletes the fragments. The
release workflow uses that section as the GitHub release notes.

A pre-release, such as `1.2.0-rc.1`, is usually tagged without merging. Its release notes are then
the fragments as they stand on the tagged commit.
