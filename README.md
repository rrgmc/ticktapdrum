# <img src="apps/dm-desktop/assets/icon-256.png" alt="" height="40" align="top"> TickTapDrum

TickTapDrum makes drum beats. You need no music knowledge: tap a box in the grid, and a drum plays
at that moment. It runs on Windows, macOS, Linux, Android, iPhone and iPad.

**[Try the grid in your browser](https://rrgmc.github.io/ticktapdrum/)** on the website.

<p>
  <img src="docs/images/desktop.png" alt="TickTapDrum on Windows, with the Rock beat in the grid" height="360">
  <img src="docs/images/android.png" alt="TickTapDrum on an Android phone, with the Rock beat in the grid" height="360">
</p>

![TickTapDrum on an iPad, with the Rock beat in the grid](docs/images/ipad.png)

## What it does

- **A grid of steps.** Each row is a drum, such as kick, snare or hi-hat. Each box is a moment in
  time. Tap a box to turn it on or off, or drag to paint several.
- **Beats to start from.** Rock, Pop, Hip-hop, Funk, Bossa nova, House and Reggae, each with a
  fitting tempo and usually a fill. Also 359 beats and fills played by real drummers, in 24 styles.
- **Grooves from files and links.** Add drum grooves from MIDI files or zip packs, from a link,
  or shared from another app on Android. Paste a few bars of a drum tab.
- **Patterns and songs.** A pattern is a loop of one or more bars. A song plays patterns in order,
  such as A A B A.
- **Kits.** Choose a drum kit, such as Standard, Room, TR-808, TR-909, Jazz or Brush, from 63 kits.
- **Your own sound.** Set the tempo and swing. Each row has its own volume, mute and solo. Steps can
  be loud or soft. **☰ > Settings > Volume** sets how loud the whole app plays.
- **Undo and redo** for every change. The app saves your project as you work, so nothing is lost
  if it closes.
- **Export** a MIDI file for other music software, or a WAV file to listen to anywhere.
- **MIDI out** on desktops and iOS: play the beat through a MIDI device or other music software.
- **Pictures for the drums**, for children who cannot read yet.
- **English and Brazilian Portuguese.** The app follows the system's language, or you can choose
  one in the ☰ menu.

## Install

Download the file for your system from the
[releases page](https://github.com/rrgmc/ticktapdrum/releases).

| System | File | How to install |
|---|---|---|
| Windows (x64) | `ticktapdrum-<version>-windows-x64-setup.exe` | Run it. It installs for your user only, so it needs no administrator rights. |
| Windows (x64) | `ticktapdrum-<version>-windows-x64.zip` | Unpack it and run `TickTapDrum.exe`. Nothing is installed. |
| macOS (Apple silicon) | `ticktapdrum-<version>-macos-arm64.dmg` | Open it and drag TickTapDrum to Applications. |
| Linux (x86_64) | `ticktapdrum_<version>_amd64.deb` | `sudo apt install ./ticktapdrum_<version>_amd64.deb` on Debian, or Ubuntu 22.04 and later. |
| Linux (x86_64) | `ticktapdrum-<version>-linux-x86_64.tar.gz` | Unpack it and run `ticktapdrum`. |
| Android | `ticktapdrum-<version>-android.apk` | Open it on the phone and allow installing apps from that source. |
| iPhone and iPad | `ticktapdrum-<version>-ios.ipa` | The file is not signed. A sideloading tool such as [Sideloadly](https://sideloadly.io) or [Impactor](https://github.com/khcrysalis/impactor) signs it with your Apple ID and installs it, from Windows or macOS. |

A release also holds `ticktapdrum-<version>-android.aab`. It is the form Google Play takes, and does
not install on a phone.

The first time you start it, your system may warn you about an unknown app:

- **Windows** says "Windows protected your PC". Choose **More info**, then **Run anyway**.
- **macOS** may refuse to open the app. Open it once, then go to **System Settings > Privacy &
  Security** and choose **Open Anyway**.

## The first start

TickTapDrum plays its drums from an instrument bank, ColomboGMGS2. The bank is a 227 MiB
download, so it is not inside the app. On the first start the app offers to download it, and keeps
it on your device. Its licence is CC-BY-SA 4.0. You can also load your own SoundFont (`.sf2`)
instead.

## New versions

Once a day the app looks for a newer version, and when one is out it says so, with a button that
opens the download for your system in the browser. It never downloads or installs anything by
itself. "Skip this version" stays quiet about that one version. In the ☰ menu's Settings, "Check
for updates" turns the daily look off, and "Check for updates now" looks at once. The iOS app does
not check, and neither does a copy from Google Play, which Google Play updates.

## Your projects

Save a project under a name from the ☰ menu. The app also saves the open project by itself a
second after each change, and reopens it the next time you start it. Projects are `.drums` files.
On a desktop, and on Android, you can also open and save them anywhere through the system's file
dialogs.

The app keeps the bank, your projects and the autosave in its data folder:

| System | Data folder |
|---|---|
| Windows | `%LOCALAPPDATA%\ticktapdrum` |
| macOS | `~/Library/Application Support/ticktapdrum` |
| Linux | `$XDG_DATA_HOME/ticktapdrum`, by default `~/.local/share/ticktapdrum` |
| Android and iOS | Inside the app. Uninstalling the app deletes it. |

On iPhone and iPad, exported files appear in the Files app, under **On My iPhone > TickTapDrum**.

The app collects no data. The [privacy policy](docs/PRIVACY.md) says what it stores and when it
uses the network.

## MIDI out

Choose a device or program under **☰ > Settings > MIDI output**. The app's own sound goes quiet,
and the beat plays on the device instead. Choose **None** to hear the app again.

While a device is chosen, **Play** shows a small keyboard in its corner. The keyboard is struck
through while the device is not connected; the app then plays the beat itself until it returns.

The **Volume** slider under the list sets how loud the device plays every drum. Each drum's own
volume still applies on top of it. A few devices ignore this setting; use the device's own volume
there.

A device connected by cable shows in the list by itself. A Bluetooth MIDI device must first be
connected through the system:

- **macOS:** open **Audio MIDI Setup**, choose **Window > Show MIDI Studio**, click the Bluetooth
  button, and connect the device.
- **Windows 11:** Windows does not connect Bluetooth MIDI devices by itself yet. Install the
  **Tools** and **Transports** downloads from Microsoft's
  [Windows MIDI Services releases](https://github.com/microsoft/MIDI/releases). They are a
  preview, and need Windows 11 version 25H2 or later. Then open **Windows MIDI Bluetooth Setup**
  and click **Connect** next to your device.

A Bluetooth MIDI device can talk to only one phone or computer at a time. If it does not appear,
disconnect it from your phone or tablet first.

## Related apps

- [KaraokeMachine](https://github.com/rrgmc/karaokemachine): a karaoke machine for the television,
  with any phone on the network as its remote.
- [PianoMachine](https://github.com/rrgmc/pianomachine): learn to play songs from MIDI and KAR files,
  on any instrument.

## Author

Rangel Reale ([realerangel@gmail.com](mailto:realerangel@gmail.com))

## Licence

TickTapDrum is released under the [MIT licence](LICENSE). The instrument bank it downloads has
its own licence, CC-BY-SA 4.0.

The beats by real drummers come from the
[Groove MIDI Dataset](https://magenta.tensorflow.org/datasets/groove) by Google Magenta (Gillick,
Roberts, Engel, Eck and Bamman, 2019), licensed under
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The app keeps some of its beats, whole
takes of up to 16 bars, moved onto a 16-step grid; see
[`crates/dm-ui/assets/MAGENTA-CREDITS.txt`](crates/dm-ui/assets/MAGENTA-CREDITS.txt).

## Build it yourself

[`BUILDING.md`](BUILDING.md) explains how to build and run the app from source. The design and
its history are in [`docs/DESIGN.md`](docs/DESIGN.md).
