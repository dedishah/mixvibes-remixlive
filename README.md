<h1 align="center">Mixvibes Remixlive - Live Loop and Scene Triggering for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-4c9a2a?style=flat" alt="Release 2026"></p>

<p align="center"><i>Mixvibes Remixlive - live loop pads, tempo sync, scene launcher, effects rack</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Mixvibes Remixlive on Windows, reference page banner" width="100%"></p>

<h2 align="center">Setup and Launch</h2>

<p align="center">
  <a href="https://dedishah.github.io/mixvibes-remixlive/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added per-pad effect sends so reverb and delay amounts can differ between pads in the same scene.
* Fixed a tempo drift that appeared when switching between scenes with mismatched bar lengths while sync was enabled.
* Improved sample loading speed for WAV and AIFF files dragged in from the Windows file explorer by roughly 40 percent.
* Reworked the pad grid so that row labels and scene names stay readable at 125 percent display scaling.
* Removed the legacy MIDI map preset for the discontinued NanoKontrol2 template from the controller menu.

## Recent releases
​
| Version | Date | Highlights |
| --- | --- | --- |
| 2025.11.2 | 2025-11-18 | Per-pad effect sends, faster sample loading, grid scaling fix |
| 2025.10.0 | 2025-10-02 | Scene queue mode, MIDI learn rework, ASIO buffer fix |
| 2025.8.4 | 2025-08-21 | WAV export from pad preview, loop crossfade control |
| 2025.7.1 | 2025-07-09 | Controller autodetect, project folder recovery, crash fix |
| 2025.6.0 | 2025-06-03 | New scene launcher layout, stem track muting |
​
## Core features

* Trigger loops and one-shot samples from an 8x6 pad grid using mouse, touch, or MIDI controller.
* Lock any pad to the project tempo so loops stay in sync when the master BPM changes.
* Launch full scenes from the scene column to swap a set of pads at once.
* Apply per-pad pitch, volume, filter, and effect parameters from the pad inspector.
* Read WAV, AIFF, MP3, and OGG samples directly from project folders without conversion.
* Record pad performances and export the result as a WAV mixdown.
* Map MIDI controllers through the controller menu with autodetect for common devices.
* Save and reopen projects as self-contained folders with relative sample paths.

## Migration from previous versions

Projects saved in 2024.x or earlier are converted automatically on first open, but the old "global effects" section is dropped and its settings are not carried over. Pad effect settings that lived under a shared bus now live on the pad itself, so scenes that relied on a single shared reverb send will sound different until you rebalance the send amounts. MIDI maps using the old NanoKontrol2 template are no longer selectable.
​
Before upgrading, copy the whole `C:\Users\<name>\Documents\Remixlive` folder to a backup location, then open each project once in the new version and confirm the pad assignments. If you customized MIDI mappings, export them from the controller menu in the old version first, since the new version can import that file but cannot read the older in-place map store. Windows installs upgrade in place and keep your project list intact.

## FAQ

### Can I run Remixlive alongside a DAW on the same machine?

Yes, as long as the audio driver is shared. On Windows, use the WASAPI shared mode driver if your DAW holds the ASIO device exclusively, and expect a slightly higher output latency.

### How do I move a project to another Windows machine?

Copy the entire project folder rather than individual sample files. Remixlive stores paths relative to the folder root, so the project opens with all pad assignments intact as long as the folder keeps its internal structure.

### Why does a pad stop in sync after I change the master BPM?

Pads that are locked to tempo follow the master BPM, but one-shot pads have a fixed length and do not. Check the pad type in the inspector and switch one-shots to loop mode if you need them to follow tempo changes.

### Can a MIDI controller trigger scenes as well as pads?

Yes. Scene launch can be bound to any MIDI note or CC in the controller menu, separate from the pad mappings, so a scene row can live on its own bank of buttons.

## Notes

Mixvibes and Remixlive are trademarks of Mixvibes SAS. Windows is a trademark of Microsoft Corporation. Version numbers and dates listed here reflect the current release line; always confirm the build number shown in the application's about dialog before reporting an issue.

<!-- m:b608620631 -->
