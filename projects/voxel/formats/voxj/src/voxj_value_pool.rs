use crate::{VoxjPaletteTrackValue, VoxjValue};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// The largest magnitude an int value may carry: `2^53 - 1`, the widest span a
/// consumer reading numbers as doubles keeps exact.
const MAX_INT_MAGNITUDE: i64 = (1 << 53) - 1;

/// A shared pool of values that all have the same type. Palettes reference a
/// pool by index, then index into its values.
///
/// The wire shape is `{ "kind", "values" }`. The kind names the type of the
/// values. A bad value, an unknown kind, or an unknown key fails to parse.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(
        tag = "kind",
        content = "values",
        rename_all = "kebab-case",
        deny_unknown_fields
    )
)]
pub enum VoxjValuePool {
    /// Boolean values.
    Bool(Vec<bool>),

    /// Float values: finite numbers, with the infinities spelled by the
    /// `"inf"` and `"-inf"` sentinels.
    Float(#[cfg_attr(feature = "serde", serde(with = "values::float"))] Vec<f64>),

    /// Int values: integer-spelled, magnitude at most `2^53 - 1`.
    Int(#[cfg_attr(feature = "serde", serde(with = "values::int"))] Vec<i64>),

    /// Arbitrary JSON values, including `null`.
    Json(Vec<VoxjValue>),

    /// String values.
    String(Vec<String>),

    /// Two-component float vectors.
    #[cfg_attr(feature = "serde", serde(rename = "vec-2-float"))]
    Vec2Float(#[cfg_attr(feature = "serde", serde(with = "values::float::array"))] Vec<[f64; 2]>),

    /// Two-component int vectors.
    #[cfg_attr(feature = "serde", serde(rename = "vec-2-int"))]
    Vec2Int(#[cfg_attr(feature = "serde", serde(with = "values::int::array"))] Vec<[i64; 2]>),

    /// Three-component float vectors.
    #[cfg_attr(feature = "serde", serde(rename = "vec-3-float"))]
    Vec3Float(#[cfg_attr(feature = "serde", serde(with = "values::float::array"))] Vec<[f64; 3]>),

    /// Three-component int vectors.
    #[cfg_attr(feature = "serde", serde(rename = "vec-3-int"))]
    Vec3Int(#[cfg_attr(feature = "serde", serde(with = "values::int::array"))] Vec<[i64; 3]>),

    /// Four-component float vectors.
    #[cfg_attr(feature = "serde", serde(rename = "vec-4-float"))]
    Vec4Float(#[cfg_attr(feature = "serde", serde(with = "values::float::array"))] Vec<[f64; 4]>),

    /// Four-component int vectors.
    #[cfg_attr(feature = "serde", serde(rename = "vec-4-int"))]
    Vec4Int(#[cfg_attr(feature = "serde", serde(with = "values::int::array"))] Vec<[i64; 4]>),
}

impl VoxjValuePool {
    /// The number of values in the pool. A palette's indices into it must fall
    /// in `[0, len)`.
    pub fn len(&self) -> usize {
        match self {
            VoxjValuePool::Bool(values) => values.len(),
            VoxjValuePool::Float(values) => values.len(),
            VoxjValuePool::Int(values) => values.len(),
            VoxjValuePool::Json(values) => values.len(),
            VoxjValuePool::String(values) => values.len(),
            VoxjValuePool::Vec2Float(values) => values.len(),
            VoxjValuePool::Vec2Int(values) => values.len(),
            VoxjValuePool::Vec3Float(values) => values.len(),
            VoxjValuePool::Vec3Int(values) => values.len(),
            VoxjValuePool::Vec4Float(values) => values.len(),
            VoxjValuePool::Vec4Int(values) => values.len(),
        }
    }

    /// Whether the value pool holds no values.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Reads a palette track's `values` as values of this pool's kind. Errors
    /// with the index of the first value that does not fit the kind.
    pub fn read_palette_track_values(
        &self,
        values: &[VoxjPaletteTrackValue],
    ) -> Result<VoxjValuePool, usize> {
        Ok(match self {
            VoxjValuePool::Bool(_) => VoxjValuePool::Bool(read_each(values, read_bool)?),

            VoxjValuePool::Float(_) => VoxjValuePool::Float(read_each(values, read_float)?),

            VoxjValuePool::Int(_) => VoxjValuePool::Int(read_each(values, read_int)?),

            VoxjValuePool::Json(_) => {
                VoxjValuePool::Json(values.iter().map(json_from_track_value).collect())
            }

            VoxjValuePool::String(_) => VoxjValuePool::String(read_each(values, read_text)?),

            VoxjValuePool::Vec2Float(_) => {
                VoxjValuePool::Vec2Float(read_each(values, |value| read_array(value, read_float))?)
            }

            VoxjValuePool::Vec2Int(_) => {
                VoxjValuePool::Vec2Int(read_each(values, |value| read_array(value, read_int))?)
            }

            VoxjValuePool::Vec3Float(_) => {
                VoxjValuePool::Vec3Float(read_each(values, |value| read_array(value, read_float))?)
            }

            VoxjValuePool::Vec3Int(_) => {
                VoxjValuePool::Vec3Int(read_each(values, |value| read_array(value, read_int))?)
            }

            VoxjValuePool::Vec4Float(_) => {
                VoxjValuePool::Vec4Float(read_each(values, |value| read_array(value, read_float))?)
            }

            VoxjValuePool::Vec4Int(_) => {
                VoxjValuePool::Vec4Int(read_each(values, |value| read_array(value, read_int))?)
            }
        })
    }

    /// The pool's values as a palette track writes them, the inverse of
    /// [`read_palette_track_values`](Self::read_palette_track_values).
    pub fn to_palette_track_values(&self) -> Vec<VoxjPaletteTrackValue> {
        match self {
            VoxjValuePool::Bool(values) => values
                .iter()
                .map(|&flag| VoxjPaletteTrackValue::Bool(flag))
                .collect(),

            VoxjValuePool::Float(values) => {
                values.iter().map(|&value| float_value(value)).collect()
            }

            VoxjValuePool::Int(values) => values
                .iter()
                .map(|&value| VoxjPaletteTrackValue::Int(value))
                .collect(),

            VoxjValuePool::Json(values) => values.iter().map(track_value_from_json).collect(),

            VoxjValuePool::String(values) => values
                .iter()
                .cloned()
                .map(VoxjPaletteTrackValue::Text)
                .collect(),

            VoxjValuePool::Vec2Float(values) => array_values(values, float_value),

            VoxjValuePool::Vec2Int(values) => array_values(values, VoxjPaletteTrackValue::Int),

            VoxjValuePool::Vec3Float(values) => array_values(values, float_value),

            VoxjValuePool::Vec3Int(values) => array_values(values, VoxjPaletteTrackValue::Int),

            VoxjValuePool::Vec4Float(values) => array_values(values, float_value),

            VoxjValuePool::Vec4Int(values) => array_values(values, VoxjPaletteTrackValue::Int),
        }
    }
}

/// Reads each of `values` through `read`. Errors with the index of the first
/// value `read` rejects.
fn read_each<T>(
    values: &[VoxjPaletteTrackValue],
    read: impl Fn(&VoxjPaletteTrackValue) -> Option<T>,
) -> Result<Vec<T>, usize> {
    values
        .iter()
        .enumerate()
        .map(|(index, value)| read(value).ok_or(index))
        .collect()
}

fn read_bool(value: &VoxjPaletteTrackValue) -> Option<bool> {
    match value {
        VoxjPaletteTrackValue::Bool(flag) => Some(*flag),
        _ => None,
    }
}

fn read_text(value: &VoxjPaletteTrackValue) -> Option<String> {
    match value {
        VoxjPaletteTrackValue::Text(text) => Some(text.clone()),
        _ => None,
    }
}

/// A float value: a number, `"inf"`, or `"-inf"`.
fn read_float(value: &VoxjPaletteTrackValue) -> Option<f64> {
    match value {
        VoxjPaletteTrackValue::Int(number) => Some(*number as f64),
        VoxjPaletteTrackValue::Float(number) => Some(*number),
        VoxjPaletteTrackValue::Text(text) if text == "inf" => Some(f64::INFINITY),
        VoxjPaletteTrackValue::Text(text) if text == "-inf" => Some(f64::NEG_INFINITY),
        _ => None,
    }
}

fn read_int(value: &VoxjPaletteTrackValue) -> Option<i64> {
    match value {
        VoxjPaletteTrackValue::Int(number) if number.abs() <= MAX_INT_MAGNITUDE => Some(*number),
        _ => None,
    }
}

/// An array of exactly `N` components, each read through `read`.
fn read_array<T: Copy + Default, const N: usize>(
    value: &VoxjPaletteTrackValue,
    read: fn(&VoxjPaletteTrackValue) -> Option<T>,
) -> Option<[T; N]> {
    let VoxjPaletteTrackValue::Array(items) = value else {
        return None;
    };

    if items.len() != N {
        return None;
    }

    let mut components = [T::default(); N];

    for (component, item) in components.iter_mut().zip(items) {
        *component = read(item)?;
    }

    Some(components)
}

fn json_from_track_value(value: &VoxjPaletteTrackValue) -> VoxjValue {
    match value {
        VoxjPaletteTrackValue::Bool(flag) => VoxjValue::Bool(*flag),

        VoxjPaletteTrackValue::Int(number) => VoxjValue::Number(*number as f64),

        VoxjPaletteTrackValue::Float(number) => VoxjValue::Number(*number),

        VoxjPaletteTrackValue::Text(text) => VoxjValue::Text(text.clone()),

        VoxjPaletteTrackValue::Array(items) => {
            VoxjValue::Array(items.iter().map(json_from_track_value).collect())
        }

        VoxjPaletteTrackValue::Object(object) => VoxjValue::Object(object.clone()),

        VoxjPaletteTrackValue::Null => VoxjValue::Null,
    }
}

fn track_value_from_json(value: &VoxjValue) -> VoxjPaletteTrackValue {
    match value {
        VoxjValue::Bool(flag) => VoxjPaletteTrackValue::Bool(*flag),

        VoxjValue::Number(number) => number_value(*number),

        VoxjValue::Text(text) => VoxjPaletteTrackValue::Text(text.clone()),

        VoxjValue::Array(items) => {
            VoxjPaletteTrackValue::Array(items.iter().map(track_value_from_json).collect())
        }

        VoxjValue::Object(object) => VoxjPaletteTrackValue::Object(object.clone()),

        VoxjValue::Null => VoxjPaletteTrackValue::Null,
    }
}

/// A float value, an infinity as its sentinel.
fn float_value(value: f64) -> VoxjPaletteTrackValue {
    if value == f64::INFINITY {
        VoxjPaletteTrackValue::Text("inf".to_owned())
    } else if value == f64::NEG_INFINITY {
        VoxjPaletteTrackValue::Text("-inf".to_owned())
    } else {
        number_value(value)
    }
}

/// A number, spelled as an integer when integral so `1` does not write as
/// `1.0`. The exclusive bound admits exactly the integral values an `as` cast
/// carries.
fn number_value(value: f64) -> VoxjPaletteTrackValue {
    if value.fract() == 0.0 && value >= i64::MIN as f64 && value < i64::MAX as f64 {
        VoxjPaletteTrackValue::Int(value as i64)
    } else {
        VoxjPaletteTrackValue::Float(value)
    }
}

/// Each vector as an array of its components, each written through `write`.
fn array_values<T: Copy, const N: usize>(
    values: &[[T; N]],
    write: fn(T) -> VoxjPaletteTrackValue,
) -> Vec<VoxjPaletteTrackValue> {
    values
        .iter()
        .map(|value| {
            VoxjPaletteTrackValue::Array(value.iter().map(|&component| write(component)).collect())
        })
        .collect()
}

/// Serde for the numeric `values` payloads.
#[cfg(feature = "serde")]
mod values {
    /// The `float` payload forms.
    pub mod float {
        use serde::{
            Deserialize, Deserializer, Serialize, Serializer,
            de::{Error as DeError, Unexpected, Visitor},
            ser::Error as SerError,
        };
        use std::fmt::{Formatter, Result as FmtResult};

        /// Serializes a `float` value pool payload: an infinity as its `"inf"`
        /// or `"-inf"` sentinel, an integral number as a JSON integer so `1`
        /// does not round-trip as `1.0`, and NaN as an error because JSON has
        /// no NaN.
        pub fn serialize<S>(values: &[f64], serializer: S) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            serializer.collect_seq(values.iter().map(|&value| FloatValue(value)))
        }

        /// Deserializes a `float` value pool payload: each value a finite
        /// number, `"inf"`, or `"-inf"`.
        pub fn deserialize<'de, D>(deserializer: D) -> Result<Vec<f64>, D::Error>
        where
            D: Deserializer<'de>,
        {
            let values = Vec::<FloatValue>::deserialize(deserializer)?;
            Ok(values.into_iter().map(|FloatValue(value)| value).collect())
        }

        /// One float value on the wire.
        struct FloatValue(f64);

        impl Serialize for FloatValue {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: Serializer,
            {
                let value = self.0;
                if value.is_nan() {
                    Err(SerError::custom("float value must not be NaN"))
                } else if value == f64::INFINITY {
                    serializer.serialize_str("inf")
                } else if value == f64::NEG_INFINITY {
                    serializer.serialize_str("-inf")
                } else if value.fract() == 0.0
                    && value >= i64::MIN as f64
                    && value < i64::MAX as f64
                {
                    // `i64::MAX as f64` rounds up to `2^63`, so the exclusive
                    // bound admits exactly the integral values an `as` cast
                    // converts losslessly.
                    serializer.serialize_i64(value as i64)
                } else {
                    serializer.serialize_f64(value)
                }
            }
        }

        impl<'de> Deserialize<'de> for FloatValue {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: Deserializer<'de>,
            {
                deserializer.deserialize_any(FloatValueVisitor)
            }
        }

        struct FloatValueVisitor;

        impl Visitor<'_> for FloatValueVisitor {
            type Value = FloatValue;

            fn expecting(&self, formatter: &mut Formatter) -> FmtResult {
                formatter.write_str("a finite number, \"inf\", or \"-inf\"")
            }

            fn visit_i64<E>(self, value: i64) -> Result<FloatValue, E>
            where
                E: DeError,
            {
                Ok(FloatValue(value as f64))
            }

            fn visit_u64<E>(self, value: u64) -> Result<FloatValue, E>
            where
                E: DeError,
            {
                Ok(FloatValue(value as f64))
            }

            fn visit_f64<E>(self, value: f64) -> Result<FloatValue, E>
            where
                E: DeError,
            {
                if value.is_finite() {
                    Ok(FloatValue(value))
                } else {
                    Err(E::invalid_value(Unexpected::Float(value), &self))
                }
            }

            fn visit_str<E>(self, value: &str) -> Result<FloatValue, E>
            where
                E: DeError,
            {
                match value {
                    "inf" => Ok(FloatValue(f64::INFINITY)),
                    "-inf" => Ok(FloatValue(f64::NEG_INFINITY)),
                    _ => Err(E::invalid_value(Unexpected::Str(value), &self)),
                }
            }
        }

        /// The `vec-*-float` payload forms: each value an array of exactly
        /// `N` float values.
        pub mod array {
            use crate::voxj_value_pool::values::float::FloatValue;
            use serde::{
                Deserialize, Deserializer, Serialize, Serializer,
                de::{Error as DeError, IgnoredAny, SeqAccess, Visitor},
                ser::SerializeTuple,
            };
            use std::fmt::{Formatter, Result as FmtResult};

            /// Serializes a `vec-*-float` value pool payload.
            pub fn serialize<S, const N: usize>(
                values: &[[f64; N]],
                serializer: S,
            ) -> Result<S::Ok, S::Error>
            where
                S: Serializer,
            {
                serializer.collect_seq(values.iter().map(|&value| FloatArray(value)))
            }

            /// Deserializes a `vec-*-float` value pool payload.
            pub fn deserialize<'de, D, const N: usize>(
                deserializer: D,
            ) -> Result<Vec<[f64; N]>, D::Error>
            where
                D: Deserializer<'de>,
            {
                let values = Vec::<FloatArray<N>>::deserialize(deserializer)?;
                Ok(values.into_iter().map(|FloatArray(value)| value).collect())
            }

            /// One float vector on the wire.
            struct FloatArray<const N: usize>([f64; N]);

            impl<const N: usize> Serialize for FloatArray<N> {
                fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
                where
                    S: Serializer,
                {
                    let mut tuple = serializer.serialize_tuple(N)?;
                    for &component in &self.0 {
                        tuple.serialize_element(&FloatValue(component))?;
                    }
                    tuple.end()
                }
            }

            impl<'de, const N: usize> Deserialize<'de> for FloatArray<N> {
                fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
                where
                    D: Deserializer<'de>,
                {
                    deserializer.deserialize_tuple(N, FloatArrayVisitor)
                }
            }

            struct FloatArrayVisitor<const N: usize>;

            impl<'de, const N: usize> Visitor<'de> for FloatArrayVisitor<N> {
                type Value = FloatArray<N>;

                fn expecting(&self, formatter: &mut Formatter) -> FmtResult {
                    write!(formatter, "an array of exactly {N} float values")
                }

                fn visit_seq<A>(self, mut seq: A) -> Result<FloatArray<N>, A::Error>
                where
                    A: SeqAccess<'de>,
                {
                    let mut values = [0.0; N];
                    for (index, slot) in values.iter_mut().enumerate() {
                        let Some(FloatValue(value)) = seq.next_element()? else {
                            return Err(A::Error::invalid_length(index, &self));
                        };
                        *slot = value;
                    }
                    if seq.next_element::<IgnoredAny>()?.is_some() {
                        return Err(A::Error::invalid_length(N + 1, &self));
                    }
                    Ok(FloatArray(values))
                }
            }
        }
    }

    /// The `int` payload forms.
    pub mod int {
        use crate::voxj_value_pool::MAX_INT_MAGNITUDE;
        use serde::{
            Deserialize, Deserializer, Serialize, Serializer,
            de::{Error as DeError, Unexpected, Visitor},
            ser::Error as SerError,
        };
        use std::fmt::{Formatter, Result as FmtResult};

        /// Serializes an `int` value pool payload, erroring on a value beyond
        /// `2^53 - 1` in magnitude.
        pub fn serialize<S>(values: &[i64], serializer: S) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            serializer.collect_seq(values.iter().map(|&value| IntValue(value)))
        }

        /// Deserializes an `int` value pool payload: each value
        /// integer-spelled with magnitude at most `2^53 - 1`.
        pub fn deserialize<'de, D>(deserializer: D) -> Result<Vec<i64>, D::Error>
        where
            D: Deserializer<'de>,
        {
            let values = Vec::<IntValue>::deserialize(deserializer)?;
            Ok(values.into_iter().map(|IntValue(value)| value).collect())
        }

        /// One int value on the wire.
        struct IntValue(i64);

        impl Serialize for IntValue {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: Serializer,
            {
                if (-MAX_INT_MAGNITUDE..=MAX_INT_MAGNITUDE).contains(&self.0) {
                    serializer.serialize_i64(self.0)
                } else {
                    Err(SerError::custom(
                        "int value magnitude must be at most 2^53 - 1",
                    ))
                }
            }
        }

        impl<'de> Deserialize<'de> for IntValue {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: Deserializer<'de>,
            {
                deserializer.deserialize_any(IntValueVisitor)
            }
        }

        /// Reads a JSON number spelled as an integer; a fractional or
        /// exponent spelling arrives as a float and rejects.
        struct IntValueVisitor;

        impl Visitor<'_> for IntValueVisitor {
            type Value = IntValue;

            fn expecting(&self, formatter: &mut Formatter) -> FmtResult {
                formatter.write_str("an integer with magnitude at most 2^53 - 1")
            }

            fn visit_i64<E>(self, value: i64) -> Result<IntValue, E>
            where
                E: DeError,
            {
                if (-MAX_INT_MAGNITUDE..=MAX_INT_MAGNITUDE).contains(&value) {
                    Ok(IntValue(value))
                } else {
                    Err(E::invalid_value(Unexpected::Signed(value), &self))
                }
            }

            fn visit_u64<E>(self, value: u64) -> Result<IntValue, E>
            where
                E: DeError,
            {
                if value <= MAX_INT_MAGNITUDE as u64 {
                    Ok(IntValue(value as i64))
                } else {
                    Err(E::invalid_value(Unexpected::Unsigned(value), &self))
                }
            }

            fn visit_f64<E>(self, value: f64) -> Result<IntValue, E>
            where
                E: DeError,
            {
                Err(E::invalid_value(Unexpected::Float(value), &self))
            }
        }

        /// The `vec-*-int` payload forms: each value an array of exactly `N`
        /// int values.
        pub mod array {
            use crate::voxj_value_pool::values::int::IntValue;
            use serde::{
                Deserialize, Deserializer, Serialize, Serializer,
                de::{Error as DeError, IgnoredAny, SeqAccess, Visitor},
                ser::SerializeTuple,
            };
            use std::fmt::{Formatter, Result as FmtResult};

            /// Serializes a `vec-*-int` value pool payload.
            pub fn serialize<S, const N: usize>(
                values: &[[i64; N]],
                serializer: S,
            ) -> Result<S::Ok, S::Error>
            where
                S: Serializer,
            {
                serializer.collect_seq(values.iter().map(|&value| IntArray(value)))
            }

            /// Deserializes a `vec-*-int` value pool payload.
            pub fn deserialize<'de, D, const N: usize>(
                deserializer: D,
            ) -> Result<Vec<[i64; N]>, D::Error>
            where
                D: Deserializer<'de>,
            {
                let values = Vec::<IntArray<N>>::deserialize(deserializer)?;
                Ok(values.into_iter().map(|IntArray(value)| value).collect())
            }

            /// One int vector on the wire.
            struct IntArray<const N: usize>([i64; N]);

            impl<const N: usize> Serialize for IntArray<N> {
                fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
                where
                    S: Serializer,
                {
                    let mut tuple = serializer.serialize_tuple(N)?;
                    for &component in &self.0 {
                        tuple.serialize_element(&IntValue(component))?;
                    }
                    tuple.end()
                }
            }

            impl<'de, const N: usize> Deserialize<'de> for IntArray<N> {
                fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
                where
                    D: Deserializer<'de>,
                {
                    deserializer.deserialize_tuple(N, IntArrayVisitor)
                }
            }

            struct IntArrayVisitor<const N: usize>;

            impl<'de, const N: usize> Visitor<'de> for IntArrayVisitor<N> {
                type Value = IntArray<N>;

                fn expecting(&self, formatter: &mut Formatter) -> FmtResult {
                    write!(formatter, "an array of exactly {N} int values")
                }

                fn visit_seq<A>(self, mut seq: A) -> Result<IntArray<N>, A::Error>
                where
                    A: SeqAccess<'de>,
                {
                    let mut values = [0; N];
                    for (index, slot) in values.iter_mut().enumerate() {
                        let Some(IntValue(value)) = seq.next_element()? else {
                            return Err(A::Error::invalid_length(index, &self));
                        };
                        *slot = value;
                    }
                    if seq.next_element::<IgnoredAny>()?.is_some() {
                        return Err(A::Error::invalid_length(N + 1, &self));
                    }
                    Ok(IntArray(values))
                }
            }
        }
    }
}

#[cfg(all(test, feature = "serde"))]
mod tests {
    use crate::{VoxjPaletteTrackValue, VoxjValue, VoxjValuePool};
    use serde_json::json;

    #[test]
    fn every_kind_round_trips_the_wire_shape() {
        for (value_pool, wire) in [
            (
                VoxjValuePool::Bool(vec![true, false]),
                json!({ "kind": "bool", "values": [true, false] }),
            ),
            (
                VoxjValuePool::Float(vec![0.0, 0.5]),
                json!({ "kind": "float", "values": [0, 0.5] }),
            ),
            (
                VoxjValuePool::Int(vec![0, 128]),
                json!({ "kind": "int", "values": [0, 128] }),
            ),
            (
                VoxjValuePool::Json(vec![VoxjValue::Null, VoxjValue::Number(3.0)]),
                json!({ "kind": "json", "values": [null, 3] }),
            ),
            (
                VoxjValuePool::String(vec!["low".to_owned(), "high".to_owned()]),
                json!({ "kind": "string", "values": ["low", "high"] }),
            ),
            (
                VoxjValuePool::Vec2Float(vec![[0.25, 0.75]]),
                json!({ "kind": "vec-2-float", "values": [[0.25, 0.75]] }),
            ),
            (
                VoxjValuePool::Vec2Int(vec![[3, 7]]),
                json!({ "kind": "vec-2-int", "values": [[3, 7]] }),
            ),
            (
                VoxjValuePool::Vec3Float(vec![[0.0, 0.0, 1.0], [1.0, 0.0, 0.0]]),
                json!({ "kind": "vec-3-float", "values": [[0, 0, 1], [1, 0, 0]] }),
            ),
            (
                VoxjValuePool::Vec3Int(vec![[3, 7, 1]]),
                json!({ "kind": "vec-3-int", "values": [[3, 7, 1]] }),
            ),
            (
                VoxjValuePool::Vec4Float(vec![[1.0, 0.0, 0.0, 1.0]]),
                json!({ "kind": "vec-4-float", "values": [[1, 0, 0, 1]] }),
            ),
            (
                VoxjValuePool::Vec4Int(vec![[3, 7, 1, 0]]),
                json!({ "kind": "vec-4-int", "values": [[3, 7, 1, 0]] }),
            ),
        ] {
            assert_eq!(serde_json::to_value(&value_pool).unwrap(), wire);
            assert_eq!(
                serde_json::from_value::<VoxjValuePool>(wire).unwrap(),
                value_pool
            );
        }
    }

    #[test]
    fn float_sentinels_round_trip() {
        for (value_pool, wire) in [
            (
                VoxjValuePool::Float(vec![f64::INFINITY, f64::NEG_INFINITY, 0.5]),
                json!({ "kind": "float", "values": ["inf", "-inf", 0.5] }),
            ),
            (
                VoxjValuePool::Vec3Float(vec![[0.0, f64::INFINITY, f64::NEG_INFINITY]]),
                json!({ "kind": "vec-3-float", "values": [[0, "inf", "-inf"]] }),
            ),
        ] {
            assert_eq!(serde_json::to_value(&value_pool).unwrap(), wire);
            assert_eq!(
                serde_json::from_value::<VoxjValuePool>(wire).unwrap(),
                value_pool
            );
        }
    }

    #[test]
    fn values_first_wire_order_parses() {
        let value_pool: VoxjValuePool =
            serde_json::from_str(r#"{"values":["inf",2.5],"kind":"float"}"#).unwrap();
        assert_eq!(value_pool, VoxjValuePool::Float(vec![f64::INFINITY, 2.5]));
    }

    #[test]
    fn nan_errors_on_write() {
        assert!(serde_json::to_value(VoxjValuePool::Float(vec![f64::NAN])).is_err());
        assert!(serde_json::to_value(VoxjValuePool::Vec2Float(vec![[0.0, f64::NAN]])).is_err());
    }

    // These three values mis-parse by one ULP without serde_json's
    // float_roundtrip feature, so this round trip proves the manifest
    // carries it.
    #[test]
    fn seventeen_digit_floats_round_trip_through_text() {
        let text = concat!(
            r#"{"kind":"float","values":"#,
            "[0.0009105809506465125,0.21586050011389926,0.9734452903984125]}",
        );
        let value_pool: VoxjValuePool = serde_json::from_str(text).unwrap();
        assert_eq!(serde_json::to_string(&value_pool).unwrap(), text);
    }

    #[test]
    fn int_values_beyond_the_cap_reject() {
        let max_magnitude: i64 = (1 << 53) - 1;
        for values in [
            json!([max_magnitude + 1]),
            json!([-max_magnitude - 1]),
            json!([u64::MAX]),
        ] {
            let wire = json!({ "kind": "int", "values": values });
            assert!(serde_json::from_value::<VoxjValuePool>(wire).is_err());
        }
        for values in [json!([max_magnitude]), json!([-max_magnitude])] {
            let wire = json!({ "kind": "int", "values": values });
            assert!(serde_json::from_value::<VoxjValuePool>(wire).is_ok());
        }
        let wire = json!({ "kind": "vec-2-int", "values": [[0, max_magnitude + 1]] });
        assert!(serde_json::from_value::<VoxjValuePool>(wire).is_err());
        assert!(serde_json::to_value(VoxjValuePool::Int(vec![max_magnitude + 1])).is_err());
    }

    #[test]
    fn non_integer_int_spellings_reject() {
        for values in ["[3.0]", "[3e0]", r#"["inf"]"#, r#"["-inf"]"#] {
            let text = format!(r#"{{"kind":"int","values":{values}}}"#);
            assert!(serde_json::from_str::<VoxjValuePool>(&text).is_err());
        }
    }

    #[test]
    fn vector_length_mismatches_reject() {
        for wire in [
            json!({ "kind": "vec-3-float", "values": [[0, 0]] }),
            json!({ "kind": "vec-3-float", "values": [[0, 0, 0, 0]] }),
            json!({ "kind": "vec-2-int", "values": [3] }),
        ] {
            assert!(serde_json::from_value::<VoxjValuePool>(wire).is_err());
        }
    }

    /// `text` parsed as palette track values and read as `pool`'s kind.
    fn read_track_values(pool: &VoxjValuePool, text: &str) -> Result<VoxjValuePool, usize> {
        let values: Vec<VoxjPaletteTrackValue> = serde_json::from_str(text).unwrap();
        pool.read_palette_track_values(&values)
    }

    #[test]
    fn palette_track_values_round_trip_every_kind() {
        for pool in [
            VoxjValuePool::Bool(vec![true, false]),
            VoxjValuePool::Float(vec![1.0, 0.5, f64::INFINITY, f64::NEG_INFINITY]),
            VoxjValuePool::Int(vec![-3, 128]),
            VoxjValuePool::Json(vec![VoxjValue::Null, VoxjValue::Number(3.5)]),
            VoxjValuePool::String(vec!["low".to_owned()]),
            VoxjValuePool::Vec2Float(vec![[0.25, 1.0]]),
            VoxjValuePool::Vec2Int(vec![[1, 2]]),
            VoxjValuePool::Vec3Float(vec![[0.0, 0.5, 1.0]]),
            VoxjValuePool::Vec3Int(vec![[1, 2, 3]]),
            VoxjValuePool::Vec4Float(vec![[0.0, 0.5, 1.0, f64::INFINITY]]),
            VoxjValuePool::Vec4Int(vec![[1, 2, 3, 4]]),
        ] {
            let text = serde_json::to_string(&pool.to_palette_track_values()).unwrap();
            assert_eq!(read_track_values(&pool, &text), Ok(pool));
        }
    }

    #[test]
    fn palette_track_values_write_integral_floats_as_integers() {
        let pool = VoxjValuePool::Float(vec![1.0, 4.0, 0.5, f64::INFINITY]);

        assert_eq!(
            serde_json::to_string(&pool.to_palette_track_values()).unwrap(),
            r#"[1,4,0.5,"inf"]"#
        );
    }

    #[test]
    fn an_int_property_rejects_a_value_not_spelled_as_an_integer() {
        let pool = VoxjValuePool::Int(vec![0]);

        assert_eq!(read_track_values(&pool, "[1, 3.0]"), Err(1));
        assert_eq!(read_track_values(&pool, "[1e0]"), Err(0));
        assert_eq!(read_track_values(&pool, r#"["inf"]"#), Err(0));
        assert_eq!(read_track_values(&pool, "[9007199254740992]"), Err(0));
        assert_eq!(read_track_values(&pool, "[[1]]"), Err(0));
    }

    #[test]
    fn a_float_property_reads_integers_and_sentinels() {
        let pool = VoxjValuePool::Float(vec![0.0]);

        assert_eq!(
            read_track_values(&pool, r#"[1, 2.5, "-inf"]"#),
            Ok(VoxjValuePool::Float(vec![1.0, 2.5, f64::NEG_INFINITY]))
        );

        assert_eq!(read_track_values(&pool, r#"["high"]"#), Err(0));
        assert_eq!(read_track_values(&pool, "[null]"), Err(0));
    }

    #[test]
    fn a_vector_property_takes_exactly_its_width() {
        let pool = VoxjValuePool::Vec3Int(vec![[0; 3]]);

        assert_eq!(read_track_values(&pool, "[[1, 2, 3], [1, 2]]"), Err(1));
        assert_eq!(read_track_values(&pool, "[[1, 2, 3, 4]]"), Err(0));
        assert_eq!(read_track_values(&pool, "[[1, 2, 3.5]]"), Err(0));
    }
}
