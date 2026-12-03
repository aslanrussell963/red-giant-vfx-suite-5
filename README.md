<h1 align="center">Red Giant Vfx Suite 5 - Compositing and Keying Plugins on Windows 10/11</h1>

<p align="center"><i>Red Giant Vfx Suite 5 is a collection of visual effects plugins from Maxon that plugs into Adobe After Effects and Premiere Pro on Windows. It bundles chroma keying, planar motion tracking, glow, and lens distortion tools that compositors and motion graphics artists reach for during shot finishing. The suite is aimed at editors and VFX artists who want dedicated, production-grade controls rather than the built-in effects alone.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-06b6d4?style=flat&labelColor=161b22" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Red Giant Vfx Suite 5 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://aslanrussell963.github.io/red-giant-vfx-suite-5/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Red Giant Vfx Suite 5

Red Giant Vfx Suite 5 is a plugin package for compositing and motion graphics work, published by Maxon under the Red Giant brand. Unlike a standalone editor, it installs a family of individual effects that appear inside the host application's effect menu, so the work happens inside the timeline the artist already uses. Its distinguishing trait is that the suite groups several specialized tools (keying, planar tracking, optical glow, distortion matching) that would otherwise be bought and installed separately.

The suite was built for the day-to-day realities of Windows post-production, where footage arrives as ProRes, DNxHR, H.264, or image sequences and needs to be keyed, tracked, or relit before delivery. It sits alongside the host NLE or compositor rather than replacing it, which means existing project files, render queues, and color management keep working unchanged. Files saved with these effects retain their settings so a project can be reopened later on the same machine or moved to another seat with the same plugins installed.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Intel or AMD 64-bit multi-core processor | Recent multi-core CPU, 8 cores or more |
| RAM | 16 GB | 32 GB or more |
| GPU | GPU with at least 2 GB VRAM, OpenGL 2.0 support | Dedicated GPU with 4 GB VRAM or more |
| Storage | 2 GB free for installation | SSD with additional scratch space for caches |
| Host application | Adobe After Effects or Premiere Pro, current release | Latest CC versions with GPU acceleration enabled |

## What It Does

* Removes green and blue screen backgrounds from footage and preserves fine edge detail like hair and motion blur.
* Tracks flat surfaces in a shot so graphics, screens, or signs can be locked to moving planes.
* Generates optical glow and light bloom around bright areas of an image.
* Matches the lens distortion of a source camera so added elements line up with the original plate.
* Cleans up tracking markers and small unwanted objects with clone and paint tools.
* Adds volumetric light streaks and lens flares derived from actual light sources in the frame.
* Renders each effect through the host application's preview and final output pipeline.

## Why It's Useful

If you have ever tried to key a poorly lit green screen with only the built-in tools, you know the edges start to chatter and the spill creeps into skin tones. The keying tools here give you separate controls for matte density, edge softness, and spill suppression, which turns a frustrating cleanup into a few slider moves. That matters most on shoots where the lighting was not ideal and reshoots are not an option.

Planar tracking is the other place this suite earns its keep. Corner-pin tracking in a host application works for a locked-off shot, but once the camera moves or the surface bends, the track drifts. The planar tracker follows the whole surface instead of four points, so a phone screen or a billboard stays glued to the footage through a moving shot. Without it, you would be hand-keying the position frame by frame.

The glow and distortion tools address a quieter problem: making added elements look like they were shot with the same camera. Matching lens distortion and adding believable light bloom are the difference between an effect that reads as real and one that reads as pasted on. For motion graphics artists delivering broadcast or social content, that polish is what clients notice.

## Getting Started

1. Run the installer and let it detect your Adobe host applications, then click Install.
2. Open After Effects or Premiere Pro and confirm the Red Giant effects appear in the Effect menu.
3. In After Effects, go to Edit > Preferences > Mercury and make sure GPU acceleration is enabled.
4. Import a short clip and drag the Keyer effect onto it, then use the eyedropper to sample the screen color.
5. Scrub the timeline and adjust matte and spill controls until the edge looks clean on a bright background.

## Common Tasks

**Key a green screen interview.** Apply the Keyer effect to the footage layer, sample the green with the eyedropper, then raise matte density until the background drops out. Use the spill control to remove green fringing from the subject's hair.

**Track a phone screen in a moving shot.** Add the Planar Tracker to the footage, draw a rectangle around the screen, and press Track Forward. Apply the tracked data to a graphic layer so it sticks to the screen as the camera moves.

**Match a lens to added elements.** Apply the Lens Distortion tool, load the camera profile or dial in the distortion amount, and compare against straight lines in the plate. Any inserted graphic rendered with the same distortion will sit correctly in the frame.

**Add a glow to practical lights.** Select the light source with the Glow effect's source mask, then lower the threshold and raise the radius. The bloom follows the actual bright pixels instead of the whole layer.

## FAQ

### Does Red Giant Vfx Suite 5 work in DaVinci Resolve or standalone editors?
No. The plugins are built for Adobe After Effects and Premiere Pro hosts on Windows, and they appear only inside those applications' effect menus.

### Can the suite be installed on more than one Windows machine?
Licensing is handled through the Maxon App, which manages activations per account. Moving a license between machines typically means deactivating on one machine before activating on another.

### Do the effects render faster with a dedicated GPU?
Yes. GPU acceleration in the host application is used for most effects, so a machine with a dedicated GPU and current drivers will preview and render noticeably faster than one relying on integrated graphics.

### Will projects using these effects open on a machine without the plugins installed?
The project still opens, but the affected layers will show as missing effects and render without them. Install the same suite version on the second machine to restore the look.

## Notes

Red Giant and Vfx Suite are trademarks of Maxon Computer GmbH. Adobe, After Effects, and Premiere Pro are trademarks of Adobe Inc. This page is an informational overview and is not affiliated with or endorsed by either company.