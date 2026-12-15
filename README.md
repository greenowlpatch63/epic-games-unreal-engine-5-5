<h1 align="center">Epic Games Unreal Engine 5 5 - Real-Time 3D Creation Engine on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-e11d48?style=flat&labelColor=24292e" alt="Version 2026"></p>

<p align="center"><i>Epic Games Unreal Engine 5 5 - 3D creation engine, Nanite geometry, Lumen lighting, Blueprint scripting, virtual production</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Epic Games Unreal Engine 5 5 on Windows, reference page banner" width="100%"></p>

<h2 align="center">💻 Setup Button</h2>

<p align="center">
  <a href="https://greenowlpatch63.github.io/epic-games-unreal-engine-5-5/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added Nanite world position offset support so foliage and deforming meshes keep full cluster detail in the Mesh Editor.
* Fixed a crash in the Material Editor when compiling Substrate shaders after switching between translucent and opaque blend modes.
* Improved Lumen Hardware Ray Tracing dispatch, cutting frame time by roughly 12 percent in large outdoor scenes.
* Removed the legacy Unreal Insights trace channels from the Editor toolbar, which now open under the Tools menu.
* Updated the bundled MSVC toolchain to version 14.44 in BuildConfiguration.xml to resolve linker errors on Windows 11 24H2.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 5.7.1 | 2026-02-18 | Nanite WPO support, Lumen RT speedup, Substrate compile fix |
| 5.7.0 | 2025-12-09 | Substrate materials default, new World Partition tools, MetaSounds update |
| 5.6.2 | 2025-09-24 | Blueprint debugger fixes, Chaos collision improvements, asset baking |
| 5.6.1 | 2025-08-05 | Niagara GPU emitter stability, texture streaming fix |
| 5.6.0 | 2025-06-17 | Motion design tools, Sequencer camera improvements, Vulkan fixes |

## Core features

* Nanite virtualized geometry for film-quality assets without manual LOD authoring.
* Lumen global illumination and reflections driven by hardware or software ray tracing.
* Blueprint visual scripting for gameplay logic, UI, and editor automation.
* World Partition streaming for open-world levels with runtime cell generation.
* Sequencer cinematic editor with camera layering and live virtual production hooks.
* Chaos physics system for rigid bodies, cloth, destruction, and vehicles.
* MetaSounds audio authoring with procedural synthesis and runtime sound graphs.
* Cross-platform packaging to Windows, macOS, Linux, and console targets from one project.

## Migration from previous versions

Projects saved in 5.6 open in 5.7 after an asset conversion pass, but Substrate material settings replace legacy shading model inputs, and any Blueprint referencing the removed Materials Editor legacy modes will report compile warnings. Third-party plugins must be rebuilt against the 5.7 module headers, and C++ projects need the updated MSVC 14.44 toolchain.
​
Back up your project folder and your `%APPDATA%\Unreal Engine\` and `%LOCALAPPDATA%\UnrealEngine\` directories before upgrading. Launch the new engine, open each project through the Project Browser, and accept the in-place conversion prompt so the Derived Data Cache rebuilds cleanly. For larger studios, run UAT BuildCookRun once per target to regenerate the intermediate build settings.

## FAQ

### Which renderers does Unreal Engine 5.5 ship with at launch?

DirectX 12, Vulkan, and DirectX 11 fallback are all enabled by default, with Nanite and Lumen requiring DirectX 12 or Vulkan on a ray tracing capable GPU.
​
### Can I open an Unreal Engine 4 project in 5.5 directly?

Yes. Opening a 4.27 project triggers the automatic asset conversion, though Blueprint nodes removed between versions are flagged and Blueprint-only templates need manual reparenting.

### How does Substrate change existing material authoring?

Substrate replaces the classic material input pins with a layered shading graph. Existing materials continue to compile until you opt into Substrate in Project Settings, after which the Material Editor exposes layer stacks.

### What should I check before packaging for virtual production?

Verify the Composure, Live Link, and Camera Calibration plugins are enabled, set the project to DirectX 12 with hardware ray tracing on, and confirm the Sequencer tick rate matches your capture rig.

## Notes

Unreal Engine is a trademark of Epic Games, Inc. This page documents release details for the Windows distribution of Unreal Engine 5.5 and is not affiliated with or endorsed by Epic Games. Product names mentioned belong to their respective owners.

<!-- m:f55a680d9b -->
