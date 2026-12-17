use clap::{
    ArgAction, Parser,
    builder::{MapValueParser, PossibleValue, PossibleValuesParser, TypedValueParser},
};
use voxrender_bench_config::BenchConfig;
use voxsmith::operations::profile::{
    ProfileListEntry, ProfileListGroup, ProfileListLayout, profile_list,
};

/// Each layout with its name and help line, in the order `--help` lists
/// them.
const LAYOUTS: [(ProfileListLayout, &str, &str); 7] = [
    (
        ProfileListLayout::BoxHierarchy,
        "box-hierarchy",
        "A box-glyph tree, one branch per origin over its profiles",
    ),
    (
        ProfileListLayout::BoxTables,
        "box-tables",
        "One box-glyph table, a column per origin over its profiles",
    ),
    (
        ProfileListLayout::JsonCompact,
        "json-compact",
        "Compact, single-line JSON",
    ),
    (
        ProfileListLayout::JsonPretty,
        "json-pretty",
        "Pretty-printed, multi-line JSON",
    ),
    (
        ProfileListLayout::MdLists,
        "md-lists",
        "A `# profiles` heading over one section per origin, each a numbered Markdown list of \
         its profiles",
    ),
    (
        ProfileListLayout::MdTables,
        "md-tables",
        "One Markdown table, a column per origin over its profiles",
    ),
    (
        ProfileListLayout::TextRows,
        "text-rows",
        "One row per origin, its profiles beside it",
    ),
];

/// Lists a subcommand's profiles, grouped by the `.voxbenchconfig` that
/// supplies each.
// Each parent command's `mut_subcommand` names its subcommand in this about
// line.
#[derive(Clone, Debug, Parser)]
#[command(name = "list")]
pub struct ProfileList {
    /// How to lay out the listing.
    #[arg(
        value_name = "layout",
        long,
        default_value = "box-hierarchy",
        value_parser = layout_parser()
    )]
    layout: ProfileListLayout,

    /// Shows each profile's description. `--show-descriptions false` omits
    /// the descriptions.
    #[arg(
        value_name = "show-descriptions",
        long,
        default_value_t = true,
        default_missing_value = "true",
        num_args = 0..=1,
        action = ArgAction::Set
    )]
    show_descriptions: bool,
}

impl ProfileList {
    /// `config`'s profiles in the listing's layout.
    pub fn execute(self, config: &BenchConfig) -> String {
        let groups: Vec<_> = (config.profile_set().by_origin().into_iter())
            .map(|(origin, profiles)| ProfileListGroup {
                origin: origin.to_string(),
                profiles: (profiles.into_iter())
                    .map(|(name, profile)| ProfileListEntry {
                        name: name.to_owned(),
                        description: (profile.description.as_ref())
                            .map(|description| description.as_str().to_owned()),
                    })
                    .collect(),
            })
            .collect();

        profile_list(&groups, self.layout, self.show_descriptions)
    }
}

/// The parser of a `--layout` value.
fn layout_parser() -> MapValueParser<PossibleValuesParser, fn(String) -> ProfileListLayout> {
    let values = (LAYOUTS.iter()).map(|(_, name, help)| PossibleValue::new(*name).help(*help));
    let layout: fn(String) -> ProfileListLayout = accepted_layout;

    PossibleValuesParser::new(values).map(layout)
}

/// The layout behind a name the possible-values parser accepted.
fn accepted_layout(name: String) -> ProfileListLayout {
    (LAYOUTS.iter())
        .find(|(_, listed, _)| *listed == name)
        .map(|(layout, _, _)| *layout)
        .expect("PossibleValuesParser accepted a listed name")
}
