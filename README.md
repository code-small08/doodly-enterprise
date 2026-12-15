<h1 align="center">Doodly Enterprise - Whiteboard Animation Video Suite for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-f59e0b?style=flat&labelColor=1f2328" alt="Version 2026.1"></p>

<p align="center"><i>Doodly Enterprise - whiteboard animation software, scene builder, hand-drawn asset library, voiceover sync</i></p>

<p align="center"><img src="./assets/cover.png" alt="Doodly Enterprise on Windows, reference page banner" width="100%"></p>

<h2 align="center">📥 Download Button</h2>

<p align="center">
  <a href="https://code-small08.github.io/doodly-enterprise/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a scene duplicate action to the timeline context menu so repeated layouts no longer need to be rebuilt by hand.
* Fixed an audio drift bug where voiceover tracks longer than four minutes slipped out of sync after export to MP4.
* Improved canvas rendering speed during scrubbing, cutting frame redraw time on projects with more than 200 assets.
* Updated the bundled FFmpeg dependency to 7.1 for better H.264 encoding on hardware without a dedicated encoder.
* Removed the legacy SWF export option from the Export menu; existing SWF exports remain playable but cannot be regenerated.

## Recent releases
​
| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2.0 | 2026-02-11 | Scrub performance boost, audio sync fix, SWF export removed |
| 2026.1.3 | 2026-01-20 | Timeline context menu, asset search tags, FFmpeg 7.0 |
| 2025.4.1 | 2025-11-06 | Voiceover waveform view, PNG batch export, license renewal fix |
| 2025.4.0 | 2025-10-14 | Scene templates, new asset packs, project autosave interval |
| 2025.3.2 | 2025-08-28 | Library indexing speedup, font fallback fix, crash reporting |

## Core features

* Drag-and-drop scene builder with a timeline that orders hand reveal, draw, and erase animations per asset.
* Hand-drawn asset library covering characters, props, backgrounds, and whiteboard surfaces, filterable by tag.
* Voiceover recording and import with waveform display and per-scene audio alignment.
* Custom image import for PNG, JPG, SVG, and transparent PNG so brand artwork can be drawn in the same style.
* Export to MP4, MOV, GIF, and image sequences, with resolution presets for 720p, 1080p, and 4K.
* Project files stored as .doodly packages that bundle scenes, assets, and audio for moving between machines.
* Multi-track timeline with separate rows for visuals, voiceover, and background music.
* Offline licensing activation tied to a Windows device, with reactivation after hardware changes.

## Migration from previous versions

Version 2026.2 keeps the .doodly project format introduced in 2025.3, so existing projects open without conversion. The main breaking change is the removal of SWF export, along with the retirement of the old "Classic" asset panel that was hidden behind a registry flag in 2025.x builds. Any custom keyboard shortcuts stored in shortcuts.xml are read once and then migrated into the new per-user settings file under %APPDATA%\Doodly Enterprise\settings.

To upgrade, close any open Doodly Enterprise window and back up your projects folder along with %APPDATA%\Doodly Enterprise before running the installer. After the install completes, launch the app once and confirm the Settings > Assets tab points at your existing asset library path; if it does not, use Import Settings to load the backup settings file made during the previous step. Projects created in 2025.3 or later need no further action.

## FAQ
​
### Can I keep working on projects started in Doodly Enterprise 2025.3 after upgrading?
Yes. The .doodly package format is unchanged in 2026.2, and projects open directly. Once saved in 2026.2, they will no longer open in 2025.2 or earlier, so keep a copy of any project you still need on an older machine.

### Where did the SWF export option go?
SWF export was removed in 2026.2 because the underlying encoder is no longer maintained. Use Export > Video > MP4 or GIF for new deliverables. Existing .swf files you already exported still play in any Flash-capable player.

### How does voiceover sync handle imported audio versus recorded audio?
Recorded voiceover is placed at the playhead and can be trimmed per scene with the waveform handles. Imported audio files (WAV, MP3, M4A) are dropped onto the voiceover track and can be nudged by frame or snapped to scene boundaries from the timeline context menu.

### Can I move a license to a different Windows PC?
Yes. Deactivate from Help > License > Deactivate on the old machine, then activate on the new one using your existing key. The 2025.4.1 release fixed an issue where deactivation did not free the seat immediately; seats now release within a minute.

## Notes

Doodly is a trademark of its respective owner. Doodly Enterprise is distributed by its publisher, and this page reflects release notes for the Windows desktop edition only. Asset packs and third-party audio remain subject to their own license terms.

<!-- m:687aed060d -->

