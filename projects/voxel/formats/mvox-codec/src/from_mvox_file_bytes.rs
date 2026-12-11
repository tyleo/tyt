use crate::{ByteReader, Chunk, Result, invalid};
use mvox::{
    MVoxCamera, MVoxColor, MVoxDict, MVoxFile, MVoxFrame, MVoxGroupNode, MVoxLayer, MVoxMaterial,
    MVoxMaterialType, MVoxModel, MVoxNodeAttributes, MVoxPalette, MVoxRenderObject, MVoxRotation,
    MVoxSceneNode, MVoxSceneNodeBody, MVoxShapeModel, MVoxShapeNode, MVoxTransformNode,
    MVoxUnknownChunk, MVoxVoxel,
};

/// The byte length of an `RGBA` chunk: 256 colors of four bytes each.
const RGBA_BYTES: usize = 256 * 4;

/// Parses the bytes of a MagicaVoxel `.vox` file into an [`MVoxFile`].
///
/// The header magic and version are read, then every chunk under the root
/// `MAIN` is dispatched into typed fields; a chunk this crate does not model is
/// preserved on [`MVoxFile::unknown_chunks`]. Parsing is bounds-checked, so a
/// truncated or malformed file is rejected with an error rather than masked.
pub fn from_mvox_file_bytes(bytes: &[u8]) -> Result<MVoxFile> {
    let mut reader = ByteReader::new(bytes);

    let magic = reader.read_array::<4>()?;
    if magic != *b"VOX " {
        return Err(invalid(format!(
            "not a .vox file: expected magic \"VOX \", found {magic:?}"
        )));
    }
    let version = reader.read_u32()?;

    let main = read_chunk(&mut reader)?;
    if main.id != *b"MAIN" {
        return Err(invalid(format!(
            "expected a MAIN chunk, found {:?}",
            main.id
        )));
    }

    let mut file = MVoxFile {
        version,
        ..Default::default()
    };
    let mut children = ByteReader::new(main.children);
    // A SIZE chunk announces the model its following XYZI chunk fills.
    let mut pending_size: Option<[u32; 3]> = None;
    // PACK, when present, redundantly states the model count; it is validated
    // against the SIZE/XYZI pairs and otherwise discarded.
    let mut pack_count: Option<u32> = None;

    while !children.is_empty() {
        let chunk = read_chunk(&mut children)?;
        let mut content = ByteReader::new(chunk.content);
        // Content-based chunks must consume their whole content region; the
        // slice-validated (RGBA / IMAP) and verbatim (unknown) chunks opt out.
        let mut exhaustive = true;
        match &chunk.id {
            b"PACK" => pack_count = Some(content.read_u32()?),

            b"SIZE" => {
                if pending_size.is_some() {
                    return Err(invalid(
                        "two SIZE chunks without an intervening XYZI chunk".to_owned(),
                    ));
                }
                pending_size = Some([
                    content.read_u32()?,
                    content.read_u32()?,
                    content.read_u32()?,
                ]);
            }

            b"XYZI" => {
                let size = pending_size.take().ok_or_else(|| {
                    invalid("XYZI chunk without a preceding SIZE chunk".to_owned())
                })?;
                file.models.push(read_model(size, &mut content)?);
            }

            b"RGBA" => {
                file.palette = Some(read_rgba(chunk.content)?);
                exhaustive = false;
            }

            b"nTRN" => file.scene_nodes.push(read_transform_node(&mut content)?),

            b"nGRP" => file.scene_nodes.push(read_group_node(&mut content)?),

            b"nSHP" => file.scene_nodes.push(read_shape_node(&mut content)?),

            b"MATL" => file.materials.push(read_material(&mut content)?),

            b"LAYR" => file.layers.push(read_layer(&mut content)?),

            b"rOBJ" => file.render_objects.push(MVoxRenderObject {
                attributes: MVoxDict(content.read_dict()?),
            }),

            b"rCAM" => file.cameras.push(read_camera(&mut content)?),

            b"NOTE" => file.palette_notes = read_note(&mut content)?,

            b"IMAP" => {
                file.index_map = Some(read_imap(chunk.content)?);
                exhaustive = false;
            }

            // Any other chunk is preserved verbatim so it survives the round
            // trip. This includes the legacy MATT material chunk, which this
            // crate does not model; MATL supersedes it.
            _ => {
                file.unknown_chunks.push(MVoxUnknownChunk {
                    id: chunk.id,
                    content: chunk.content.to_vec(),
                    children: chunk.children.to_vec(),
                });
                exhaustive = false;
            }
        }
        if exhaustive && !content.is_empty() {
            return Err(invalid(format!(
                "{:?} chunk has {} unexpected trailing content bytes",
                chunk.id,
                content.remaining().len()
            )));
        }
    }

    if pending_size.is_some() {
        return Err(invalid(
            "SIZE chunk without a following XYZI chunk".to_owned(),
        ));
    }
    if let Some(count) = pack_count
        && count as usize != file.models.len()
    {
        return Err(invalid(format!(
            "PACK declares {count} models but the file has {}",
            file.models.len()
        )));
    }

    Ok(file)
}

/// Reads one chunk header and its content / child regions from `reader`,
/// advancing past the whole chunk.
fn read_chunk<'a>(reader: &mut ByteReader<'a>) -> Result<Chunk<'a>> {
    let id = reader.read_array::<4>()?;
    let content_len = reader.read_u32()? as usize;
    let children_len = reader.read_u32()? as usize;
    let content = reader.read_bytes(content_len)?;
    let children = reader.read_bytes(children_len)?;
    Ok(Chunk {
        id,
        content,
        children,
    })
}

/// Reads an `XYZI` chunk's voxels, paired with its `SIZE`.
fn read_model(size: [u32; 3], content: &mut ByteReader) -> Result<MVoxModel> {
    let count = content.read_u32()? as usize;
    // Read the whole voxel block with one bounds check, then split it into
    // four-byte voxels. A bogus count overruns the slice, so read_bytes rejects it.
    let byte_len = count.checked_mul(4).ok_or_else(|| {
        invalid(format!(
            "XYZI voxel count {count} overflows the addressable byte range"
        ))
    })?;
    let voxels = content
        .read_bytes(byte_len)?
        .as_chunks::<4>()
        .0
        .iter()
        .map(|voxel| MVoxVoxel {
            x: voxel[0],
            y: voxel[1],
            z: voxel[2],
            color_index: voxel[3],
        })
        .collect();
    Ok(MVoxModel { size, voxels })
}

/// Reads an `RGBA` chunk into a palette, undoing the on-disk index shift so file
/// color `j` lands at `colors[j + 1]`; the chunk's final color is unused.
fn read_rgba(content: &[u8]) -> Result<MVoxPalette> {
    if content.len() != RGBA_BYTES {
        return Err(invalid(format!(
            "RGBA chunk has {} bytes, expected {RGBA_BYTES}",
            content.len()
        )));
    }
    let mut colors = [MVoxColor::default(); 256];
    for index in 0..255usize {
        let offset = index * 4;
        colors[index + 1] = MVoxColor::new(
            content[offset],
            content[offset + 1],
            content[offset + 2],
            content[offset + 3],
        );
    }
    Ok(MVoxPalette { colors })
}

/// Reads an `IMAP` chunk's 256 palette-index associations. Files store these as
/// either 256 bytes or 256 little-endian `i32`s; both are accepted.
fn read_imap(content: &[u8]) -> Result<[u8; 256]> {
    match content.len() {
        256 => Ok(content.try_into().expect("length is 256")),

        1024 => {
            let mut map = [0u8; 256];
            for (index, slot) in map.iter_mut().enumerate() {
                *slot = content[index * 4];
            }
            Ok(map)
        }

        other => Err(invalid(format!(
            "IMAP chunk has {other} bytes, expected 256 or 1024"
        ))),
    }
}

/// Reads the node-attributes `DICT` shared by every scene node.
fn read_node_attributes(content: &mut ByteReader) -> Result<MVoxNodeAttributes> {
    let mut dict = content.read_dict()?;
    let name = take(&mut dict, "_name");
    let hidden = take_bool(&mut dict, "_hidden");
    Ok(MVoxNodeAttributes {
        name,
        hidden,
        extra: MVoxDict(dict),
    })
}

/// Reads one transform-node keyframe.
fn read_frame(content: &mut ByteReader) -> Result<MVoxFrame> {
    let mut dict = content.read_dict()?;
    let rotation = match take_as(&mut dict, "_r", parse_u32)? {
        Some(raw) => u8::try_from(raw)
            .ok()
            .map(MVoxRotation)
            .filter(|rotation| rotation.to_matrix().is_some())
            .ok_or_else(|| {
                invalid(format!(
                    "_r rotation {raw} is not a signed permutation byte"
                ))
            })?,

        None => MVoxRotation::IDENTITY,
    };
    let translation = take_as(&mut dict, "_t", parse_vec3i)?.unwrap_or([0, 0, 0]);
    let frame_index = take_as(&mut dict, "_f", parse_u32)?;
    Ok(MVoxFrame {
        rotation,
        translation,
        frame_index,
        extra: MVoxDict(dict),
    })
}

/// Reads an `nTRN` transform node.
fn read_transform_node(content: &mut ByteReader) -> Result<MVoxSceneNode> {
    let id = content.read_i32()?;
    let attributes = read_node_attributes(content)?;
    let child = content.read_i32()?;
    let _reserved = content.read_i32()?;
    let layer = content.read_i32()?;
    let frame_count = content.read_u32()? as usize;
    let mut frames = Vec::with_capacity(frame_count.min(content.remaining().len() / 4));
    for _ in 0..frame_count {
        frames.push(read_frame(content)?);
    }
    Ok(MVoxSceneNode {
        id,
        attributes,
        body: MVoxSceneNodeBody::Transform(MVoxTransformNode {
            child,
            layer,
            frames,
        }),
    })
}

/// Reads an `nGRP` group node.
fn read_group_node(content: &mut ByteReader) -> Result<MVoxSceneNode> {
    let id = content.read_i32()?;
    let attributes = read_node_attributes(content)?;
    let child_count = content.read_u32()? as usize;
    let mut children = Vec::with_capacity(child_count.min(content.remaining().len() / 4));
    for _ in 0..child_count {
        children.push(content.read_i32()?);
    }
    Ok(MVoxSceneNode {
        id,
        attributes,
        body: MVoxSceneNodeBody::Group(MVoxGroupNode { children }),
    })
}

/// Reads an `nSHP` shape node.
fn read_shape_node(content: &mut ByteReader) -> Result<MVoxSceneNode> {
    let id = content.read_i32()?;
    let attributes = read_node_attributes(content)?;
    let model_count = content.read_u32()? as usize;
    let mut models = Vec::with_capacity(model_count.min(content.remaining().len() / 4));
    for _ in 0..model_count {
        let model = content.read_u32()?;
        let mut dict = content.read_dict()?;
        let frame_index = take_as(&mut dict, "_f", parse_u32)?;
        models.push(MVoxShapeModel {
            model,
            frame_index,
            extra: MVoxDict(dict),
        });
    }
    Ok(MVoxSceneNode {
        id,
        attributes,
        body: MVoxSceneNodeBody::Shape(MVoxShapeNode { models }),
    })
}

/// Reads a `MATL` material.
fn read_material(content: &mut ByteReader) -> Result<MVoxMaterial> {
    let id = content.read_i32()?;
    let mut dict = content.read_dict()?;
    let material_type = take(&mut dict, "_type").map(|token| MVoxMaterialType::from_token(&token));
    let weight = take_as(&mut dict, "_weight", parse_f32)?;
    let rough = take_as(&mut dict, "_rough", parse_f32)?;
    let spec = take_as(&mut dict, "_spec", parse_f32)?;
    let ior = take_as(&mut dict, "_ior", parse_f32)?;
    let att = take_as(&mut dict, "_att", parse_f32)?;
    let flux = take_as(&mut dict, "_flux", parse_f32)?;
    Ok(MVoxMaterial {
        id,
        material_type,
        weight,
        rough,
        spec,
        ior,
        att,
        flux,
        extra: MVoxDict(dict),
    })
}

/// Reads a `LAYR` layer.
fn read_layer(content: &mut ByteReader) -> Result<MVoxLayer> {
    let id = content.read_i32()?;
    let mut dict = content.read_dict()?;
    let name = take(&mut dict, "_name");
    let hidden = take_bool(&mut dict, "_hidden");
    let _reserved = content.read_i32()?;
    Ok(MVoxLayer {
        id,
        name,
        hidden,
        extra: MVoxDict(dict),
    })
}

/// Reads an `rCAM` render camera.
fn read_camera(content: &mut ByteReader) -> Result<MVoxCamera> {
    let id = content.read_i32()?;
    let mut dict = content.read_dict()?;
    let mode = take(&mut dict, "_mode");
    let focus = take_as(&mut dict, "_focus", parse_vec3f)?;
    let angle = take_as(&mut dict, "_angle", parse_vec3f)?;
    let radius = take_as(&mut dict, "_radius", parse_i32)?;
    let frustum = take_as(&mut dict, "_frustum", parse_f32)?;
    let fov = take_as(&mut dict, "_fov", parse_i32)?;
    Ok(MVoxCamera {
        id,
        mode,
        focus,
        angle,
        radius,
        frustum,
        fov,
        extra: MVoxDict(dict),
    })
}

/// Reads a `NOTE` chunk's palette color names.
fn read_note(content: &mut ByteReader) -> Result<Vec<String>> {
    let count = content.read_u32()? as usize;
    let mut names = Vec::with_capacity(count.min(content.remaining().len() / 4));
    for _ in 0..count {
        names.push(content.read_string()?);
    }
    Ok(names)
}

/// Removes every pair whose key is `key`, returning the first such value. Taking
/// all occurrences (not just the first) keeps a modeled key from lingering in
/// the leftover `extra` dictionary when a malformed `DICT` repeats it, which
/// would otherwise re-lift onto the typed field on the next decode.
fn take(pairs: &mut Vec<(String, String)>, key: &str) -> Option<String> {
    let mut value = None;
    pairs.retain(|(pair_key, pair_value)| {
        if pair_key != key {
            return true;
        }
        if value.is_none() {
            value = Some(pair_value.clone());
        }
        false
    });
    value
}

/// [`take`], then parse the value with `parse`.
fn take_as<T>(
    pairs: &mut Vec<(String, String)>,
    key: &str,
    parse: fn(&str) -> Result<T>,
) -> Result<Option<T>> {
    take(pairs, key).map(|value| parse(&value)).transpose()
}

/// [`take`], then read the value as a `0` / `1` boolean flag.
fn take_bool(pairs: &mut Vec<(String, String)>, key: &str) -> Option<bool> {
    take(pairs, key).map(|value| parse_bool(&value))
}

/// Parses an `f32`, mapping a malformed value to an error.
fn parse_f32(value: &str) -> Result<f32> {
    value
        .trim()
        .parse()
        .map_err(|_| invalid(format!("expected a float, found {value:?}")))
}

/// Parses an `i32`, mapping a malformed value to an error.
fn parse_i32(value: &str) -> Result<i32> {
    value
        .trim()
        .parse()
        .map_err(|_| invalid(format!("expected an integer, found {value:?}")))
}

/// Parses a `u32`, mapping a malformed value to an error.
fn parse_u32(value: &str) -> Result<u32> {
    value
        .trim()
        .parse()
        .map_err(|_| invalid(format!("expected an unsigned integer, found {value:?}")))
}

/// Reads MagicaVoxel's `0` / `1` flag encoding; any value other than `"1"`
/// (including a missing key, handled by the caller) reads as `false`.
fn parse_bool(value: &str) -> bool {
    value.trim() == "1"
}

/// Parses three space-separated floats.
fn parse_vec3f(value: &str) -> Result<[f32; 3]> {
    let parts: Vec<&str> = value.split_whitespace().collect();
    let [a, b, c] = parts[..] else {
        return Err(invalid(format!("expected three floats, found {value:?}")));
    };
    Ok([parse_f32(a)?, parse_f32(b)?, parse_f32(c)?])
}

/// Parses three space-separated integers.
fn parse_vec3i(value: &str) -> Result<[i32; 3]> {
    let parts: Vec<&str> = value.split_whitespace().collect();
    let [a, b, c] = parts[..] else {
        return Err(invalid(format!("expected three integers, found {value:?}")));
    };
    Ok([parse_i32(a)?, parse_i32(b)?, parse_i32(c)?])
}

#[cfg(test)]
mod tests {
    use crate::{from_mvox_file_bytes, from_mvox_file_bytes::take, to_mvox_file_bytes};
    use mvox::{MVoxFile, MVoxRotation, MVoxSceneNodeBody, MVoxVoxel, fixtures::sample_file};

    fn pair(key: &str, value: &str) -> (String, String) {
        (key.to_owned(), value.to_owned())
    }

    #[test]
    fn round_trips_full_file() {
        let file = sample_file();
        let bytes = to_mvox_file_bytes(&file);
        let decoded = from_mvox_file_bytes(&bytes).unwrap();
        assert_eq!(decoded, file);
    }

    #[test]
    fn round_trips_empty_file() {
        let file = MVoxFile::default();
        let bytes = to_mvox_file_bytes(&file);
        assert_eq!(from_mvox_file_bytes(&bytes).unwrap(), file);
    }

    #[test]
    fn parses_hand_written_minimal_file() {
        // MAIN wrapping one SIZE + one XYZI.
        let mut xyzi = 1u32.to_le_bytes().to_vec();
        xyzi.extend_from_slice(&[0, 0, 0, 7]);
        let mut children = chunk(b"SIZE", &size_content(1, 1, 1));
        children.extend(chunk(b"XYZI", &xyzi));

        let file = from_mvox_file_bytes(&vox_file(&children)).unwrap();
        assert_eq!(file.version, 150);
        assert_eq!(file.models.len(), 1);
        assert_eq!(file.models[0].size, [1, 1, 1]);
        assert_eq!(
            file.models[0].voxels,
            vec![MVoxVoxel {
                x: 0,
                y: 0,
                z: 0,
                color_index: 7
            }]
        );
        assert!(file.palette.is_none());
    }

    #[test]
    fn rejects_bad_magic() {
        let bytes = b"XOX \x96\x00\x00\x00";
        assert!(from_mvox_file_bytes(bytes).is_err());
    }

    #[test]
    fn rejects_truncated_header() {
        assert!(from_mvox_file_bytes(b"VOX ").is_err());
        assert!(from_mvox_file_bytes(b"").is_err());
    }

    /// Wraps `children` bytes in a `VOX `/version/`MAIN` envelope.
    fn vox_file(children: &[u8]) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"VOX ");
        bytes.extend_from_slice(&150u32.to_le_bytes());
        bytes.extend_from_slice(b"MAIN");
        bytes.extend_from_slice(&0u32.to_le_bytes());
        bytes.extend_from_slice(&(children.len() as u32).to_le_bytes());
        bytes.extend_from_slice(children);
        bytes
    }

    /// A leaf chunk: id, content length, no children, then `content`.
    fn chunk(id: &[u8; 4], content: &[u8]) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(id);
        bytes.extend_from_slice(&(content.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&0u32.to_le_bytes());
        bytes.extend_from_slice(content);
        bytes
    }

    fn size_content(x: u32, y: u32, z: u32) -> Vec<u8> {
        [x, y, z].iter().flat_map(|v| v.to_le_bytes()).collect()
    }

    #[test]
    fn rejects_consecutive_size_chunks() {
        // SIZE, SIZE, XYZI: the second SIZE has no XYZI to pair the first with.
        let mut children = chunk(b"SIZE", &size_content(1, 1, 1));
        children.extend(chunk(b"SIZE", &size_content(2, 2, 2)));
        children.extend(chunk(b"XYZI", &0u32.to_le_bytes()));
        assert!(from_mvox_file_bytes(&vox_file(&children)).is_err());
    }

    #[test]
    fn rejects_trailing_content_bytes() {
        // A SIZE chunk padded with four trailing bytes is malformed.
        let mut content = size_content(1, 1, 1);
        content.extend_from_slice(&[0, 0, 0, 0]);
        assert!(from_mvox_file_bytes(&vox_file(&chunk(b"SIZE", &content))).is_err());
    }

    #[test]
    fn rejects_chunk_running_past_end() {
        // MAIN claims 100 child bytes but supplies none.
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"VOX ");
        bytes.extend_from_slice(&150u32.to_le_bytes());
        bytes.extend_from_slice(b"MAIN");
        bytes.extend_from_slice(&0u32.to_le_bytes());
        bytes.extend_from_slice(&100u32.to_le_bytes());
        assert!(from_mvox_file_bytes(&bytes).is_err());
    }

    /// A `_r` byte that is not a signed permutation is malformed.
    #[test]
    fn rejects_a_rotation_that_is_not_a_signed_permutation() {
        let mut file = sample_file();
        let MVoxSceneNodeBody::Transform(transform) = &mut file.scene_nodes[0].body else {
            panic!("the sample's first node is a transform");
        };
        transform.frames[0].rotation = MVoxRotation(0);
        assert!(from_mvox_file_bytes(&to_mvox_file_bytes(&file)).is_err());
    }

    #[test]
    fn take_removes_every_occurrence_and_returns_the_first() {
        // A repeated modeled key must not survive in the leftover `extra`.
        let mut pairs = vec![pair("_r", "4"), pair("keep", "x"), pair("_r", "105")];
        assert_eq!(take(&mut pairs, "_r"), Some("4".to_owned()));
        assert_eq!(pairs, vec![pair("keep", "x")]);
        assert_eq!(take(&mut pairs, "_r"), None);
    }
}
