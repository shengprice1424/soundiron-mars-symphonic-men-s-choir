<h1 align="center">Soundiron Mars Symphonic Men S Choir - Male Choir Library for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-4c9a2a?style=flat&labelColor=161b22" alt="Version 2026"></p>

<p align="center"><i>Soundiron Mars Symphonic Men S Choir - male choir library, vowel sections, phrase articulations, Kontakt instrument</i></p>

<p align="center"><img src="./assets/cover.png" alt="Soundiron Mars Symphonic Men S Choir on Windows, reference page banner" width="100%"></p>

<h2 align="center">Windows Setup Button</h2>

<p align="center">
  <a href="https://shengprice1424.github.io/soundiron-mars-symphonic-men-s-choir/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a phrase-builder panel that chains up to 16 vowel articulations into a single playable sequence with per-step syllable timing.
* Fixed a note-off bug in the Legato Vowel patch that left the sustain tail hanging when two notes overlapped within 30 ms.
* Improved sample streaming in the standalone player so full male choir stacks load 38% faster from an SSD on Windows 11.
* Removed the legacy 32-bit VST2 wrapper; the library now ships VST3 and AAX only.
* Updated the Kontakt dependency to 7.10.5, which fixes preset recall of the release-trigger knob across project reloads.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-11 | Phrase builder panel, faster sample streaming, VST2 wrapper removed |
| 2026.1 | 2026-01-08 | Legato tail fix, vowel morph smoothing, AAX preset recall fix |
| 2025.4 | 2025-10-22 | New Bass section layer, phrase timing grid, memory usage reduced |
| 2025.3 | 2025-07-30 | Release-trigger overhaul, NKI re-save bug fixed, UI scaling on 4K |
| 2025.2 | 2025-04-15 | Phrase articulation editor, stereo width control, Windows audio driver detection |

## Core features

* Layered male choir sections covering Bass, Baritone and Tenor voices with separate vowel articulations.
* Phrase-building articulation control for sequencing vowel changes inside a sustained note.
* Round-robin consonant attacks and releases for Latin and English phrase starts and endings.
* Legato and polyphonic sustain patches with adjustable portamento time and release-trigger length.
* Built-in convolution reverb with hall and chamber impulse slots plus direct wet/dry control.
* Stereo width and section pan controls for placing individual voice groups in the mix.
* Preset browser organized by vowel section, phrase type and articulation group.
* Standalone player mode alongside VST3 and AAX plug-in formats.

## Migration from previous versions

Version 2026.2 drops the 32-bit VST2 wrapper and moves preset storage from the per-user AppData folder to a shared library directory, so projects that recalled presets by old paths will need a rescan. Any DAW project authored on 2025.x that used the VST2 instance must be repointed to the VST3 plug-in before it loads correctly.

Before upgrading on Windows, open the standalone player, use File > Export Preset Bank to write your custom phrase presets to a .nkb file, then uninstall the 2025.x entry from Settings > Apps. Run the 2026.2 installer, launch the standalone player once, and use File > Import Preset Bank to restore the exported file. Reopen your DAW projects and swap each old instance for the VST3 version.

## FAQ

### Do my custom phrase articulations survive the 2026.2 update?

Yes, provided you export them first. The built-in Export Preset Bank command writes a .nkb file that the 2026.2 importer reads directly, including per-step syllable timing.
​
### Why does my DAW no longer list a VST2 version of the library?

The 32-bit VST2 wrapper was removed in 2026.2. Rescan your plug-in folders and insert the VST3 version; it exposes the same parameter set plus the new phrase-builder controls.

### Can I run the phrase builder without loading the full choir?

The phrase builder is available in every NKI patch, including the single-section Bass and Tenor patches, so it works with a partial voice load as well as the full ensemble.

### How much disk space does 2026.2 require compared to 2025.4?

The 2026.2 sample set is compressed more tightly and uses roughly 1.9 GB less disk space than 2025.4, while the shared preset directory adds only a few megabytes.

## Notes
​
Soundiron and Mars Symphonic Men S Choir are trademarks of Soundiron LLC. Kontakt is a trademark of Native Instruments GmbH. Version details and plug-in behavior may differ per host, so check the vendor release notes for your exact build.

<!-- m:bcf82f97a1 -->
