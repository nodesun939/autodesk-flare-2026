<h1 align="center">Autodesk Flare 2026 - Node-Based VFX Compositing for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-166534?style=flat&labelColor=555" alt="Release 2026"></p>

<p align="center"><i>Autodesk Flare 2026 - VFX compositing, node graph, batch rendering, grade tools</i></p>

<p align="center"><img src="./assets/cover.png" alt="Autodesk Flare 2026 on Windows, reference page banner" width="100%"></p>

<h2 align="center">🖱️ Install Guide for Windows 10/11</h2>

<p align="center">
  <a href="https://nodesun939.github.io/autodesk-flare-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## What's new in the latest release

* Added a GPU-accelerated viewer path that cuts playback latency on 4K EXR sequences by roughly 30 percent on supported NVIDIA cards.
* Fixed a crash in the Batch Render dialog when a render target pointed to a network share that dropped mid-queue.
* Improved node graph search so partial matches on node names and comments surface in the Graph Search box without a full graph scan.
* Removed the legacy LUT export option from the Color Management menu; LUTs now export only as `.cube` files.
* Updated the bundled OpenEXR libraries to 3.2 for better handling of multi-part files written by third-party finishing tools.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2.1 | 2026-02-09 | GPU viewer path, batch render fix, graph search tuning |
| 2026.2 | 2026-01-19 | Multi-part EXR support, LUT export cleanup, grading panel layout |
| 2026.1.2 | 2025-12-08 | Hotfix for keyframe paste, Apple ProRes proxy decode |
| 2026.1.1 | 2025-11-17 | Render queue recovery, node graph undo fix, EXR libs bump |
| 2026.1 | 2025-10-27 | Initial 2026 release, revised grade toolset, new project format |

## Core features

* Composite shots on a node graph with branching, merge nodes, and per-branch viewer outputs.
* Grade plates and renders with lift, gamma, gain, and curve controls applied per node or per clip.
* Queue and schedule renders in the Batch Render dialog with per-target output formats and frame ranges.
* Read and write multi-part OpenEXR, DPX, and ProRes files with embedded color metadata.
* Track and stabilize footage inside the graph using point tracking and corner pinning nodes.
* Build reusable node groups and export them as `.flaregroup` files for other projects.
* Compare graded and ungraded results with split-screen wipe and A/B viewer toggles.
* Import project settings and node graphs from previous Flare versions through the Settings Import tool.

## Migration from previous versions

Flare 2026 stores projects in the new `.flare26` container format, which bundles the node graph, grades, and render settings into a single file. The previous `.flare25` format is still readable, but saving converts the project to `.flare26` and the original is not overwritten. Settings have moved from `%APPDATA%\Autodesk\Flare\2025` to `%APPDATA%\Autodesk\Flare\2026`, and the old per-user LUT folder is no longer scanned automatically. The legacy EDL round-trip export was removed in 2026.1.

To upgrade, back up your 2025 settings folder and any custom `.flaregroup` files before running the 2026 installer. After installation, open the Settings Import tool from the Edit menu and point it at the 2025 settings folder; it copies color settings, keyboard shortcuts, and render presets into the 2026 location. Open existing projects once and save them to convert to `.flare26`, then re-add custom LUT directories under Preferences, Color Management.

## FAQ

### Can Flare 2026 open projects created in Flare 2025?

Yes. The 2025 `.flare25` format loads directly, and the first save writes a `.flare26` copy next to the original without touching the old file.

### Which render output formats does the Batch Render dialog support?

Batch Render writes OpenEXR (including multi-part), DPX, TIFF, and ProRes, with per-target frame ranges and color space overrides set in the same queue entry.
​
### Does Flare 2026 need a separate license server on a render farm?

The Batch Render dialog can submit to a local queue or a shared queue directory, and render nodes pick up jobs using the same license checkout as the workstation.

### How do I share a node group with another artist?

Select the nodes, choose Export Group from the right-click menu, and save the `.flaregroup` file. The other artist imports it via File, Import Group.

## Notes

Autodesk Flare is a trademark of Autodesk, Inc. This page describes the 2026 Windows release and its recent updates. Product names and file formats mentioned are the property of their respective owners. Feature availability can differ between point releases and license tiers.

<!-- m:b08a783b07 -->
