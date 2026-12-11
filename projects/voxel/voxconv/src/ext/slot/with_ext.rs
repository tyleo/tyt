use crate::{
    Error, Result,
    ext::{VoxconvExt, VoxconvVoxMain, ext_from_vox_value, push_slots},
};
use serde::de::DeserializeOwned;
use std::result::Result as StdResult;
use voxcore::VoxMain;

/// The state a write in a format encodes: `main` carrying the format's ext
/// `E`. A box holding an `E` gives it as it is. Any other box encodes to its
/// Voxel Json `ext` block slots, and the slot under `key` decodes. A box with
/// no such slot, such as another format's ext, is dropped, and `synthesize`
/// builds the format's state from the bare scene.
pub fn with_ext<E, FormatError>(
    key: &str,
    main: VoxconvVoxMain,
    synthesize: impl FnOnce(VoxMain) -> StdResult<VoxMain<E>, FormatError>,
) -> Result<VoxMain<E>>
where
    E: VoxconvExt + Clone + DeserializeOwned,
    Error: From<FormatError>,
{
    let boxed = main.ext().as_ref();

    let ext = match boxed.downcast_ref::<E>() {
        Some(ext) => Some(ext.clone()),

        None => {
            let mut slots = Vec::new();

            push_slots(boxed, &mut slots)?;

            slots
                .iter()
                .find(|slot| slot.key == key)
                .map(|slot| ext_from_vox_value(&slot.value))
                .transpose()?
        }
    };

    let main = main.take_ext().main;

    Ok(match ext {
        Some(ext) => main.put_ext(ext),
        None => synthesize(main)?,
    })
}
