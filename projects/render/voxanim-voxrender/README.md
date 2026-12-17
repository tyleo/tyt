# voxanim-voxrender

Shows the clips voxanim plays in voxrender's scenes and in voxrender-wgpu's
views. voxanim and the renderers don't depend on each other. Each target here
implements voxanim's `ShowPose`:

1. `ScenePose` moves the placements of a `RenderScene` that
   `RenderScene::from_vox_main` built
2. `wgpu::ViewPose` moves the placements of a `BoxView`

The `wgpu` feature gates the `wgpu` module. Its `AnimatedModel` loads a model
with what moves the model's placements.

Each target turns a pose into placements through voxrender's
`posed_placements`. A pose that shows a flipbook frame or drives a material
errors.
