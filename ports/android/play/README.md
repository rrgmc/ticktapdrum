# TickTapDrum on Google Play

What the owner needs to create the app in Play Console: the listing's texts and pictures, and
the answers for its forms. How to build the bundle is in
[`BUILDING.md`](../../../BUILDING.md#build-a-bundle-for-google-play).

## The bundle and its key

- Upload `ticktapdrum-<version>-android.aab` from the GitHub release. The release workflow builds
  it with the same library, version and key as the APK.
- **Use the existing signing key.** Google Play signs every app with a key that Google keeps. On
  the app signing page, choose to use an existing key, and give Google a copy of the release key
  the way the page explains. This is possible only until the first release to open testing or
  production. If Google makes a new key instead, copies from Google Play and from GitHub cannot
  update each other: changing the source needs an uninstall, which deletes the projects.
- The version code comes from the version: 1.2.3 is 10203. Google Play takes each code once, and a
  pre-release such as 1.2.3-rc.1 has the same code as 1.2.3. Upload only one of them.
- A copy that Google Play installed does not check GitHub for a newer version. See
  [`installer.rs`](../../../apps/dm-android/src/installer.rs).

## Listing

The texts are in [`listing/`](listing), one folder per language, each text in a file of its own.

| Field | File | Most characters |
|---|---|---|
| App name | `title.txt` | 30 |
| Short description | `short-description.txt` | 80 |
| Full description | `full-description.txt` | 4,000 |

To check the lengths after a change, from this folder:

```sh
python3 - <<'PY'
import pathlib
limits = {"title": 30, "short-description": 80, "full-description": 4000}
for path in sorted(pathlib.Path("listing").glob("*/*.txt")):
    length = len(path.read_text(encoding="utf-8").strip())
    print(path, length, "OK" if length <= limits[path.stem] else "TOO LONG")
PY
```

| Picture | File |
|---|---|
| App icon, 512 × 512 | `icon-512.png` |
| Feature graphic, 1024 × 500 | `feature-graphic.png` |
| Phone screenshots, 1080 × 1920 | `screenshots/en-US/` and `screenshots/pt-BR/` |

`cargo run -p dm-icons --release` writes the icon and the feature graphic from the drawings in
`docs/icon/`. The screenshots show the real app on the Android emulator, with its own ready-made
beats.

Category: app, Music & Audio. The contact email address is set in Play Console, and Google Play
shows it to everyone. The icon and the feature graphic have Google's label for pictures made with
AI. The screenshots do not, because they show the real app.

## Forms

These are the answers saved in Play Console.

| Form | Answer | Reason |
|---|---|---|
| Privacy policy | <https://github.com/rrgmc/ticktapdrum/blob/master/docs/PRIVACY.md> | It covers every platform, in English and Portuguese. |
| Sign in details (app access) | No part of the app is restricted. | There are no accounts. With this answer, the form has no field for a note to the reviewer. |
| Ads | No ads. | The app has no advertising code. |
| Advertising ID | Not used. | The manifest does not ask for `AD_ID`, and the app has no Google or advertising library. |
| Content rating | Category: all other app types. Yes to online content. No to violence, sexual content, language, drugs, age-restricted products, cash rewards, purchases, location sharing, and contact or content exchange between users. | The app downloads its drum sounds, which counts as online content. It has none of the rest. It is not a browser: its links open in the system's browser. The result is the lowest rating, such as PEGI 3. |
| Target audience | 13 and over. | See [below](#target-audience). |
| Data safety | No data collected, no data shared. | See [below](#data-safety). |
| Foreground service | None to declare. | The manifest has no service and no `FOREGROUND_SERVICE` permission. |
| Permission declarations | None to fill in. | The only permission is `INTERNET`, which needs no form. It serves the download of the drum sounds, links the person adds, and the update check of copies from outside Google Play. Files go through the system's file picker, which needs no permission. |
| Content from users | The app has no user-generated content in Google's sense. | What a person makes or adds stays on the device. The app has no server, no feed and no way to send anything to other people. Exported files go only where the person saves them. |
| News, government, financial features, health | No to all. | The app is a drum machine. |

### Data safety

Google counts data as collected when the app sends it off the device. TickTapDrum makes these
requests, and none carries data about the person:

| Request | When | What it sends |
|---|---|---|
| The drum sounds, from a release on GitHub | the person taps Download | `ticktapdrum/<version>` as the User-Agent |
| A groove, from an address the person gives | the person adds a link, or shares one to the app | the address and the same User-Agent |
| The update check, `update.json` on GitHub | once a day, never in a copy from Google Play | the same User-Agent |

Every server sees the IP address that a request comes from. The app does not read, use or keep it,
for location or anything else, so there is nothing to declare for it. The first and last requests
use HTTPS. A groove's link may be `http://`, as the person gave it.

The form's other questions, on encryption and on deleting data, appear only when data is collected.

### Target audience

**13 and over:** choose the groups 13-15, 16-17, and 18 and over. Google's
[Families policy](https://support.google.com/googleplay/android-developer/answer/9893335) then does
not apply. The listing must not look aimed at children, so its texts say "by a picture" and do not
mention children.

Before adding a group under 13, change what that policy covers beyond the app itself: the links
under "Add grooves from a link" and "Paste a drum tab" open web pages of others without asking an
adult, and "Add grooves from a link" downloads a file from any address.

## Licenses

| Work | Where | License | Through Google Play? |
|---|---|---|---|
| TickTapDrum's code, icon, drum pictures and seven ready-made beats | in the app | MIT | Yes. |
| 359 beats from the Groove MIDI Dataset, by Google Magenta | in the app | CC BY 4.0 | Yes, with credit. The app shows the credit, the changes and links to the source and the license, and the listing repeats the credit. |
| Phosphor Icons, Bold | in the app | MIT | Yes, with its notice. |
| egui's fonts: Ubuntu Light, Hack, Noto Emoji, and a part of emoji-icon-font | in the app | Ubuntu Font Licence 1.0; MIT and Bitstream Vera; SIL Open Font License 1.1; MIT | Yes, with their notices. |
| The Rust libraries in `Cargo.lock` | in the app | mostly MIT or Apache 2.0 | Yes, with their notices. |
| ColomboGMGS2 Vanilla 17.11, by W.D. Tharinda Perera: the drum sounds | **not in the app**; downloaded from a GitHub release of the author of TickTapDrum | CC BY-SA 4.0, claimed in the file | Yes, with credit. See below. |

The app shows these licenses under **☰ > Settings > Licenses**. `task licenses` collects the texts.

### The drum sounds

The app holds no drum samples. When the person taps Download, it gets ColomboGMGS2 from a release on
GitHub. The file names its author and its license, CC BY-SA 4.0. The app and the listing give that
credit.

The names TR-808 and TR-909 appear in the app's kit list and are names of Roland products. The
listing and its screenshots leave them out.
