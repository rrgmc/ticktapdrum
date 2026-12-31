# TickTapDrum on Google Play

What the owner needs to create the app in Play Console: the listing's texts and pictures, the
answers for its forms, and what to check first. How to build the bundle is in
[`BUILDING.md`](../../../BUILDING.md#build-a-bundle-for-google-play).

## To decide first

These are the owner's decisions. The rest of this page works with either answer.

1. **[Whether children are in the target audience](#target-audience).**
2. **[Whether the drum sounds' rights are clear enough](#the-drum-sounds).**
3. **[Whether to add the notices of the bundled fonts and libraries](#licences) before publishing.**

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

Suggested category: app, Music & Audio. The listing also needs a contact email address, which
Google Play shows to everyone.

## Forms

| Form | Answer | Reason |
|---|---|---|
| Privacy policy | <https://github.com/rrgmc/ticktapdrum/blob/master/docs/PRIVACY.md> | It covers every platform, in English and Portuguese. |
| App access | All functions are available without special access. | There are no accounts. Add a note for the reviewer: "On the first start, tap Download to get the drum sounds (227 MiB). The app plays nothing before that." |
| Ads | No ads. | The app has no advertising code. |
| Advertising ID | Not used. | The manifest does not ask for `AD_ID`, and the app has no Google or advertising library. |
| Content rating | Category: utility, or all other app types. Answer no to violence, sexual content, language, drugs, gambling, purchases, location sharing, and contact or content exchange between users. | The app has none of these. It is not a browser: its links open in the system's browser. The rating itself comes from the questionnaire, which only the owner can submit. |
| Target audience | The owner decides. See [below](#target-audience). | |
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

The app has pictures of the drums "for children who cannot read yet", as the main README says, and
nothing in it is unsuitable for a child. It is not made only for children. Google asks for the age
groups the app is designed for, and treats the groups under 13 as children.

**With a group under 13** (for example, every group):

- Google's [Families policy](https://support.google.com/googleplay/android-developer/answer/9893335)
  applies, and the laws on children's data, such as COPPA and the GDPR. The review looks at more.
- The code already meets the parts on data, advertising and permissions: it collects nothing, has no
  ads, no purchases, no identifiers, no location and no social function.
- These need a closer look first, because the policy also covers what the app links to:
  - "Add grooves from a link" and "Paste a drum tab" link to web pages of others: the Groove MIDI
    Dataset, Groove Monkee, Ultimate Guitar and Tabcrawler. The links open in the browser without
    asking an adult. The last two hold tabs of other people's songs. Taking the links out,
    or putting a question for an adult before them, would settle it. This is not built.
  - "Add grooves from a link" downloads a MIDI or zip file from any address.
- The listing may say that the pictures are for children. This sentence can then go into the full
  description:
  - English: `• Pictures of the drums let children who cannot read yet make beats too.`
  - Portuguese: `• Os desenhos das peças permitem que crianças que ainda não leem também criem batidas.`

**With 13 and over only:**

- The Families policy does not apply, and the links can stay as they are.
- The listing must not look aimed at children, or Google may refuse it or ask for the other answer.
  The texts here keep to that: they say "by a picture" and do not mention children.
- The README and the website still can say that the pictures help children, but a reviewer may read
  them. The description of the app should not contradict the form.
- Children may still use the app. The form is about whom it is designed for.

The answer can be changed later, with a new review.

## Licences

| Work | Where | Licence | Through Google Play? |
|---|---|---|---|
| TickTapDrum's code, icon, drum pictures and seven ready-made beats | in the app | MIT | Yes. |
| 359 beats from the Groove MIDI Dataset, by Google Magenta | in the app | CC BY 4.0 | Yes, with credit. The app shows the credit, the changes and links to the source and the licence, and the listing repeats the credit. |
| Phosphor Icons, Bold | in the app | MIT | Yes, with its notice. See the doubt below. |
| egui's fonts: Ubuntu Light, Hack, Noto Emoji, and a part of emoji-icon-font | in the app | Ubuntu Font Licence 1.0; MIT and Bitstream Vera; SIL Open Font License 1.1; MIT | Yes, with their notices. See the doubt below. |
| The Rust libraries in `Cargo.lock` | in the app | mostly MIT or Apache 2.0; not checked one by one | Yes for those two, with their notices. See the doubt below. |
| ColomboGMGS2 Vanilla 17.11, by W.D. Tharinda Perera: the drum sounds | **not in the app**; downloaded from a GitHub release of the author of TickTapDrum | CC BY-SA 4.0, claimed in the file | **Doubtful.** See below. |

**Doubt: missing notices.** The MIT, Apache, Ubuntu and SIL licences ask that their text goes with
each copy. The repository has the text for Phosphor, but the app has no page that shows any of
them, and neither the APK nor the bundle holds them. This is also so for the copies on GitHub. A
"Licences" page in the app would settle it.

### The drum sounds

The app does not hold any drum samples. It downloads ColomboGMGS2 when the person taps Download.
The file claims CC BY-SA 4.0, which allows copying with credit. But its own comments say:

- it is made from samples "of many different SoundFonts", and names Sound Canvas, Arachno, FluidR3,
  SGM, Musyng, OmegaGMGS2 and Orpheus;
- it asks people not to redistribute "anything from this sample list";
- its list of changes names the source of some sounds: "Starship (Actual sample from Roland SCVA)",
  a sound effect, and "Overhauled Jungle kit (Amen brother)", a drum kit.

So its author may not hold the rights to license all of it. Google Play does not allow an app that
infringes copyright or leads people to infringing content, and a complaint from an owner of the
samples can take the app down. See the
[intellectual property policy](https://support.google.com/googleplay/android-developer/answer/9888072).
Keeping the sounds outside the bundle lowers the risk, but does not
remove it, because the app offers the download itself. The ways forward:

- accept the risk, as the other versions of the app do;
- ask the author of the bank which drum samples are free;
- offer another bank whose rights are clear. The app already plays any `.sf2` file, but its list of
  kits is made for this one.

The names TR-808 and TR-909 appear in the app's kit list and are names of Roland products. The
listing and its screenshots leave them out.
