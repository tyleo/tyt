use crate::CliValue;
use voxsmith::utilities::ResolutionReference;

impl CliValue for ResolutionReference {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (
            ResolutionReference::LongestWorld,
            "longest-world",
            "The longest side of the world bounds",
        ),
        (
            ResolutionReference::ShortestWorld,
            "shortest-world",
            "The shortest side of the world bounds",
        ),
        (
            ResolutionReference::WorldX,
            "world-x",
            "The world bounds' extent along x",
        ),
        (
            ResolutionReference::WorldY,
            "world-y",
            "The world bounds' extent along y",
        ),
        (
            ResolutionReference::WorldZ,
            "world-z",
            "The world bounds' extent along z",
        ),
        (
            ResolutionReference::LongestObject,
            "longest-object",
            "The longest side of any object",
        ),
        (
            ResolutionReference::ShortestObject,
            "shortest-object",
            "The shortest side of any object",
        ),
        (
            ResolutionReference::LongestObjectX,
            "longest-object-x",
            "The longest extent along x of any object",
        ),
        (
            ResolutionReference::LongestObjectY,
            "longest-object-y",
            "The longest extent along y of any object",
        ),
        (
            ResolutionReference::LongestObjectZ,
            "longest-object-z",
            "The longest extent along z of any object",
        ),
        (
            ResolutionReference::ShortestObjectX,
            "shortest-object-x",
            "The shortest extent along x of any object",
        ),
        (
            ResolutionReference::ShortestObjectY,
            "shortest-object-y",
            "The shortest extent along y of any object",
        ),
        (
            ResolutionReference::ShortestObjectZ,
            "shortest-object-z",
            "The shortest extent along z of any object",
        ),
    ];
}
