# Checklist

_Part of the [voxel sky plan](README.md)._

The sky editor comes first, to show we can make a good sky, and the valley's sky follows, so every later step has a real sky to test. We then build from the contract out, as the other render plans do. The contract and the reference never touch the GPU.

This file changes as we work. When we touch a step, what we learn goes under it, and the step gets checked off in the commit that finishes it. The [README](README.md) holds the design each step builds.

## Ground rules

- Each step is staged for review before the next starts.
- The contract page changes in the step that changes the behavior it describes, never ahead of it.
- Every existing golden holds byte for byte. The sky's goldens are new.
- The project lead fixes the Quest line before its run. The run lands in the voxrender-wgpu plan's [benchmarks](../../open/voxrender-wgpu/reference/benchmarks.md) before the line applies.
- Tests are inline `#[cfg(test)] mod tests` per file.

## Steps

- [x] **1. The sky editor**: a web page makes skies through the [sky tool](README.md#the-sky-tool)'s sources, pixelate stage, and viewer. Code: `projects/tools/sky-editor`
  1. A generated sky, its clouds, and a sun's sprite, with every element on a control, and the pixelate stage's face width, palette, dithering, and stray pass
  2. A view from inside the cube that takes the nearest pixel and zooms to the headset's pixels per degree, the cross, and a panorama of every direction
  3. A panorama from an image model through the same pixelate stage
  4. Saves the sky as one PNG, each layer alone, and the spec, and loads a spec back in
  5. The project lead judges whether the skies are good enough to build on. What the editor teaches goes under this step and into the README

  The editor began as the [Pixel sky editor](https://claude.ai/artifact/PaTsZCwLjWLJ9oG6nHgZEL) page on 2026-12-13 and moved into the repo the same day. What it taught:
  - Clouds drawn straight from thresholded noise read as noise. Clouds now take a few flat tones, and cumulus are puffs over a flat base
  - 24 colors without dithering band too strongly. The palette grew to about 48 and dithers between each pixel's two nearest colors
  - A wide view stretches the sun at its edges, and the panorama stretches it overhead, where the headset does neither. The view zooms to the headset's pixels per degree
  - A cloud that cuts the sun shows the edges of two pixel grids, so cumulus keep clear of the sprite
  - One cloud layer can't make a sky with depth. Layers of cumulus, sheets, and stars stack in any order
  - Four PNGs for one sky at infinity read as parallax that isn't there. A sky saves as one PNG, its layers merged and the sprite in a spare square of the cross or painted into the faces
  - A 9-pixel moon with a phase cut reads as a blob, and a sheet's glow toward it made a larger blob. The moon is wider, with seas and a terminator band, and a sheet's glow stays on its edges
- [x] **2. The valley's sky**: the editor makes the sky [The valley](README.md#the-valley) describes, and its recipe and baked sky land beside the valley's `.vxlconfig`. Code: the voxel-creations repo's `src/valley`
  1. The project lead reviews it in the editor until it's right
  2. An image model's panorama goes through the same palette, as a check of the `panorama` source

  The editor's Valley noon sky went into voxel-creations' `src/valley/sky` on 2026-12-13: one `sky.png` and its spec. The project lead called it good enough for now.

  On 2026-12-15 the project lead chose the valley's own equirectangular bake over an image model's panorama for the `panorama` check. Baked back through a panorama base under the same palette, the image returns with 5.2% of its pixels off by over 8 and a mean difference of 1.2 of 255, because the palette fits again and the bake resamples the panorama. A fit of 64 colors in place of 48 brings that to 3.9%. A turn of 90 degrees moves the image a quarter of its width, and a cap at 45 degrees puts the stops above that elevation.

  After a look in the headset on 2026-12-15, the project lead called the valley's sky done.
- [x] **3. The sky in the contract**: a `RenderScene` holds an optional sky: one cube image and its sprites, each sprite placed by a rotation or following a directional light. Code: `projects/render/voxrender`
  1. The scene checks a sky when it's set: square faces a power of two wide, an opaque cube, sprites that fit the cross's spare squares, and sprites that follow directional lights the scene holds. Releasing a light a sprite follows errors
  2. Shared code picks a direction's face and pixel, builds the cube's smaller copies, and gives a view's backdrop
  3. A fixture sky built in code, with each face marked so a wrong orientation shows and a sprite that follows the sun
  4. Tests: each axis lands on its face and pixel, a face's edges and corners pick by the contract's rule, a smaller copy's pixel is the average of its four, a sprite lands where its rotation puts it and keeps square pixels near a cube's corner, and each bad sky errors
  5. The contract gains a Sky section, and the crate README says what a sky is

  Landed on 2026-12-13. A `RenderSky` takes the cross as the editor saves it and builds its smaller copies, `RenderSkySprite`s name squares of it, and `RenderBackdrop` gives a view's backdrop in 8-bit sRGB, as drawn. What it taught:
  - The editor already picks faces and pixels by the contract's rule, ties included, so its PNG reads as saved
  - The editor's sun is a sprite whose pixel spans a cube pixel at a face's center, under a light aimed at the sun with up toward +Y. A profile gives its width as twice the arctangent of its side over the face width
  - A sprite of even side has a pixel edge at its center, so a direction straight at it lands on either side by rounding. The tests aim at pixel centers
- [x] **4. The reference**: `voxrender-cpu` draws the sky. Code: `projects/render/voxrender-cpu`
  1. Reflections read the sky everywhere the hemisphere's gradient stands in today, at the level the lobe picks. The output composes each pixel over the view's backdrop
  2. New goldens: a mirror and a rough metal under the fixture sky, glass in front of it, and the sun's sprite setting at the horizon
  3. Tests: a scene without a sky matches today's goldens byte for byte, a smooth face reflects a sky pixel exactly, a rough face reads a smaller copy, and no sprite shows in a reflection
  4. The contract's Shading and Output sections say what reads the sky

  Landed on 2026-12-13. Reflections read the cube where the hemisphere's gradient stood in, at the level `RenderSky::level_for_width` picks for the GGX alpha, and `RenderOutput::from_image_over` lays an image over its backdrop. The goldens' checker lays a scene with a sky over its backdrop. Every existing golden rewrote byte for byte. What it taught:
  - The hemisphere's band already took the GGX alpha as the lobe's width, so the level rule takes the same width. `voxrender` holds the rule beside the copies, so the box view picks the same level
  - A mirror floor under a sky blends into the backdrop where it mirrors the face behind it. The metals golden looks down over the floor, so the floor mirrors the top face and the edge between it and the front face
- [x] **5. The sky's files**: a sky becomes the recipe and the baked sky that [formats.md](formats.md) shows. Steps 3 and 7 landed taking one PNG whose sprite squares a profile located, and this step moves them to the baked sky. Code: `projects/tools/sky-editor`, `projects/render/voxrender`, `projects/voxel/voxsmith`, and `projects/vxl`
  1. One generator draws a recipe's pixels for the editor and the bake
  2. The editor writes and loads a `*.skyconfig.json`
  3. `vxl sky-doc bake` writes a `*.sky.json` and its images, and `vxl sky-doc validate` checks one
  4. `RenderSky` takes six faces and an image per sprite, and a render profile's sky names a `*.sky.json`, a sky in it, and the lights its sprites follow
  5. The valley's sky becomes a recipe and bakes beside its `.vxlconfig`

  Landed on 2026-12-13. `sky-json` holds both formats' types and checks, `skygen` draws a recipe's sky, `skygen-wasm` builds it into the editor's `skygen.js`, and `vxl sky-doc bake` writes a baked sky that `vxl object render` reads. What it taught:
  - The editor's sky in WebAssembly matches the bake byte for byte, and the valley's old cross, cut into six faces and a sun, renders byte for byte as it did
  - Porting the editor's shaders to f64 changed the sheet's noise, so the valley's wisps took new shapes. Its cumulus kept their places, since their stream of random numbers is the same
  - A 128-pixel sky takes about 0.7 s in WebAssembly, so the editor generates in a worker and the panel stays live
  - The clouds' light is the sky's own, since an overcast sky lights its clouds with no sprite, and cumulus keep clear of every sprite the sky places
  - The editor shows one sky with one sprite where the light comes from. A recipe it can't show fails to load, so loading and saving never drops a part
- [x] **6. The box view on desktop**: `voxrender-wgpu`'s box view draws the sky. Code: `projects/render/voxrender-wgpu` and `projects/render/bench/voxrender-bench-desktop`
  1. The sky pass over each eye before glass, the inset's sky, and the sky in the history's settle at the target's size
  2. Mirror rays that miss and glass's reflection read the same cube
  3. A sky loads from image files, and the bench's profiles take one
  4. `view-check` compares the box view with the reference under the fixture sky, a headset's two eyes included

  Landed on 2026-12-13. The box view draws a scene's sky where no box does, its faces reflect the cube, and a history draws the sky at the target's own pixels. `sky-json` loads a baked sky with its images, which vxl and the bench share, and the bench's `view` and `view-check` take `--sky` and `--sky-name`. What it taught:
  - The sky and its sprites match the reference exactly, with a history at half scale too. The rest of `view-check`'s difference is glass and the one-bounce mirror rays
  - The reference's halo covers the backdrop by its peak, so the box view lays the halo over the sky rather than adding it, which washed the sky out
  - Glass's shortcut for the tonemap assumes a tonemapped target, so a strongly tinted pane over the sky loses its faint reflection in the channels it blocks
  - The inset shares the eyes' sky, but the desktop draws no inset, so step 9 is its first look
- [x] **7. `vxl object render`**: profiles take a sky, loaded from its image beside the `.vxlconfig`. Code: `projects/vxl` and the [profile language](../../../ref/render/profile-language.md)
  1. A profile with both a sky and a `background` errors
  2. The render reference pages say how a profile takes a sky

  Landed on 2026-12-13. A profile's `sky` names its image relative to the `.vxlconfig` holding the profile, and the stack resolves the path as it lands the profile. vxl reads the PNG into voxsmith's `SkyRecord`, and voxsmith's render builds the scene's sky and lays each image over its view's backdrop. The valley's sky renders over a model from a profile. What it taught:
  - A sprite follows a light by its scene id, and the render retained each view's lights afresh. It now retains the rig once and poses each light for each view, so a sprite follows the same light in every view
  - The sky and the background fill the same pixels, so a sky became the profile's `background`. A first cut kept `sky` as its own element, with a `follow` map for its sun, and errored beside a background. On 2026-12-14 the sky file came to mark its sun sprite. A clear color replaced `transparent`. On 2026-12-15 `sky` came back as one element that holds a whole sky: a file's sky by its key, or one written in place
  - The editor's sun at an azimuth and elevation is a sprite following a light whose `angles` take the same two numbers, `2 * atan(side / face)` wide: 8.04 degrees for the valley's
  - vxl first decoded the PNG with the `image` crate it holds for the terminal. Step 6 moved the reader into `sky-json`, which vxl and the bench share
- [x] **8. The valley under its sky**: the gallery takes a sky from the bench's own options, as [The valley](README.md#the-valley) says. Code: `projects/render/bench/voxrender-bench` and the voxel-creations repo's `src/valley`
  1. Without a sky the gallery draws as before
  2. `valley-shots` renders the views from inside the valley under step 2's sky, and `valley-aerials` keeps the flat backdrop for the overview and the plan

  Landed on 2026-12-14. `gallery` takes `--sky`, `--sky-name`, and `--sky-sun` as `view` does, on the desktop and the Quest, and draws no sky without them. `--sky-sun` sets a sprite where the scene's sun shines from: a bench scene's first light, or a model's studio key light. The `sky` stand looks up the valley's river toward that sun. What it taught:
  - A first cut read a model's lights and sky from its `.vxlconfig` through vxl. The bench then depended on vxl and the Quest couldn't follow, so it was reverted. The bench's own sky options are its one way in
  - The studio rig places its key light once from the model's hero view, so a sprite that follows it holds still as the head turns
  - Three flags and a profile's off switch made the sky hard to follow. On 2026-12-15 they became the `sky` that vxl's profiles hold, set by `--sky` or a profile's `sky`. `--sky-file` with `--sky-key`, `--sky-background`, and `--no-sky` sit beside `--sky`. The sky file marks its sun. The Quest gallery's profile points to the valley's noon sky
- [x] **9. Quest**: the project lead fixes the line, then a run times the sky on the valley, from a stand where the sky fills more than half of each eye. Code: `projects/render/bench/voxrender-bench-quest`
  1. The run and the line land in the voxrender-wgpu plan's benchmarks
  2. A look in the headset at the crawl and the cube's edges

  The project lead fixed the line at 0.3 ms on 2026-12-15. The run that day, in the [benchmarks](../../open/voxrender-wgpu/reference/benchmarks.md#the-sky-at-the-sky-stand-for-the-voxel-sky-2026-12-15), puts the valley's sky at 1.19 ms over the same view without one, and a sky of one color at 0.96 ms. The sky misses the line, mostly by its pass at the eyes' whole size.

  - The box view reads the sky's background from an sRGB texture with a mip for each level, which took about 0.25 ms off the GPU's frame at the `sky` stand. Dropping the sRGB `pow` alone tied. A compositor cube layer saved 0.8 ms in the app but cost the compositor 1 ms more.
  - On 2026-12-15 three lossless changes took the sky to 0.33 to 0.42 ms: the cube read through WebGPU's lookup, the backdrop behind glass alone under a history, and no halo in the settle of a scene that doesn't glow. The [benchmarks](../../open/voxrender-wgpu/reference/benchmarks.md#the-skys-cost-cut-at-the-sky-stand-2026-12-15) hold the runs. The sky still misses the line. A build without the sprite loop puts the sprites' cost at 0.09 ms at most.
  - The project lead looked at the sky from the `sky` stand in the headset on 2026-12-15, with the cut built, and called it beautiful. The project lead then took the sky as done at its cost, short of the line.
- [x] **10. An equirectangular sky**: a baked sky's background is a cube or an equirectangular image, by its `kind`, which `vxl sky-doc bake --background` picks from one recipe. Code: `projects/render/voxrender`, `projects/render/formats/sky-json`, `projects/render/skygen`, and `projects/render/voxrender-wgpu`
  1. The contract gives the image's pixel rule, and the box view matches the reference under it as closely as under the cube
  2. The valley's sky bakes both ways, and the gallery draws either

  Landed on 2026-12-14. A sky references one entry of the baked sky's `backgrounds`, whose `kind` is `cube` or `equirect`. `RenderSky::equirect` takes the image and builds its smaller copies. The box view and the reference read the image by azimuth and elevation. `skygen` draws its layers on either kind's grid. Under the valley's sky, `view-check` on `sky metals` puts 2.356% of pixels off by over 8 with the image and 2.354% with the cube. What it taught:
  - An image four faces wide and two tall matches a cube face's pixels at its center along the horizon. Overhead, its rows pinch into rings where the cube shows a square grid
  - The box view's tests never build a module with a sky, so `view-check` on the sky scenes is what caught a shader that failed to parse
- [x] **11. Review and close**: the follow-ups plan records the plan closed

  Closed on 2026-12-15. The follow-ups plan points at the plan under `closed`.
