use crate::{DecodeVMaxPlist, DecompressLzfse, Error, Result, decompress_lzfse_or_raw};
use vmax::VMaxContentsVmaxbFile;

/// Decodes `contents*.vmaxb` bytes (an LZFSE-framed binary plist) into a
/// [`VMaxContentsVmaxbFile`] through `dependencies`.
pub fn from_contents_vmaxb_file_bytes<D: DecompressLzfse + DecodeVMaxPlist>(
    dependencies: &D,
    bytes: &[u8],
) -> Result<VMaxContentsVmaxbFile> {
    let plist_bytes = decompress_lzfse_or_raw(dependencies, bytes);
    dependencies
        .decode_contents_vmaxb(&plist_bytes)
        .map_err(Error::Plist)
}

#[cfg(all(test, feature = "impl"))]
mod tests {
    use plist::{self, Dictionary, Value, from_bytes};
    use serde::de::DeserializeOwned;
    use vmax::{
        VMaxContentsVmaxbFile, VMaxDiscarded, VMaxEmptyList, VMaxStats, VMaxTools, VMaxViewBox,
    };

    fn integer(value: i64) -> Value {
        Value::Integer(value.into())
    }

    fn integers(values: &[i64]) -> Value {
        Value::Array(values.iter().copied().map(integer).collect())
    }

    /// `T` read from the binary plist of `dictionary`, or the read's message.
    fn read<T: DeserializeOwned>(dictionary: Dictionary) -> Result<T, String> {
        let mut bytes = Vec::new();
        Value::Dictionary(dictionary)
            .to_writer_binary(&mut bytes)
            .unwrap();
        from_bytes(&bytes).map_err(|error| error.to_string())
    }

    /// A contents dictionary holding its required per-object camera and
    /// `entries`.
    fn contents<const N: usize>(entries: [(&str, Value); N]) -> Dictionary {
        let camera = ("cam", Value::Dictionary(Dictionary::new()));
        Dictionary::from_iter([camera].into_iter().chain(entries))
    }

    /// Fresh tool settings as a plist dictionary, around a small work area.
    fn fresh_tools() -> Dictionary {
        let tools = VMaxTools::fresh(VMaxViewBox {
            min: [8, 10, 0],
            max: [23, 21, 7],
            flat: None,
        });
        let mut bytes = Vec::new();
        plist::to_writer_binary(&mut bytes, &tools).unwrap();
        from_bytes(&bytes).unwrap()
    }

    /// Current Voxel Max adds derived caches to chunk stats, which read beside
    /// the authoritative bounds and count: position sums, and the voxels
    /// inside the work area, here from a save whose work area hides 4 of 9
    /// voxels.
    #[test]
    fn reads_stats_with_current_caches() {
        let stats: VMaxStats = read(Dictionary::from_iter([
            ("min", integers(&[0, 8192, 0, 8192])),
            ("count", integer(9)),
            ("psum", integers(&[1, 2, 3])),
            ("spsum", integers(&[4, 5, 6])),
            ("psv", integer(1)),
            ("emax", integers(&[72, 9362, 0, 9434])),
            ("ecnt", integer(5)),
        ]))
        .unwrap();

        assert_eq!((stats.min, stats.count), (vec![0, 8192, 0, 8192], 9));
        assert_eq!(
            (stats.psum, stats.spsum, stats.psv),
            (Some(vec![1, 2, 3]), Some(vec![4, 5, 6]), Some(1))
        );
        assert_eq!(
            (stats.emax, stats.ecnt),
            (Some(vec![72, 9362, 0, 9434]), Some(5))
        );
    }

    /// A key the model does not name is an error, so a newer Voxel Max key
    /// surfaces instead of reading silently.
    #[test]
    fn rejects_unknown_keys() {
        let mut tools = fresh_tools();
        tools.insert("zz".to_owned(), integer(1));

        for error in [
            read::<VMaxStats>(Dictionary::from_iter([("zz", integer(1))])).unwrap_err(),
            read::<VMaxTools>(tools).unwrap_err(),
            read::<VMaxContentsVmaxbFile>(contents([("zz", integer(1))])).unwrap_err(),
        ] {
            assert!(error.contains("zz"), "{error}");
        }
    }

    /// The brush palette, editor state, and the `bbr` list current Voxel Max
    /// writes empty both read, keep nothing, and are never written.
    #[test]
    fn reads_and_discards_the_brush_palette_and_an_empty_bbr_list() {
        let brush = Dictionary::from_iter([("name", Value::String("Default".to_owned()))]);
        let contents: VMaxContentsVmaxbFile = read(contents([
            ("brush", Value::Dictionary(brush)),
            ("bbr", Value::Array(Vec::new())),
        ]))
        .unwrap();

        assert_eq!(
            (contents.brush, contents.bbr),
            (Some(VMaxDiscarded), Some(VMaxEmptyList))
        );
        let mut written = Vec::new();
        plist::to_writer_binary(&mut written, &contents).unwrap();
        let written: Dictionary = from_bytes(&written).unwrap();
        assert!(!written.contains_key("brush") && !written.contains_key("bbr"));
    }

    /// A `bbr` list with entries is an error until the model knows what they
    /// hold.
    #[test]
    fn rejects_a_bbr_list_with_entries() {
        let error = read::<VMaxContentsVmaxbFile>(contents([("bbr", integers(&[1]))])).unwrap_err();

        assert!(error.contains("not empty"), "{error}");
    }

    /// A contents file without its per-object camera is an error, since Voxel
    /// Max opens no package holding one.
    #[test]
    fn rejects_a_contents_file_without_a_camera() {
        let error = read::<VMaxContentsVmaxbFile>(Dictionary::new()).unwrap_err();

        assert!(error.contains("cam"), "{error}");
    }

    /// The tool settings read back exactly as written, work area included.
    #[test]
    fn reads_the_tool_settings_it_writes() {
        let dictionary = fresh_tools();
        assert_eq!(dictionary.len(), 22);

        let tools: VMaxTools = read(dictionary).unwrap();

        assert_eq!((tools.vp.max, tools.mi), ([23, 21, 7], 35));
    }

    /// Voxel Max opens no object whose tool settings lack part of the tool
    /// context, so a missing setting is an error.
    #[test]
    fn rejects_tool_settings_missing_a_setting() {
        let mut dictionary = fresh_tools();
        dictionary.remove("mi");

        let error = read::<VMaxTools>(dictionary).unwrap_err();

        assert!(error.contains("mi"), "{error}");
    }
}
