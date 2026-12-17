# voxanim

Plays the clips of a voxel document. A `ClipPlayer` loops one clip and hands
each pose to a `ShowPose`.

voxanim depends on no renderer. Whatever draws the document implements
`ShowPose`, as the
[dependencies reference](../../../doc/ref/dependencies/README.md) describes.

```rust
let mut player = ClipPlayer::new(main.state(), clip_id)?;

player.advance(seconds)?;
player.show(&mut scene, main.state())?;
```
