<h1 align="center">Terragen 4 Pro - Procedural Landscape Renderer for Windows 10/11</h1>

<p align="center"><i>Terragen 4 Pro is a procedural terrain and landscape renderer from Planetside Software. It builds entire worlds from fractal math, then renders them with path tracing for visual effects, matte painting, and illustration work.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-1668b0?style=flat&labelColor=24292e" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Terragen 4 Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://dasderek2000.github.io/terragen-4-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Terragen 4 Pro

Terragen 4 Pro is a procedural landscape generator and renderer made by Planetside Software. Unlike modeling tools where you sculpt every hill by hand, it grows terrain from fractal functions and erosion simulation, so you dial in a landscape with sliders and render it at production quality. It also simulates atmospheres and clouds volumetrically, which is what gives renders their sense of distance and real daylight.

The program was built for shots that need a believable natural environment without location shoots or set builds. On Windows it opens and saves its own .tgd scene files, reads heightmaps and object formats for vegetation and props, and outputs stills or image sequences that drop into compositing software alongside live-action plates. It typically sits on the same machine as a compositor and an image editor, contributing the backdrop while other tools finish the frame.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Quad-core 2.5 GHz | 8 cores or more, high clock speed |
| RAM | 8 GB | 32 GB or more |
| GPU | OpenGL 3.3 capable | Recent dedicated GPU with 4 GB or more VRAM |
| Storage | 5 GB free for install and caches | SSD with 50 GB or more for scene caches and renders |
| Path tracing | GPU can render small scenes | CUDA-capable GPU strongly preferred for final renders |

## What It Does

* Generates fractal terrain with adjustable roughness, erosion, and displacement to form mountains, valleys, and coastlines.
* Simulates a physical atmosphere with sun position, haze, and volumetric clouds that affect light across the whole scene.
* Scatters populations of objects such as trees, rocks, and grass across the terrain using density and distribution rules.
* Renders finished frames with a path tracer that handles shadows, reflections, and atmospheric scattering.
* Imports heightmaps and terrain data so real-world elevation can seed a procedural landscape.
* Exports still images and image sequences in formats compositors and editors can read.
* Saves reusable node networks in .tgd project files so a landscape can be revisited and adjusted later.

## Why It's Useful

If you have ever needed a mountain range in the background of a shot, you know the options are thin. Stock photos lock you to one angle and one lighting condition. Building the terrain by hand in a modeling package takes days and still looks stiff. Terragen lets you describe the landscape as rules, then change the sun angle or camera position and re-render, which is the difference between a fixed photo and a real location.

Erosion is the quiet hero here. A fractal alone gives you lumpy noise; running erosion across it carves gullies, fans debris at the base of slopes, and creates the drainage patterns your eye expects from real mountains. That detail is extremely slow to model manually and nearly impossible to fake with texture. For matte painters, it means the foreground rock and the distant ridge share the same physical history.

Atmosphere is the other half. Haze that thickens with distance, clouds that cast shadows on the valley floor, and sunlight that reddens near the horizon are all simulated rather than painted in. When a director asks for the same shot at golden hour instead of midday, you move the sun and render again. The scene stays consistent because the light is doing the work.

## Getting Started

1. Run the installer, accept the license, and choose an install folder on a drive with room for scene caches.
2. Launch Terragen 4 Pro and open the Welcome screen, then choose a starter scene such as a basic terrain to see the node layout.
3. In the Terrain group, adjust the Fractal Roughness and Feature Scale sliders to shape your first landform, watching the preview update.
4. Switch to the Camera view, drag the camera position and heading to frame the landscape, and set sun elevation in the Lighting tab.
5. Press the Render button to produce a low-resolution preview, then raise resolution and samples once the composition looks right.

## Common Tasks

**Render a mountain vista for a matte painting.** Open a new scene, add a Fractal Terrain node, and push erosion strength up until ridges read sharply. Position the camera low to the ground for a heroic scale, set the sun low in the Lighting tab, and render at 4K with path tracing on.

**Scatter a forest across a hillside.** Add a Population node under the terrain, point it at a tree object, and set the density mask to follow slope and altitude so trees avoid cliffs and peaks. Tweak the seed until the clustering looks natural, then render.

**Change a shot from noon to sunset.** Select the Sunlight node, lower the sun elevation, and shift its azimuth to place the light behind the ridge. The atmosphere updates automatically, so re-render and the same landscape comes back at golden hour.

**Turn a heightmap into a 3D terrain.** Import a grayscale heightmap as a Heightfield Load node, connect it to the terrain shader, and set the vertical scale so peaks reach the intended altitude. Add erosion on top if the raw data looks too smooth.

## FAQ

### Can Terragen 4 Pro render with a GPU instead of the CPU?
Yes. The path tracer includes a GPU rendering mode that uses CUDA-capable cards. Small and medium scenes render much faster on GPU, though very large scenes with heavy populations may still need CPU rendering or a mix.

### What file format do Terragen projects use?
Scenes are saved as .tgd files, which store the full node network, terrain settings, populations, and camera positions. Project files reference external assets like object models and heightmaps by path, so keep those files in place or use the project's asset collection options.

### Can I import terrain data from GIS or DEM sources?
Yes. Terragen reads heightfield data, including common DEM-derived formats, through the Heightfield Load node. You can combine imported elevation with procedural detail and erosion to add fine structure the raw data lacks.

### Does Terragen 4 Pro render animations, or only stills?
It renders image sequences frame by frame, which you then assemble into video in an editor or compositor. Camera moves, animated clouds, and changing sun positions are all keyframable, so full animated shots are possible, though render times scale with frame count.

## Notes

Terragen and Planetside Software are trademarks of Planetside Software LLC. Windows is a trademark of Microsoft Corporation. Other product names mentioned are the property of their respective owners.