# `vxl object render`

_Part of the
[voxel rendering plan](../../plan/closed/voxel-rendering/README.md)._

```sh
vxl object render <input> [options]
```

`vxl object render` draws the selected objects into images. An image draws
one view or tiles several into a sheet, and each view follows
[the contract](contract.md). The views, images, and lights come from
[profiles](profile-language.md) and the flags that mirror them. A run that
sets no view and no image renders the built-in `hero` view, and one that sets
no rig uses the built-in `studio` rig. A profile can also lay a
[sky](profile-language.md#skies) behind the scene.

The model renders at rest, with each node at its transform, each flipbook at its
rest frame, and each material at its own values. `--still` poses it at one time
of a clip, `--filmstrip` draws a clip's frames side by side, and `--play` plays
a clip into the MP4s `--to mp4` writes. A profile's
[`pose`](profile-language.md#output-and-pose) can set the same poses. The pose
holds for the whole run.

```sh
# the hero view under the studio rig, inline in the terminal
vxl object render turret.voxj

# turret-hero.png, turret-front.png, turret-right.png, turret-back.png, and
# turret-left.png beside the input
vxl object render turret.voxj
  --profile turnaround
  --to png

# turret.png, the review sheet of the hero view and four orthographic sides
vxl object render turret.voxj
  --profile review
  --to png

# an orthographic view from the front-left-top, its camera flags printed
vxl object render turret.voxj
  --view-orbit iso -45 30 fit
  --view-projection iso orthographic
  --print-camera

# the hero view under the studio rig, the emissive materials glowing
vxl object render turret.voxj --profile glow

# the review sheet with the barrel part rotated 20 degrees about x
vxl object render turret.voxj
  --profile review
  --rotate barrel x -20

# turret-recoil.png, six frames of the recoil clip in a row
vxl object render turret.voxj
  --filmstrip recoil 6
  --to png

# turret-recoil.mp4, the recoil clip at 30 frames per second
vxl object render turret.voxj
  --to mp4
  --play recoil 30
```

The images show inline in the terminal one below another, each scaled to fit,
through the Kitty or iTerm2 graphics protocol or as ANSI half blocks where
neither is supported. `--to png` writes them beside the input instead. The
only image, or else the only sheet among several images, takes the input's
stem with `.png`, and every other image adds a hyphen and its name to the stem.
A posed run's stem gains a hyphen and the clip's name, and a still's another
hyphen and its time, as in `turret-recoil.png` and `turret-recoil-0.15.png`.
`--to mp4` plays the run's play pose into an MP4 per image under the same names
through `ffmpeg`. `--file-stem` replaces the stem. Each file's path prints on
its own line.
`--print-camera` prints each drawn view's resolved pose after its image as the
flags that reproduce it, ready to paste back as a `world` view or a profile
entry.

`--select` and `--select-index` choose the objects, and the default takes
every object. The selected objects render together, placed by the hierarchy
nodes reaching them, as [`object mesh`](../mesh/mesh.md) arranges them in one
mesh. A document with no objects errors. See
[Object selectors](../../plan/open/vxl-commands/reference/conventions.md#object-selectors).

## Options

1. `--from <format>`
   - Default: the input extension
   - Repeatable: no

   The source voxel format.

2. `--to <terminal | png | mp4>`
   - Default: `terminal`
   - Repeatable: no

   Where the images go.
   1. `terminal`: inline in the terminal, one image below another.
   2. `png`: a PNG per image beside the input, each path printed on its own
      line.
   3. `mp4`: an H.264 MP4 per image beside the input, each path printed on its
      own line.

   An MP4 plays the run's play pose, so `mp4` errors without one. A play pose
   errors under `terminal` and `png`. The check runs once the flags and the
   profiles resolve, so the output and the pose can each come from a profile.

3. `--file-stem <file-stem>`
   - Default: the input's stem, with the clip under a pose
   - Repeatable: no

   The stem of the PNGs or MP4s the run writes. Under the terminal it errors.

4. `--width <pixels>`
   - Default: `1024`
   - Repeatable: no

   The image width. Zero errors.

5. `--height <pixels>`
   - Default: `1024`
   - Repeatable: no

   The image height. Zero errors.

6. `--sky <json>`
   - Repeatable: no

   The [sky](profile-language.md#skies) behind the scene, in the JSON a
   profile's `sky` takes: a sky of a file or one written in place. Without a
   sky, white fills the pixels no ray hits at full alpha and shows through
   transparent voxels. The white stays opaque because an image reader that
   drops alpha shows a transparent background as black.

7. `--sky-file <path>`
   - Repeatable: no

   The `*.sky.json` holding the sky `--sky-key` picks. It comes only with
   `--sky-key`.

8. `--sky-key <key>`
   - Repeatable: no

   The key of the sky in `--sky-file`. It comes only with `--sky-file`.

9. `--sky-background <#RRGGBB | #RRGGBBAA>`
   - Repeatable: no

   A sky of one color written in place. The reflections read it as any sky.
   The image keeps the color's alpha where no ray hits, so `#FFFFFF00`
   leaves those pixels clear. Quote the color because a shell reads a bare
   `#` as a comment.

   Each way of choosing a sky comes alone and replaces the profile's `sky`
   whole. `--sky-key` without `--sky-file` errors even when a profile's sky
   comes from a file.

10. `--reflections <hemisphere | sky>`
    - Default: the sky when the run sets one, else the rig's hemisphere
      lights
    - Repeatable: no

    What shiny surfaces reflect, as [Shading](contract.md#shading) lays out.
    `hemisphere` reads the rig's hemisphere lights, even while a sky fills
    the background. `sky` reads the sky, so it errors when the flags and the
    profiles leave the run without one.

    Over a profile's sky, a white sky with hemisphere reflections draws the
    image a run without a sky draws:

    ```sh
    vxl object render turret.voxj
      --profile noon
      --sky-background '#FFFFFF'
      --reflections hemisphere
    ```

11. `--occlusion <none | corner>`
    - Default: `corner`
    - Repeatable: no

    The occlusion the render shades with; see [Lights](contract.md#lights).

12. `--scene-scale <scale>`
    - Default: `1.0`
    - Repeatable: no

    A uniform scale on the document's meters, applied to the whole scene. A point
    or spot light's falloff and `range` run in meters after it applies.

13. `--bloom-strength <strength>`
    - Default: `1`
    - Repeatable: no

    The factor scaling the bloom halo over the emissive term; see
    [Bloom](contract.md#bloom). `0` skips the pass. A negative strength
    errors.

14. `--bloom-radius <fraction>`
    - Default: `0.03`
    - Repeatable: no

    The halo's reach as a fraction of the shorter image side. Zero errors.

15. `--bloom-threshold <threshold>`
    - Default: `1`
    - Repeatable: no

    The level in linear light an emission's brightest channel must exceed to
    bloom. At `1` a material at glTF's default emissive strength stays flat. A
    negative threshold errors.

    A run renders a bloom only when a bloom flag or a profile's `bloom` sets
    one. Each bloom flag replaces its value in the profile's bloom. The built-in
    `glow` and `review` profiles set a bloom.

16. `--profile <profile>`
    - Repeatable: yes

    Applies a profile whole, expanding it into its flags with its bases and
    imports first. An explicit flag replaces the profile element it collides
    with. Repeated, the profiles merge as the
    [profile language](profile-language.md#merging) lays out.
    `vxl profile object render list` lists the profiles a run can apply.

17. `--views-from <profile>`
    - Repeatable: yes

    Applies a profile's views alone, with the views its bases and `viewsFrom`
    imports bring. The images, the rig, and the image settings stay behind.

18. `--images-from <profile>`
    - Repeatable: yes

    Applies a profile's images alone, with the images its bases and
    `imagesFrom` imports bring. The views, the rig, and the image settings
    stay behind.

19. `--lights-from <profile>`
    - Repeatable: yes

    Applies a profile's light rig alone, with the rig its bases and
    `lightsFrom` imports bring. The views, the images, and the image settings
    stay behind. The built-in `dark` is a rig with no lights.

20. `--view-frame <view> <world | subject | node>`
    - Repeatable: yes

    The frame the named view's `--view-position` and rotation are read in.
    Every `--view-*` flag names its view, and the first mention creates the
    view. A created view takes an image of its name until the run gives an
    `--image*` flag. A posed view takes `--view-frame`, `--view-position`, and
    one rotation flag, plus `--view-node` under `node`, and a view whose
    transform neither the flags nor a profile sets errors. A flag setting an
    element set already errors.

21. `--view-node <view> <path>`
    - Repeatable: yes

    The node path the named view's `node` frame reads its position and
    rotation in: a glob over hierarchy node paths under the shared
    [glob rules](../../plan/open/vxl-commands/reference/conventions.md#glob-patterns),
    matched as `node list` matches them. It must match exactly one path.
    Zero or several matches error, listing the paths that matched. The flag
    errors under another frame, and a `node` frame without it errors.

22. `--view-position <view> <x> <y> <z>`
    - Repeatable: yes

    The named view's position in its frame, in meters.

23. `--view-quaternion <view> <x> <y> <z> <w>`
    - Repeatable: yes

    The named view's rotation as a unit quaternion, the form `--print-camera`
    prints. A quaternion off unit length errors. The four rotation flags share
    a view's one rotation, so two on one view error.

24. `--view-euler <view> <x> <y> <z>`
    - Repeatable: yes

    The named view's rotation as Euler angles in degrees about the fixed x,
    y, then z axes, as `node set rotation` takes them.

25. `--view-look-at <view> <x> <y> <z>`
    - Repeatable: yes

    Aims the named view's -Z at a point in its frame, with the frame's +Y up.
    A target at the view's position errors. Beside `--view-orbit`, the point
    sets the orbit's center in world space, and the orbit takes its distance
    in meters.

26. `--view-angles <view> <azimuth> <elevation>`
    - Repeatable: yes

    The named view's rotation as the one facing its frame's origin from the
    direction at an azimuth from +Z toward +X and an elevation toward +Y, in
    degrees.

27. `--view-orbit <view> <azimuth> <elevation> <distance | fit>`
    - Repeatable: yes

    Places the named view on a sphere about the subject's center or the
    `--view-look-at` point, facing it, at an azimuth and elevation in degrees
    and a distance in meters or `fit`, the bounding-sphere rule under
    [Views](contract.md#views). It sets the whole transform, so it errors
    beside `--view-frame`, `--view-position`, or any other rotation flag.

28. `--view-projection <view> <perspective | orthographic>`
    - Default: `perspective`
    - Repeatable: yes

    The named view's projection. Repeating the profile's kind keeps the
    profile's fov or scale for the view, and the other kind drops it.

29. `--view-fov <view> <degrees>`
    - Default: `35`
    - Repeatable: yes

    The named view's vertical field of view under `perspective`. It errors
    under `orthographic`, and at 180 degrees or more.

30. `--view-scale <view> <units | fit>`
    - Default: `fit`
    - Repeatable: yes

    The world units across the shorter image side under `orthographic`. It
    errors under `perspective`.

31. `--view-select <view> <glob>`
    - Default: the rendered objects
    - Repeatable: yes

    Narrows the named view's subject, which its `subject` frame and its orbit
    are about, to the rendered objects a hierarchy-path glob matches. Repeated
    on one view, the globs union. Every placement of a matched object joins
    the subject, and a glob matching nothing errors.

32. `--image <image>`
    - Repeatable: yes

    Declares the named image. Every `--image*` flag names its image, and the
    first mention creates the image. The name suffixes the file and holds no
    path separator.

33. `--image-kind <image> <view | sheet>`
    - Default: `view`
    - Repeatable: yes

    The named image's kind. A `view` image draws one view, and a `sheet` tiles
    several row by row in a near-square grid. `--image-view` applies to a
    `view` image and the other image flags to a sheet, so a flag for the other
    kind errors. Repeating the profile's kind keeps the profile's view, views,
    and borders for the image, and the other kind drops them.

34. `--image-view <image> <view>`
    - Default: the image's name
    - Repeatable: yes

    The view the named `view` image draws.

35. `--image-views <image> <view>`
    - Repeatable: yes

    Adds a view to the named sheet's tiles in order. The flags replace a
    profile's list whole.

36. `--image-border-width <image> <pixels>`
    - Default: `8`
    - Repeatable: yes

    The width of the border between the named sheet's tiles. `0` sets the
    tiles edge to edge.

37. `--image-border-color <image> <#RRGGBB>`
    - Default: `#808080`
    - Repeatable: yes

    The color of the border between the named sheet's tiles.

38. `--light <light-index> <directional | point | spot | hemisphere>`
    - Default: the profile stack's rig
    - Repeatable: yes

    Declares the indexed light's kind. Lights number from `0` with no gaps,
    so an index declared twice or skipped errors. Any `--light` replaces the
    stack's rig whole. The other `--light-*` flags fill the declared lights,
    or the stack's rig when nothing is declared, and an index the rig holds
    no light at errors. A flag whose element the light's kind never reads
    errors, as does one setting an element set already. A directional light
    takes `--light-frame` and one rotation flag. A point light takes
    `--light-frame` and `--light-position`, or `--light-orbit` for the whole
    transform. A spot light takes `--light-frame`, `--light-position`, and
    one rotation flag, or `--light-orbit`. A hemisphere light has no
    transform. A directional, point, or spot light whose transform neither
    the flags nor the rig sets errors.

39. `--light-frame <light-index> <frame>`
    - Repeatable: yes

    The frame the indexed light's transform is read in: `world`, `camera`,
    or `node` for a directional light, and `world`, `subject`, `camera`, or
    `node` for a point or spot light.

40. `--light-node <light-index> <path>`
    - Repeatable: yes

    The node path the indexed light's `node` frame reads its transform in, a
    glob as `--view-node` takes. The flag errors under another frame, and a
    `node` frame without it errors.

41. `--light-position <light-index> <x> <y> <z>`
    - Repeatable: yes

    The indexed point or spot light's position in its frame, in meters.

42. `--light-quaternion <light-index> <x> <y> <z> <w>`
    - Repeatable: yes

    The indexed directional or spot light's rotation as a unit quaternion.
    The four rotation flags share a light's one rotation, so two on one
    light error.

43. `--light-euler <light-index> <x> <y> <z>`
    - Repeatable: yes

    The indexed directional or spot light's rotation as Euler angles in
    degrees about the fixed x, y, then z axes.

44. `--light-look-at <light-index> <x> <y> <z>`
    - Repeatable: yes

    Aims the indexed directional or spot light's -Z at a point in its frame,
    a directional light from the frame's origin. A target at the light
    errors.

45. `--light-angles <light-index> <azimuth> <elevation>`
    - Repeatable: yes

    The direction the indexed directional or spot light shines from, as an
    azimuth from +Z toward +X and an elevation toward +Y, in degrees.

46. `--light-orbit <light-index> <azimuth> <elevation> <distance>`
    - Repeatable: yes

    Places the indexed point or spot light on a sphere about the subject's
    center at an azimuth and elevation in degrees and a distance in meters,
    a spot facing the center. It sets the whole transform, so it errors
    beside `--light-frame`, `--light-position`, or a rotation flag.

47. `--light-shadow <light-index> <none | per-pixel | per-face | per-corner>`
    - Default: `per-corner`
    - Repeatable: yes

    The indexed directional, point, or spot light's shadow granularity; see
    [Lights](contract.md#lights).

48. `--light-color <light-index> <#RRGGBB>`
    - Default: `#FFFFFF`
    - Repeatable: yes

    The indexed directional, point, or spot light's color, an sRGB hex.

49. `--light-strength <light-index> <strength>`
    - Default: `1`
    - Repeatable: yes

    The factor scaling the indexed light's color, zero or more. A headlight
    at pi renders a white base color as white.

50. `--light-range <light-index> <meters>`
    - Repeatable: yes

    The distance the indexed point or spot light reaches. Without it, the
    light has no cutoff.

51. `--light-cone <light-index> <inner> <outer>`
    - Default: `0 45`
    - Repeatable: yes

    The indexed spot light's cone as two half-angles in degrees. Full
    strength holds inside the inner angle and fades to nothing at the outer,
    glTF's cone falloff. The inner angle is zero or more and below the
    outer, which is at most `90`. Any other pair errors, as does the flag
    on another kind.

52. `--light-sky <light-index> <#RRGGBB>`
    - Default: `#FFFFFF`
    - Repeatable: yes

    The indexed hemisphere light's color from above.

53. `--light-ground <light-index> <#RRGGBB>`
    - Default: `#FFFFFF`
    - Repeatable: yes

    The indexed hemisphere light's color from below.

54. `--rotate <select> <x | y | z> <degrees>`
    - Repeatable: yes

    Rotates each node a hierarchy-path pattern matches by `degrees` about an
    axis of its parent's frame. The rotation follows the node's rotation and
    holds for this render alone. The flags apply in order. A pattern matching
    no node errors. A rotation that reads right copies to the end of the
    part's `rotation` in the SDF script.

55. `--still <clip> <seconds>`
    - Default: the model at rest
    - Repeatable: no

    Poses the model `seconds` into the named clip, from `0` to the clip's end
    at its latest key. A negative time, a time past the end, and a clip the
    document lacks error, as does the flag beside `--filmstrip` or `--play`.
    The views frame the model both at rest and in the pose.

56. `--filmstrip <clip> <frames>`
    - Repeatable: no

    Poses the model at `frames` times spread evenly over the named clip, its
    start and end included, and draws them left to right. A view image
    becomes one row of frames with the default border between them, and a
    sheet one row per view and one column per time. The views and lights
    resolve once, framing the model at rest and in every frame, so the model
    moves through one fixed frame. Fewer than 2 frames error, as does a clip
    that ends at its start.

57. `--play <clip> <fps>`
    - Repeatable: no

    Plays the named clip once at `fps` frames per second into the MP4s
    `--to mp4` writes. `ffmpeg` encodes the MP4s. Frame `i` shows the pose at
    `i / fps` seconds. The last frame falls at or before the clip's end. The
    views and lights resolve once, as under `--filmstrip`.

    A missing `ffmpeg`, a frame rate below 1, a clip that ends before its
    second frame, and an odd image side error. A see-through pixel errors
    because H.264 holds no alpha. The flag errors beside `--still` or
    `--filmstrip`.

58. `--select <glob>`
    - Default: `*`, selecting every object
    - Repeatable: yes

    Chooses objects by hierarchy path, with a node path selecting its
    subtree. Unions with `--select-index`. Any explicit selector replaces the
    default, so `--select-index` alone never unions with `*`. See
    [Object selectors](../../plan/open/vxl-commands/reference/conventions.md#object-selectors).

59. `--select-index <index>`
    - Repeatable: yes

    Chooses objects by id: an integer, an `a-b` range, or `*` for every
    object. An id the document lacks errors. Unions with `--select`.

60. `--print-camera`
    - Default: off
    - Repeatable: no

    Prints each drawn view's resolved pose as its `--view-frame <view>
    world`, `--view-position`, and `--view-quaternion` flags on one line,
    after the image in the terminal.
