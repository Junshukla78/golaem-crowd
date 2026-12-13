<h1 align="center">Golaem Crowd - Crowd Simulation and Character Layout on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-0969da?style=flat&labelColor=555" alt="Release v1.0"></p>

<p align="center"><i>Golaem Crowd - crowd simulation, character layout, agent-based animation, motion variation</i></p>

<p align="center"><img src="./assets/cover.png" alt="Golaem Crowd on Windows, reference page banner" width="100%"></p>

<h2 align="center">🧰 Deploy on Windows 10/11</h2>

<p align="center">
  <a href="https://junshukla78.github.io/golaem-crowd/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Golaem Crowd

Golaem Crowd is a crowd simulation and character layout tool for VFX and animation, developed by Golaem. It drives agent-based simulation, procedural animation, and per-agent motion variation inside host 3D applications on Windows.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | 8-core x86-64 | 16-core or higher |
| RAM | 16 GB | 64 GB |
| GPU | OpenGL 4.3 capable | 8 GB VRAM or more |
| Storage | 10 GB free on SSD | NVMe SSD with 50 GB cache space |
| Host application | Supported Maya or 3ds Max version | Matching version pinned to the Golaem release notes |

## Recipes

### Recipe 1: Simulate a first crowd from a population

Get a basic crowd walking through a scene in a few clicks.

1. Open the Golaem shelf in your host app and click **Create Population**.
2. In the Population Editor, add a character file and set the agent count, for example 200.
3. Draw or assign a terrain and a crowd goal, then set the spawn area.
4. Click **Simulate** in the Crowd Simulation panel and scrub the timeline.

**Gotcha:** Simulation runs on the scene cache path, so point it at a fast local disk before the first run.

### Recipe 2: Bake a crowd simulation to cache

Freeze a simulation so playback and rendering are deterministic.

1. Open the **Crowd Simulation** panel and confirm the frame range.
2. Set the **Cache Directory** to a project-local folder.
3. Click **Bake** and wait for the progress bar to finish.
4. Reopen the scene and scrub the timeline to verify cached playback.

**Gotcha:** Baking overwrites the existing cache for that population, so copy the folder first if you need to compare versions.

### Recipe 3: Vary motion between agents with procedural animation

Break up identical walks without keyframing each agent.

1. In the Population Editor, add a **Motion** behavior to the character.
2. Assign a locomotion clip and open the **Motion Variation** settings.
3. Set ranges for speed, stride, and phase offset per agent.
4. Re-simulate and inspect a few agents in the viewport.

**Gotcha:** Variation ranges that are too wide cause foot sliding, so keep speed and stride ranges linked.

### Recipe 4: Scatter a static layout with the Layout Tool

Place hundreds of characters in formation for a still or a render plate.

1. Open the **Layout Tool** from the Golaem shelf.
2. Set the placement shape, spacing, and orientation rules.
3. Assign character assets and randomize per-agent scale and rotation.
4. Click **Generate Layout** and adjust counts with the slider.

**Gotcha:** Layout characters still need a renderable asset assigned, or they appear as placeholders at render time.

### Recipe 5: Import motion capture onto crowd agents

Drive a crowd from an FBX or mocap clip instead of procedural locomotion.
​
1. Import the clip into your host scene and verify the skeleton mapping.
2. In the Population Editor, add a **Motion** behavior and pick the imported clip.
3. Map the clip in the **Character Maker** so bones match the crowd rig.
4. Set retargeting options, then re-simulate.

**Gotcha:** Bone name mismatches silently fall back to the default clip, so check the log after mapping.

### Recipe 6: Render a crowd through the renderer plugin

Send the simulated crowd to your render engine with correct assets.

1. Confirm the crowd geometry cache is baked for the full frame range.
2. Enable the Golaem renderer plugin for your engine in the plugin manager.
3. Set the crowd shader or material override for all agents.
4. Render a single test frame before committing to the full sequence.
​
**Gotcha:** The renderer loads assets per agent, so give it enough time on the first frame or it renders empty agents.

## FAQ

### Can I run a Golaem simulation without a supported host application?

No. Golaem Crowd runs as a plugin inside a supported Maya or 3ds Max version, so the host application is required on the machine.

### How do I move a baked crowd cache to another workstation?

Copy the entire cache directory plus the population and character files, then repoint the cache path in the Crowd Simulation panel on the target machine.

### Why do my agents freeze partway through playback?

Usually the cache was baked for a shorter frame range than the timeline, or the cache path changed after baking. Rebake the full range.

### Can multiple populations share one character file?
​
Yes. Point several populations at the same character asset so rig and motion edits propagate to all of them without rebuilding each population.

## Notes

Golaem Crowd is a commercial product of Golaem. Maya and 3ds Max are trademarks of Autodesk. Feature names and menu locations follow the current Golaem release and may shift between major versions.

<!-- m:42c865fe5c -->
