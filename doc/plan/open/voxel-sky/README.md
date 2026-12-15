# Voxel sky

Status: **open**, drafted 2026-12-13. The sky editor is in the repo, the contract holds a sky, the reference draws it, and `vxl object render` takes one from a profile. The box view doesn't yet. On 2026-12-13 the project lead redesigned the sky's files, which [formats.md](formats.md) shows, and the build moved to them. [checklist.md](checklist.md) holds the build steps, checked off as they land. The [contract](../../../ref/render/contract.md) takes the sky's rules in the steps that build them. The [follow-ups plan](../voxel-rendering-followups/README.md) points here.

## Goal

A scene can have a pixel-art sky. You see it wherever a view ray leaves the scene, through glass, and in reflections. It is a traditional skybox: a cube's six faces or an equirectangular image at infinity, read by direction alone. Its pixels stay sharp. A sun or a moon sits on it as a sprite with its own pixel grid.

The sky serves the headset first. The [voxrender-wgpu plan](../voxrender-wgpu/README.md) holds the renderer it lands in and the rules its Quest runs follow.

## Why a skybox

A sky lies at infinity, so it has no parallax and both eyes see the same thing. It depends on direction alone, and an image of every direction holds all of that. Voxels would add a depth no one can see, and marching them would cost the box raster's per-pixel march over the share of the view the sky fills. The sky's image costs a lookup per layer on the pixels no box covers.

Today a miss shows one flat color, the hemisphere light's sky, while reflections and glass show the hemisphere's two-color gradient. A metal face reflects a horizon the backdrop doesn't have. With a sky, the backdrop and the reflections read the same pixels.

## The look

The sky is pixel art. Every lookup takes the nearest pixel, with no filtering anywhere, so the pixels stay as sharp as the author drew them. A face 128 pixels wide gives a pixel about 0.7 degrees across, roughly 17 of Quest 3's pixels at the center of the view. Faces from 64 to 256 pixels suit the style.

Two things come with the style, and we accept both:

1. The edges between sky pixels stair-step and crawl a little as a head turns. A filter that blends one screen pixel at each edge would stop the crawl, and we chose sharp pixels over it
2. A cube's pixel grid turns at the cube's edges, and a pixel near a face's corner covers less sky than one at its center. The horizon runs straight along the middle of the four side faces

## The sky

A sky is a `*.sky.json` and the images it references: a cube's six faces or an equirectangular image, and an image for each sprite, as [formats.md](formats.md) shows. Layers of clouds and stars merge into the sky's background when the sky is baked, since at infinity they would show no parallax.

The cube holds six square faces of 8-bit sRGB pixels, every one of them opaque, so the sky covers every direction. A face's width is a power of two, so it halves cleanly into the smaller copies reflections read. The contract fixes which face is which and which way each face's pixels run, seen from inside the cube with -Z forward.

In place of the cube, a sky can hold one equirectangular image twice as wide as it is tall. Its rows run evenly around the horizon, where a cube's grid turns at each edge. Its pixels narrow toward the poles. The bake picks the background's kind from the same recipe.

Sprites draw over the sky's background and stop at the horizon, so a sun can set.

A sky also carries a strength: how much light its pixels carry into reflections.

## Sprites

A sprite is an image of 8-bit sRGB pixels with alpha, laid on the sky in its own grid. Its pixels are square on the plane that touches the sky at the sprite's center, and they don't line up with a cube's. A sun keeps its shape anywhere on the sky, a cube's edges and corners included.

A sprite's rotation places it. It sits along its +Z, with its image's up along its +Y, and its width is an angle. A sprite can follow a directional light in place of a rotation of its own. It then takes the light's rotation and sits where the light comes from, so the sun you see always matches the shadows. The scene checks that reference as it checks the others: releasing a light errors while a sprite follows it. The sprite a sky file marks as its sun follows the scene's first directional light.

The rotation holds the sprite's roll, so a sprite never rolls as a head tilts and needs no special case overhead.

## What sees the sky

1. **The backdrop.** A view ray that leaves the scene shows the sky along its direction, sprites included. The backdrop shows the sky's colors as drawn, the way a background shows its color: the tonemap never touches them, so a night sky's dark blues stay the author's. A pixel's transmittance scales the backdrop as it scales a background today, so glass tints the sky behind it
2. **Reflections.** A face's reflection reads the sky everywhere the hemisphere's gradient stands in today: where no mirror ray is cast, where the ray leaves the scene, and in the lobe's rough share. There the sky is light: each pixel's linear color times the sky's strength. A rough face reads a smaller copy of the sky's background, the level whose pixels are about as wide as its lobe, so rough metal shows a chunkier sky rather than a blur. Shared code in `voxrender` builds the copies, each pixel the average of four in linear light, so every renderer reads the same pixels. Reflections show no sprites. The sun's light already reflects through each light's specular term, and a sprite there would count it twice
3. **Glass.** The transmitted share's reflection reads the sky along the view's mirror direction, at its material's level, as reflections do
4. **Diffuse light** stays the hemisphere light's. A scene with a sky keeps its hemisphere light for the diffuse ambient, and the author keeps the two in step

A scene without a sky draws as it does today, so every existing golden holds byte for byte.

## Renderers

The reference reads the sky by the contract's rule. Shared code in `voxrender` gives a view's backdrop, and the output composes each pixel over it as it composes one over a background.

`voxrender-wgpu`'s box view already draws a triangle over each eye that lands only where no box drew, for the bloom's halo. The sky draws the same way, before glass, so glass tints it. Each fragment finds its ray's direction and picks the pixel by the contract's rule, so the GPU and the reference part only on a pixel's edge. Under a history, the sky draws where the scene holds no hit, at the target's own size. A lower render scale then never coarsens the sky's pixels, and the history never smears them. The scene under a history draws the sky behind glass alone. The foveated inset draws the same sky, and its edge needs no seam because the sky depends on direction alone. Mirror rays that miss and glass's reflection read the same background.

The Quest run times the sky on the valley, from a stand where the sky fills more than half of each eye. The line is 0.3 ms for both eyes over the same view without a sky, which the project lead fixed on 2026-12-15.

## Authoring

The sky editor writes a sky's recipe, a `*.skyconfig.json`, as [The sky tool](#the-sky-tool) says. A bake turns the recipe into a `*.sky.json` and its images, drawing with the editor's own generator, so a baked sky holds the pixels the editor showed. `vxl object render` takes a sky from a profile, as it takes lights, so a model can be reviewed under the sky it will live under. The profile picks a sky of a `*.sky.json` by its key or writes one in place. The sky's sun follows the rig's first directional light. The bench takes a sky the same way from its options and profiles.

## The sky tool

The pixel sky editor, [`projects/tools/sky-editor`](../../../../projects/tools/sky-editor/README.md), writes and loads a sky's recipe. It is one web page, so a change to the look shows as it's made. It draws with `skygen`, the generator the bake runs, compiled to WebAssembly, so it shows the pixels a bake writes.

The baked files are the sky, and no renderer runs the editor or the bake. A change to either then never changes a sky that's already baked.

A sky comes together in three stages. Each layer's source draws the sky's background at four times its width, the pixelate stage brings every layer down to the background's width and one palette, and the viewer shows the result.

### Sources

A sky's base takes one of two forms:

1. **Color stops** compute each pixel from its direction, so a sky is seamless across the cube's edges and overhead. It holds color stops by elevation in degrees, from the nadir to the zenith, blended in OKLab, and a haze band at the horizon, which the stops and the clouds fade into
2. **A panorama** takes a 2:1 equirectangular PNG, such as a photo or an image model's, and errors on any other shape. It reports how far the image's left and right edges differ, which shows a seam where the panorama wraps. A cap can replace everything above an elevation with color stops, which hides the pinch image models often leave overhead. A turn about +Y puts the panorama's best part forward. An image model does best asked for one 2:1 equirectangular 360-degree panorama with no sun and nothing in the foreground

Layers over it come in any number and order, each generated from its direction and clear wherever it draws nothing:

1. **Cumulus** float between two elevations, each a row of puffs over a flat base, larger overhead and smaller toward the horizon
2. **A sheet** is noise on a plane overhead, so its clouds shrink toward the horizon. A thin sheet behind cumulus makes a high layer of wisps
3. **Stars** take their share of the sky, two colors, a seed, and the lowest elevation they reach

Cumulus and sheets take a size, a seed, a lit and a shadowed color, and a few flat tones between them, and shade toward the sky's light, which takes an azimuth and elevation of its own, so an overcast sky lights its clouds with no sprite. Sprites draw over every layer, and cumulus keep clear of them.

### Pixelate

Every layer passes through one stage, so a generated sky and an image model's share a look:

1. Each face pixel averages the 16 source pixels it covers, in linear light. A pixel then holds its patch of sky rather than one noisy sample
2. Every layer's pixels map to one palette, so their colors match. The palette is a list of colors in the recipe, or a count fit to the sky around the stars' colors and the clouds' tones
3. Ordered dithering picks between a pixel's two nearest colors, which breaks a gradient's bands into a pattern. Clouds keep their flat tones
4. A pixel whose color none of its four neighbors share takes their commonest color, as a pixel artist would clean up strays by hand. A dithered sky skips this, since its pattern is made of such pixels
5. Alpha joins the palette as clear or opaque, so a layer's and a sprite's edges stay hard

### Sprites

A sprite comes from a sun, a moon, or an image. A sun is a disc in rings of its colors from the center out. A moon is a lit ball with a phase, seas in a darker color, and a band along its terminator and limb. Either takes a width in pixels. An image is a hand-drawn sprite, its pixels as drawn.

### The viewer

The editor shows the cross, a panorama of every direction, and a view from inside the cube that takes the nearest pixel. The view zooms to Quest 3's pixels per degree, so a sky pixel shows as large as it will in the headset, and a narrow view keeps the sun round where a wide one stretches it. The editor places its one sprite where the light comes from, and refuses a recipe it can't show rather than dropping part of it.

## The valley

The 5 km valley in the voxel-creations repo is the sky's first scene. Its script, `src/valley/valley.ts`, builds a mountain valley with a snowy massif, a river and its forks, and a pine forest. The gallery opens on a copy of it, and the bench's stands look over the river's bend. In the gallery it sits on the hemisphere's gray. Its `valley-shots` renders draw under its sky, and its `valley-aerials` overview and plan keep a flat `#9EC6EA`, since they look down past the horizon at the sky's dark ground.

Its sky is the editor's first, with 128-pixel faces. Its recipe, `valley.skyconfig.json`, and its baked `valley-noon.sky.json` sit in `src/valley/sky`, and `valley-shots` names the baked sky:

1. Color stops from a strong blue overhead down to `#9EC6EA`, its renders' backdrop, at the horizon
2. A blue-green haze where the valley's open front meets the horizon, and a ground below it as dark as the forest
3. Floating cumulus over a thin sheet of wisps, shaded toward the sun of `valley-lights`
4. The sun's sprite, a warm disc in the color of `valley-lights`'s sun
5. A dithered palette of about 48 colors

The gallery lights every model with vxl's studio rig, its key light placed once from the model's hero view, and draws a sky only when its line names one. Over the valley, the sky's sun sits where that key light shines from, so the disc stands where the shadows say, while the clouds keep their shading toward `valley-lights`'s sun.

## Decisions

1. The sky is a skybox at infinity, not geometry. It depends on direction alone, and a voxel sky's depth would cost the march and show nothing
2. Every lookup takes the nearest pixel. On 2026-12-13 the project lead chose sharp pixels over an edge filter that would stop their crawl
3. The backdrop shows the sky as drawn. Pixel art is drawn for its exact colors, and the tonemap would shift a dark sky's hues
4. Sprites sit in their own grid, placed by a rotation. A sun keeps its shape across a cube's edges, and the rotation holds its roll with no special case at the pole
5. Reflections show the sky's background alone, since each light's specular term already reflects the sun
6. A sky's layers merge into its background, and each sprite keeps an image of its own. On 2026-12-13 the project lead chose a merged background over a stack of layers, which at infinity show no parallax and only add files. Sprites draw over the background and stop at the horizon
7. A rough reflection reads a smaller copy built once by shared code. Every renderer reads the same pixels, and the sky stays pixelated at every roughness
8. The hemisphere light keeps the diffuse ambient. Every diffuse term holds, and light from the sky waits for a reason
9. A sky is opt-in per scene, and a scene without one draws as it does today
10. Every source passes through one pixelate stage. Art from a generator, a photo, or an image model then shares one look and one palette, and the project lead checks it in the editor before it reaches a renderer
11. The sky tool is a web page in the repo, and the files a bake writes are the sky. A sky's look is judged by eye, which a page shows as it changes, and a baked sky stays put as the editor grows. On 2026-12-13 the project lead asked to keep the prototype in the repo to iterate on and reuse
12. A gradient dithers between its two nearest colors, and clouds keep a few flat tones. On 2026-12-13 the project lead found the prototype's undithered bands too strong, and its clouds drawn straight from noise read as noise
13. A sky has two formats, as a model has `.sdfj` and `.voxj`: the recipe the editor writes, `*.skyconfig.json`, and the baked `*.sky.json` with its images, which renderers read. Both take voxj's and sdfj's tables referenced by index. On 2026-12-13 the project lead chose this over one PNG whose sprite squares a render profile located
14. The editor and the bake share one generator, `skygen`, written in Rust, which the editor runs as WebAssembly. On 2026-12-13 the project lead chose it over JavaScript shared with a Deno command. Its math runs through `libm`, so the editor and the bake write the same bytes
15. A baked sky's background is a cube or an equirectangular image, which its `kind` says, and the bake picks one from the same recipe. On 2026-12-14 the project lead asked for an equirectangular option, which can look better in a headset where a cube's edges show. The project lead kept the recipe as it is and chose a `kind` over a sky holding one property or another
16. A sky has one shape wherever it sits. A render profile's `sky` points to a sky of a `*.sky.json` by its key or writes one in place. `--sky` takes the same JSON, and `--sky-file` with `--sky-key`, `--sky-background`, and `--no-sky` cover the common cases. The baked file holds each sky whole under its key in place of decision 13's tables, which the recipe keeps. The JSON can leave out a value with a default: a sky's strength, its sprites, and a sprite's sun mark. The Rust types hold each as a required field that the reader fills in. A background can be a color whose alpha a render keeps. A sprite marked `sun` follows the scene's first directional light. On 2026-12-14 the project lead asked for one way to say what lies behind a scene, because the bench's flags and vxl's profiles had each grown separate ways to pick a sky, mark its sun, and set a color. The lead chose the renderer over the file to pick a sky. On 2026-12-15 the project lead asked for one full shape of a sky in a file or in place, over keys such as `skyBackground` that each covered part of one. With no sky, `vxl object render` draws white and the bench draws its plain backdrop

## Out of scope

1. Diffuse light from the sky
2. Bloom from the sky or a sprite
3. Fog or haze over the scene's voxels toward the horizon
4. A sky with parallax, such as a 3D skybox's vista
5. Sprites in reflections
6. Sprites that animate their pixels

## Open questions

1. Where the steps run against `voxrender-wgpu`'s level of detail. Its checklist's [Later](../voxrender-wgpu/checklist.md#later) list holds the order the project lead set
