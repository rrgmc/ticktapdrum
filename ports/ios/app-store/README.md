# TickTapDrum on the App Store

What the owner needs to create the app in App Store Connect: the texts and pictures of its page, and
suggested answers for its forms. These are drafts: nothing here has been sent to Apple. How to build
the app is in [`BUILDING.md`](../../../BUILDING.md).

## Texts

They are in [`listing/`](listing), one folder per language, each text in a file of its own.

| Field | File | Limit |
|---|---|---|
| Name | `name.txt` | 30 characters |
| Subtitle | `subtitle.txt` | 30 characters |
| Promotional text | `promotional-text.txt` | 170 characters |
| Description | `description.txt` | 4,000 characters |
| Keywords | `keywords.txt` | 100 bytes, so an accented letter counts as two |
| Notes for the reviewer | `listing/review-notes.txt`, in English only | 4,000 bytes |

To check the lengths after a change, from this folder:

```sh
python3 - <<'PY'
import pathlib
limits = {"name": 30, "subtitle": 30, "promotional-text": 170, "description": 4000,
          "keywords": 100, "review-notes": 4000}
in_bytes = {"keywords", "review-notes"}
for path in sorted(pathlib.Path("listing").rglob("*.txt")):
    text = path.read_text(encoding="utf-8").strip()
    length = len(text.encode()) if path.stem in in_bytes else len(text)
    print(path, length, "OK" if length <= limits[path.stem] else "TOO LONG")
PY
```

Rules the texts follow, from Apple's
[review guidelines](https://developer.apple.com/app-store/review/guidelines/):

- They describe the iOS app only. It has no file picker, so they do not offer to add a MIDI file or
  a SoundFont from the device.
- They name no other mobile platform, no other product and no price.
- They do not mention children. Apple keeps such words for the Kids Category.

## Pictures

| Device | Size | Folder |
|---|---|---|
| iPhone, 6.3 inches | 1206 × 2622 | `screenshots/<language>/iphone/` |
| iPad, 13 inches | 2752 × 2064 | `screenshots/<language>/ipad/` |

They show the real app in the simulators iPhone 17 and iPad Pro 13-inch (M5), with the ready-made
Funk beat plus a clap and a crash. [`tools/ios/drive.sh`](../../../tools/ios/drive.sh) taps through
the app and takes them. Set the clock first with
`xcrun simctl status_bar <device> override --time 9:41`. The simulator stores a landscape picture
sideways with a rotation mark, so turn its pixels before using it, for example with `ffmpeg`.

## App information

| Field | Value |
|---|---|
| Bundle ID | `io.github.rrgmc.ticktapdrum` |
| Main language | English (U.S.) |
| Category | Music |
| Price | Free |
| Website | <https://rrgmc.github.io/ticktapdrum/> |
| Support | <https://github.com/rrgmc/ticktapdrum/issues> |
| Privacy policy | <https://github.com/rrgmc/ticktapdrum/blob/master/docs/PRIVACY.md>, and [in Portuguese](https://github.com/rrgmc/ticktapdrum/blob/master/docs/PRIVACY.pt-BR.md) |

## Suggested answers

The owner gives these answers to Apple, and has to agree with each one.

| Form | Suggestion | Reason |
|---|---|---|
| App privacy | No data collected. | The app sends nothing about the person. See the data safety table in the [Google Play notes](../../android/play/README.md#data-safety); the iOS app makes no update check. |
| Age rating | No to every question. | The app has no such content, no contact between people and no browser of its own: links open in the system's browser. |
| Content rights | Yes, it has content of others, and the rights to use it. | The beats of the Groove MIDI Dataset (CC BY 4.0) are in the app, and it downloads ColomboGMGS2 (CC BY-SA 4.0, claimed in the file). The app and the description give both credits. |
| Encryption | Only the encryption within Apple's operating system. The owner confirms it, because the answer is a legal statement. | Every download on iOS uses the system's TLS. `tools/ios/build.sh` fails when the app would contain an encryption library of its own. The checksums (SHA-256) that check a download do not encrypt anything. [Apple asks for no documents](https://developer.apple.com/help/app-store-connect/reference/export-compliance-documentation-for-encryption/) in this case. Versions up to 1.10.0 had a library of their own, so do not submit those with this answer. |
| Sign-in for the reviewer | Not needed. | There are no accounts. |

The licenses of everything in the app are listed in the
[Google Play notes](../../android/play/README.md#licenses).
