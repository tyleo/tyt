//! The settings each bench command runs with, once its profiles and flags fill
//! them.

// Public API

mod budget_knob;
mod budget_settings;
mod desktop_gallery_settings;
mod desktop_view_settings;
mod draw_settings;
mod eyes_settings;
mod quest_gallery_settings;
mod quest_scene_settings;
mod quest_settings;
mod sky_settings;

pub use budget_knob::*;
pub use budget_settings::*;
pub use desktop_gallery_settings::*;
pub use desktop_view_settings::*;
pub use draw_settings::*;
pub use eyes_settings::*;
pub use quest_gallery_settings::*;
pub use quest_scene_settings::*;
pub use quest_settings::*;
pub use sky_settings::*;
