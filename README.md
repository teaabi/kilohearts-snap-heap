<h1 align="center">Kilohearts Snap Heap - Modular Multi-Effects Plugin for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-2ea44f?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Kilohearts Snap Heap - modular effects, parallel routing, macro snapshots, sound design</i></p>

<p align="center"><img src="./assets/cover.png" alt="Kilohearts Snap Heap on Windows, reference page banner" width="100%"></p>

<h2 align="center">Install Now</h2>

<p align="center">
  <a href="https://teaabi.github.io/kilohearts-snap-heap/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Kilohearts Snap Heap

Kilohearts Snap Heap is a modular multi-effects plugin from Kilohearts for Windows desktop hosts. It hosts snap-in effects in serial and parallel lanes and stores macro assignments in snapshots for sound design and mixing work.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | SSE2-capable dual core | Quad core or higher |
| RAM | 4 GB | 8 GB or more |
| GPU | Display supporting 1280x720 | 1920x1080 or higher |
| Storage | 500 MB free | 1 GB free |
| Host | VST2, VST3, or AAX plugin host | 64-bit VST3 host |

## Recipes

### Recipe 1: Build a parallel drum bus chain

Split the drum mix into a clean path and a crushed path within one Snap Heap instance.

1. Insert Snap Heap on the drum bus and add a Lanes utility to split the signal into two parallel lanes.
2. In lane one, insert a Compressor snap-in and set a gentle ratio around 4:1.
3. In lane two, insert a Distortion snap-in and raise the Drive until peaks are audible.
4. Blend the two lanes with the lane mixer sliders and set the instance output to taste.

**Gotcha:** Parallel lanes sum at the output, so check total gain before bypassing the plugin.

### Recipe 2: Assign a macro to filter cutoff and resonance

Map two parameters from one knob so a single macro sweeps the whole sound.

1. Open the Macro panel and click the assign button on the first macro slot.
2. Add a Filter snap-in, then bind its cutoff to macro 1 by clicking the parameter and dragging the macro slider.
3. Bind the filter resonance to the same macro and set opposite depth ranges so the sweep tightens as it opens.
4. Rename the macro in the Macro panel header for clarity.

**Gotcha:** Macro depths are stored per snapshot, so editing a macro in one snapshot does not update the others.

### Recipe 3: Save a snapshot for each song section

Store different effect states as snapshots and recall them at arrangement points.

1. Configure the effect chain and macro values for the first section.
2. Click the plus button in the Snapshot bar and name the snapshot "Intro".
3. Change settings for the next section and add a new snapshot named "Chorus".
4. Automate snapshot recall from your host by targeting the snapshot change parameter.

**Gotcha:** Snapshot recall is tempo-independent, so quantize automation points in the host if you need beat-aligned changes.

### Recipe 4: Combine reverb and delay in serial lanes

Create a serial chain where delay feeds reverb for a tail that sits behind the dry signal.

1. Add a Lanes utility and place a Delay snap-in in the first lane.
2. Insert a Reverb snap-in in the second lane so the delay output feeds it.
3. Lower the reverb mix and raise the delay feedback until the tail sustains.
4. Use the lane solo and mute controls to audition each stage separately.

**Gotcha:** High delay feedback combined with long reverb tails can raise output level on sustained input.

### Recipe 5: Set up a sidechain-style ducking move

Use the Compressor snap-in key input to duck one lane against another.

1. Create two parallel lanes with the main sound in lane one and a pad in lane two.
2. Insert a Compressor in lane two and enable its sidechain key input.
3. Route lane one as the key source from the sidechain menu.
4. Tighten attack and release so the duck follows the main sound's rhythm.
​
**Gotcha:** The key source must be routed inside Snap Heap, not from the host sidechain, or the compressor stays idle.

### Recipe 6: Export a knob configuration for reuse

Save a configured Snap Heap instance as a preset and load it in another project.

1. Finish the effect chain and macro assignments.
2. Click the preset browser button in the Snap Heap header.
3. Choose Save As, enter a name, and pick a user preset folder.
4. Load the preset in a new project through the same browser.

**Gotcha:** Snap-in presets and Snap Heap presets are separate formats, so chain settings do not carry the snap-in's own preset state.

## FAQ

### How does Snap Heap differ from a single Kilohearts snap-in plugin?

Snap Heap hosts multiple snap-ins and adds lanes, macros, and snapshots, while a standalone snap-in loads one effect only.
​
### Which plugin formats does Snap Heap load in on Windows?

It loads as VST2, VST3, or AAX depending on the installed package, and the host must match the 64-bit format.

### Can I automate macros from my DAW?

Yes, macros and snapshot recall appear as automatable parameters in the host's parameter list.

### Where are user presets stored?

Presets save to the user preset folder selected in the browser, separate from the factory library.

## Notes

Kilohearts and Snap Heap are trademarks of Kilohearts AB. Windows is a trademark of Microsoft Corporation. Feature names and menu labels follow the current plugin release and may change between versions.

<!-- m:41d4559fd0 -->

