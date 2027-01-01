# Building TickTapDrum

This file is for developers. To install and use the app, see [`README.md`](README.md).

The common commands are also tasks for [Task](https://taskfile.dev) (`winget install Task.Task`,
`brew install go-task`). `task` lists them; `task run`, `task check` and `task android` are the
usual three. Task is optional: every task forwards to a command shown below.

## Desktop

```sh
cargo run -p dm-desktop
```

On the first start the app offers to download its instrument bank. It keeps the bank, the saved
projects and the autosave in its data folder, which [`README.md`](README.md) lists for each
system.

### macOS

Install the Xcode command line tools (`xcode-select --install`), Rust through rustup, and
optionally Task (`brew install go-task`). Then `task run`, or the cargo command above.

The macOS build has been checked on Apple silicon: installing the bank, playing a preset, saving,
the autosave, and opening and saving files through the system dialogs. See "Interface" in
[`docs/DESIGN.md`](docs/DESIGN.md) for what was found.

Four environment variables help during development:

| Variable | Effect |
|---|---|
| `DM_DATA_DIR` | Uses this folder for the bank instead of the normal data folder. |
| `DM_SF2` | Plays this `.sf2` file directly and skips the bank. |
| `DM_BANK_ZIP` | Installs the bank from this local copy of its archive instead of downloading it. The copy must match the pinned digest. |
| `TICKTAPDRUM_UPDATE_URL` | Reads the update check's `update.json` from this address instead of the latest release, such as a `file:///` URL to a hand-written one with a higher version, to see the "new version" dialog. |

MIDI out (the "MIDI output" setting) is the Cargo feature `midi`, on by default in the desktop
and iOS apps and off on Android. `cargo run -p dm-desktop --no-default-features` builds without
it; the setting is then not offered, and neither `dm-midi` nor midir is built. To try MIDI out
without the interface, `cargo run --release -p dm-midi --example ports` lists the outputs, and
`DM_SF2=<bank.sf2> cargo run --release -p dm-midi --example engine -- "<output name>"` plays a
beat through the engine to that output and reports the timing.

To install the bank into a folder without starting the app:

```sh
cargo run --release -p dm-bank --example install -- <folder>
```

### Icons

The icon drawings are in `docs/icon/`. After changing one, run `cargo run -p dm-icons --release`
and commit the files it writes: the iOS app icon, the desktop icons in `apps/dm-desktop/assets/`,
the Android launcher icon layers in `ports/android/app/src/main/res/`, Google Play's icon and
feature graphic in `ports/android/play/`, and `docs/icon.png`, the repository's own icon for tools
that list repositories. It runs on any system and needs no image tools.

### Checks

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

The audio tests need a SoundFont. Set `DM_TEST_SF2` to any `.sf2` file; without it they are
skipped.

## Android

The Android app is a Rust library inside a small Android package. Cargo builds the library.
Gradle wraps it in an APK. The package has one small Java class, `MainActivity`, which extends
Android's built-in `NativeActivity`. `NativeActivity` loads the library and runs it, and
`MainActivity` only adds what it cannot do: opening the system's file picker and passing the
chosen file back to Rust.

### What you need

- **Android SDK.** Install it with Android Studio or the command-line tools. You need an SDK
  platform for API 36, the build tools and the platform tools (which contain `adb`).
- **Android NDK.** Install it from the SDK manager. Any recent version works.
- **JDK 17 or 21** for Gradle. Set `JAVA_HOME` to it. Newer JDKs can make Gradle fail.
- **Rust Android targets.** Run this from inside the repository, so the targets join the Rust
  version the repository pins:

  ```sh
  rustup target add aarch64-linux-android x86_64-linux-android
  ```

- **cargo-ndk**, which runs cargo with the NDK's compilers:

  ```sh
  cargo install cargo-ndk
  ```

- **Bash.** On Windows, use Git Bash.

The scripts look for the SDK in `ANDROID_HOME`, then `ANDROID_SDK_ROOT`. If neither is set, they
look where Android Studio installs it:

| System  | Default SDK folder                |
|---------|-----------------------------------|
| Windows | `%LOCALAPPDATA%\Android\Sdk`      |
| macOS   | `~/Library/Android/sdk`           |
| Linux   | `~/Android/Sdk`                   |

They take the NDK from `ANDROID_NDK_HOME`. If it is not set, they use the newest version in the
SDK's `ndk` folder.

### Build the APK

```sh
tools/android/build.sh
```

This builds the library for 64-bit ARM phones (`arm64-v8a`) and for the 64-bit emulator
(`x86_64`). Then it builds the APK. The APK is at
`ports/android/app/build/outputs/apk/debug/app-debug.apk`.

The library is a debug build by default. Add `--release` for an optimised library. The APK is
signed with the debug key either way.

### Install and run it

Start an emulator or connect a phone with USB debugging turned on. Then run:

```sh
tools/android/run.sh
```

This installs the APK, starts the app and shows its log. Press Ctrl+C to stop the log. The app
keeps running. If more than one device is connected, set `ANDROID_SERIAL` to the one you want.
`adb devices` lists them.

Every computer has its own debug key. Android refuses to update an app signed with a different
key, so an APK from another computer, or a release APK, installs only after the old app is
uninstalled. Uninstalling deletes the app's data, including the bank.

### Build a release APK

```sh
tools/android/build.sh --apk-release
```

This builds the optimised library and `ports/android/app/build/outputs/apk/release/app-release.apk`.
`run.sh` installs only the debug APK; install this one with `adb install`.

Without a signing key the release APK is signed with the debug key. To sign it with your own key,
create `ports/android/keystore.properties`. Git ignores this file. A relative `storeFile` is
relative to `ports/android`; a blank `keyPassword` uses the store password.

```properties
storeFile=release.jks
storePassword=...
keyAlias=...
keyPassword=...
```

Or set `DM_KEYSTORE_FILE`, `DM_KEYSTORE_PASSWORD`, `DM_KEY_ALIAS` and `DM_KEY_PASSWORD`, which win
over the file. `DM_VERSION_NAME` and `DM_VERSION_CODE` set the version; they default to `0.1.0`
and `1`.

### Build a bundle for Google Play

Google Play takes an Android App Bundle (`.aab`), not an APK. This builds one at
`ports/android/app/build/outputs/bundle/release/app-release.aab`, with the same library, version
and signing key as the release APK:

```sh
tools/android/build.sh --bundle
```

A bundle does not install on a device by itself. To test one, let
[bundletool](https://github.com/google/bundletool/releases), a single jar, make and install the
APKs that Play would make from it. It needs `adb` on the `PATH`, and signs the APKs with the debug
key unless `--ks` names another:

```sh
java -jar bundletool-all.jar build-apks --bundle app-release.aab --output app.apks --connected-device
java -jar bundletool-all.jar install-apks --apks app.apks
```

Google Play updates the copies it installs, and its rules do not let them update in another way.
So the app leaves out its update check when Google Play installed it
([`installer.rs`](apps/dm-android/src/installer.rs)). To see it, install an APK as Play would, with
`adb install -i com.android.vending <apk>`: **☰ > Settings** then has no "Check for updates".

The store listing, the answers for Play Console's forms and what to check before the first upload
are in [`ports/android/play/README.md`](ports/android/play/README.md).

## iOS

The iOS app is a Rust static library inside a small Xcode project. Cargo builds the library
(`apps/dm-ios`) for devices and for the simulator, and packs both into an xcframework. XcodeGen
writes the Xcode project from `ports/ios/project.yml`; the project and its `Info.plist` are
generated and git-ignored, so edit `project.yml`, never the project in Xcode. A short `main.m`
sets up the audio session, finds the app's folders and calls the library.

**macOS only**, and it needs the full Xcode from the App Store, not only the command line tools.

### What you need

- **Xcode 27**, which CI and the releases use too, with the iOS platform installed. If the platform
  is missing:

  ```sh
  xcodebuild -downloadPlatform iOS
  ```

  The scripts use Xcode even when `xcode-select` points at the command line tools: they set
  `DEVELOPER_DIR` to `/Applications/Xcode.app/Contents/Developer` if `xcodebuild` cannot run.
  Set `DEVELOPER_DIR` yourself for an Xcode installed elsewhere.

- **Rust iOS targets.** Run this from inside the repository, so the targets join the Rust version
  the repository pins in `rust-toolchain.toml`:

  ```sh
  rustup target add aarch64-apple-ios aarch64-apple-ios-sim
  ```

  `aarch64-apple-ios` is for real devices; `aarch64-apple-ios-sim` is for the simulator on Apple
  silicon Macs. There is no Intel simulator build.

- **XcodeGen**, which writes the Xcode project from a `project.yml` file:

  ```sh
  brew install xcodegen
  ```

- **Task**, optionally: `brew install go-task`.

### Build the app

```sh
tools/ios/build.sh            # or: task build:ios
```

This builds the library for both targets, generates the project and builds the app twice: for the
simulator, and for devices. The device app is signed when `DM_IOS_TEAM` is set (see "Signing");
without it, it is built unsigned, which still checks that it compiles and links. Add `--release`
for an optimised library. xcodebuild's full output goes to `ports/ios/build/xcodebuild-*.log`;
the script shows only the errors.

### Run it on a simulator

```sh
tools/ios/run.sh              # or: task run:ios
```

This boots the simulator, installs the app and starts it with its log on screen. Ctrl+C stops the
app. `DM_IOS_SIM` names the simulator, `iPhone 17` unless set; `xcrun simctl list devices
available` lists them. For an iPad, for example:

```sh
DM_IOS_SIM="iPad Air 11-inch (M4)" tools/ios/run.sh
```

### Run it on an iPhone or iPad

Set `DM_IOS_TEAM`, build, connect the device with developer mode on, and run:

```sh
tools/ios/run.sh --device     # or: task run:ios DEVICE=1
```

`DM_IOS_DEVICE` names the device when more than one is connected; `xcrun devicectl list devices`
lists them. A new development build may need the network on its first start, to verify its
certificate. You can also open `ports/ios/TickTapDrum.xcodeproj` in Xcode after a build and press
Run, provided the project was generated with `DM_IOS_TEAM` set.

The App Store page's texts, pictures and suggested answers for Apple's forms are in
[`ports/ios/app-store/README.md`](ports/ios/app-store/README.md).

### Drive it without touching the screen

`tools/ios/drive.sh` taps, rotates, presses Home and takes screenshots through a UI test, with
no window on the Mac. The app draws everything itself, so taps go by position, from 0 to 1
across the window:

```sh
tools/ios/drive.sh 'launch; wait 4; shot start; tap 0.5 0.39; wait 30; shot after'
```

The screenshots land in `ports/ios/build/shots`. `--sim NAME` picks a simulator, `--device
NAME` a connected device (signed with `DM_IOS_TEAM`), and `tools/ios/drive.sh --help` lists the
steps. On an iPadOS 17 device the UI test lost its connection to the device's test service, so
it is reliable on simulators only for now.

### Signing

The simulator needs no signing. A real iPhone or iPad needs your Apple development team ID.
**Keep it in `CLAUDE.local.md`, not in a committed file**, and pass it to the build through the
`DM_IOS_TEAM` environment variable. `project.yml` reads it from there.

### Package a release

```sh
tools/ios/package.sh 0.2.0
```

This builds a release and writes two files into `dist/`: `ticktapdrum-<v>-ios.ipa`, the device
app, and `ticktapdrum-<v>-ios-simulator.zip`, the simulator app for Apple silicon Macs. The
version sets the app's version and its build number (`1.2.3` gives `10203`). The device app is
unsigned unless `DM_IOS_TEAM` is set, and iOS installs no unsigned app: a sideloading tool must
sign it first.

### Install an IPA on a device

An IPA (iOS app archive) is a zip file with the app in a `Payload` folder. A device installs it
only when two things are true:

- the app is signed with a development certificate from your team;
- the app holds a provisioning profile that lists the device. A provisioning profile is a file
  from Apple that ties the app, your certificate and your devices together.

All the steps below run on a Mac with Xcode. Connect the device by USB, unlock it, and turn on
developer mode (Settings > Privacy & Security > Developer Mode). Find the device's identifier
with `xcrun devicectl list devices`.

**An IPA built with `DM_IOS_TEAM` set** is already signed. Unpack it and install the app:

```sh
mkdir -p /tmp/ttd && cd /tmp/ttd
ditto -x -k ticktapdrum-<v>-ios.ipa .
xcrun devicectl device install app --device <device id> Payload/TickTapDrum.app
```

It installs only on devices registered to that team when it was built.

**The IPA from GitHub Releases** is unsigned. The simplest way to install it is a sideloading
tool such as [Sideloadly](https://sideloadly.io) or
[Impactor](https://github.com/khcrysalis/impactor). Both run on Windows and macOS, and Impactor
on Linux too. You give them the IPA and your Apple ID; they make the certificate and the
provisioning profile, register the device, sign the app and install it. On Windows both need
iTunes from Apple's website, not from the Microsoft Store. With a free Apple ID the app stops
working after 7 days; with a paid developer account it lasts much longer.

To sign it by hand on a Mac instead, with your own team:

1. Get a provisioning profile. The simplest way is to run `tools/ios/build.sh` once with
   `DM_IOS_TEAM` set and the device connected: Xcode registers the device and makes a profile
   for `io.github.rrgmc.ticktapdrum`. Xcode 16 and newer keep profiles in
   `~/Library/Developer/Xcode/UserData/Provisioning Profiles`; older versions keep them in
   `~/Library/MobileDevice/Provisioning Profiles`. To find the right one, print each profile's
   app identifier; it must end in `.io.github.rrgmc.ticktapdrum` or in `.*`:

   ```sh
   for p in ~/Library/Developer/Xcode/UserData/Provisioning\ Profiles/*.mobileprovision; do
       echo "$p: $(security cms -D -i "$p" | plutil -extract Entitlements.application-identifier raw -)"
   done
   ```

2. Find your signing identity, a name such as `Apple Development: Name (ABCDE12345)`:

   ```sh
   security find-identity -v -p codesigning
   ```

3. Unpack the IPA, put the profile in the app, take the entitlements from the profile, and sign.
   The app embeds no frameworks, so signing the app itself is enough:

   ```sh
   mkdir -p /tmp/ttd && cd /tmp/ttd
   ditto -x -k ticktapdrum-<v>-ios.ipa .
   cp <profile>.mobileprovision Payload/TickTapDrum.app/embedded.mobileprovision
   security cms -D -i <profile>.mobileprovision > profile.plist
   plutil -extract Entitlements xml1 -o entitlements.plist profile.plist
   codesign --force --sign "<identity>" --entitlements entitlements.plist Payload/TickTapDrum.app
   codesign --verify --verbose Payload/TickTapDrum.app
   ```

4. Install it:

   ```sh
   xcrun devicectl device install app --device <device id> Payload/TickTapDrum.app
   ```

An app with the same bundle identifier but a different signature must be uninstalled from the
device first. On its first start, a development app may need the network to verify its
certificate.

## The website

<https://rrgmc.github.io/ticktapdrum/> is the plain HTML, CSS and JavaScript in `site/`, with no
framework. `task site` runs `tools/site/build.sh`, which puts it together in `target/site` with the
screenshots and icons it shares with the README and the app; open `index.html` there to see it.

`.github/workflows/pages.yml` publishes it when one of those files changes on `master`. A release
needs no change to the page, since it asks GitHub for the newest version's files. The page repeats
some facts from the README (the numbers of kits and beats, the install notes) and the first pattern
of the app's preset beats, so change those in both places.

## Continuous integration and releases

Two GitHub Actions workflows live in `.github/workflows`.

**`ci.yml`** runs on every push to `master` and every pull request. It checks the format and
runs clippy on Linux, runs the tests on Linux, Windows and macOS, and builds the Android and iOS
apps in debug. A change to documentation only skips the build jobs. `master` is protected:
changes reach it only through a pull request, and its last job, "CI result", must pass. That job
fails if any other job failed and passes when they passed or were skipped.

CI is tiered to save runner time. A pull request runs the Linux checks and the Android build, and
adds Windows, macOS or iOS only when code of that system's own changed. Pushes to `master`,
release tags, and changes to the toolchain, the lockfile or the workflows run everything. So
does a pull request with the label `ci:full`: add it when a change inside shared code could
break one system and not another. A break the quick tier misses shows on `master`; fix it first.

Code that only one system compiles lives in files of its own, so `ci.yml` can tell which system
a change affects: `apps/dm-desktop/src/platform/`, `crates/dm-audio/src/aaudio.rs`,
`crates/dm-midi/src/sender_android.rs` and `crates/dm-midi/src/sender/virtual_*.rs`,
`crates/dm-ui/src/files/dialog_*.rs`, `crates/dm-groove/src/tls/ios.rs`,
`crates/dm-ui/src/updates/ios.rs`, and the `dm-android` and `dm-ios` crates. Add a new such file to
the platform lists in `ci.yml`'s "changes" job.

The Actions variable `CI_PAUSED`, set to `on` for the repository or its organization, pauses CI and
the website's publishing. "CI result" is then skipped, which GitHub counts as passed, so nothing
tests a pull request: run every check locally first. Release tags and runs started by hand work as
always.

**`release.yml`** runs when a version tag is pushed. It runs the whole of `ci.yml` on the tag,
then builds every package and publishes them,
with a `SHA256SUMS.txt` and an `update.json`, as a GitHub release named after the tag:

| System | Files |
|---|---|
| Windows (x64) | an installer and a zip |
| macOS (Apple silicon) | a disk image and a zip |
| Linux (x86_64) | a Debian package and a tarball |
| Android | `ticktapdrum-<v>-android.apk`, signed with the release key |
| iOS | an unsigned IPA and a simulator app |

To release:

1. Set `version` under `[workspace.package]` in `Cargo.toml` to the new version. The workflow
   stops if the tag and this version differ.
2. Merge the changelog entries into `CHANGELOG.md`:

   ```sh
   tools/changelog/changelog.sh release 0.2.0
   ```

   The release notes on GitHub are this version's section of `CHANGELOG.md`. How entries are
   written is in [`changelog.d/README.md`](changelog.d/README.md).
3. Commit both, and merge them through a pull request. CI skips the build jobs for a change to the
   version and the changelog alone.
4. Tag the merged commit and push the tag:

   ```sh
   git tag v0.2.0
   git push origin v0.2.0
   ```

A tag with a suffix, such as `v0.2.0-rc.1`, becomes a pre-release.

`update.json` tells the desktop and Android apps that a newer version is out (`crates/dm-ui/src/updates.rs`,
on the `update-check` crate of personal-ai-shared). The apps read the latest release's copy, which
GitHub serves at `releases/latest/download/update.json`, so a pre-release is never offered. It
links one download per system: the Windows installer, the macOS disk image, the Linux tarball, the
Android APK and the unsigned iOS IPA. The iOS app does not check for updates; its entry is for
programs that install a release on a connected device, such as rrapps. Renaming one of those files
means changing its pattern in the "Update manifest" step of `release.yml`, which fails the release
when a pattern matches nothing.

The release needs the Android signing key in the repository's secrets (Settings > Secrets and
variables > Actions): `ANDROID_KEYSTORE_BASE64` (the keystore file in base64),
`ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS` and, if it differs from the keystore password,
`ANDROID_KEY_PASSWORD`. Without them the Android job fails and nothing is published. The macOS
signing and notarization secrets are optional; see
[`apps/dm-desktop/packaging/README.md`](apps/dm-desktop/packaging/README.md), which also explains
how to build each desktop package locally and what each system asks on the first start.

While the repository is private, the runners use the account's Actions minutes. macOS minutes count
ten times and Windows minutes twice.
