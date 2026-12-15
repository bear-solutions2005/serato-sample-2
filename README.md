<h1 align="center">Serato Sample 2 - Audio Slicing Plugin for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-6366f1?style=flat" alt="Release 2026"></p>

<p align="center"><i>Serato Sample 2 - sampler plugin, loop slicing, real-time pitch, VST3 on Windows</i></p>

<p align="center"><img src="./assets/cover.png" alt="Serato Sample 2 on Windows, reference page banner" width="100%"></p>

<h2 align="center">🧰 Quick Setup for Windows</h2>

<p align="center">
  <a href="https://bear-solutions2005.github.io/serato-sample-2/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## What's new in the latest release

* Added drift-free time stretching in the Pitch panel so loops stay locked to the project tempo after repeated slice edits.
* Fixed a crash when dragging a sliced region from the waveform to a pad while the transport was rolling.
* Improved the browser scan speed for large FLAC and WAV libraries by caching waveform peaks between sessions.
* Removed the standalone 32-bit shell in favor of the 64-bit VST3 build.
* Updated the bundled audio engine to an in-house resampler that cuts CPU load on 96 kHz sessions.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2.4.0 | 2026-02-11 | Drift-free time stretch, browser peak cache, 32-bit shell removed |
| 2.3.2 | 2025-11-19 | Pad copy and paste, waveform zoom to cursor, MP3 export fix |
| 2.3.1 | 2025-09-30 | Slice marker snapping fix, CPU spike on multi-pad chords |
| 2.3.0 | 2025-08-07 | New Pitch panel layout, AI slice detection, AAX support |
| 2.2.5 | 2025-05-22 | MIDI learn for pad banks, sample rate conversion fix |

## Core features

* Slices audio loops into up to 64 playable pads directly from the waveform view.
* Pitches individual pads in real time without changing the loop length or grid alignment.
* Detects slices automatically from transients, with manual marker editing on top.
* Loads WAV, AIFF, FLAC, MP3, and OGG through the built-in file browser.
* Syncs slice playback to host tempo and follows transport position in real time.
* Maps pads to MIDI controllers with per-pad drag-and-drop assignment.
* Exports the current pad layout and slice map as a project file for recall.

## Migration from previous versions

Version 2 replaces the older pad map format with a single project file that stores slices, pitch settings, and MIDI mappings together. Projects saved before 2.0 open in read-only mode until they are resaved, and the old per-pad XML files in the Documents folder are no longer read at startup. The 32-bit plugin shell is gone, so hosts that load it must switch to the VST3 build.

Before upgrading, back up the Serato Sample folder under Documents to keep your slice maps and MIDI assignments. After upgrading, open each older project once to trigger the import, confirm the pad layout, then save it to write the new format. Settings from the previous version carry over from the same folder, so no separate config import step is needed.

## FAQ

### Why do my older slice maps appear read-only after upgrading?

Projects created before 2.0 load with editing locked so the original XML data stays intact. Saving the project once converts it to the new format and unlocks every pad control.
​
### Can I keep using my existing MIDI controller mappings?

Mappings stored in the previous version are read from the Documents folder on first launch. Reassign any pads that pointed to the removed 32-bit shell, then save the project to persist them.

### Does the Pitch panel change the tempo of a sliced loop?

No. Pitch and stretch are handled separately, so raising a pad's pitch leaves the loop grid and host sync untouched.

### Why does the browser take longer the first time it scans my library?
​
Waveform peaks are written to a cache during the first scan. Later scans reuse that cache, so the delay only happens once per folder.

## Notes

Serato Sample is a trademark of Serato Audio Research. This page is an informational release listing and is not affiliated with or endorsed by Serato. Plugin formats and file support may vary by release.

<!-- m:12555397f4 -->
