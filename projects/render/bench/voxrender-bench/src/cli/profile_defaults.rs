use crate::cli::{ProfileDefault, args_exclude, bench_subcommands, keys_exclude, profile_option};
use clap::{Arg, ArgAction, Command};
use serde_json::Value;
use sky_json::SkyEntry;
use ty_preferences::ProfileOrigin;
use voxrender_bench_config::{BenchConfig, ProfileValue};

/// The values the profiles `names` give the options of `subcommand`, each
/// profile's over those before it. A value also goes over one whose option
/// excludes its option. The line sets the options whose ids `explicit`
/// holds, and the values of the options those exclude drop out. A value
/// for an option that only another bench subcommand takes drops out too.
/// A sky's relative paths land beside the `.voxbenchconfig` holding its
/// profile. Errors with the reason if a profile is not defined, the profiles
/// build on each other in a cycle, one sets values whose options exclude
/// each other, no bench subcommand takes an option a profile sets, or the
/// subcommand takes no such value for it.
pub fn profile_defaults(
    config: &BenchConfig,
    subcommand: &Command,
    names: &[String],
    explicit: &[String],
) -> Result<Vec<ProfileDefault>, String> {
    let excludes = |a: &str, b: &str| keys_exclude(&[subcommand], a, b);
    let names: Vec<_> = names.iter().map(String::as_str).collect();
    let set = (config.values(&names, &excludes)).map_err(|error| error.to_string())?;

    let explicit: Vec<&Arg> = (subcommand.get_arguments())
        .filter(|arg| explicit.iter().any(|id| arg.get_id() == id.as_str()))
        .collect();

    let mut defaults = Vec::new();
    let mut others = None;

    for value in set {
        let long = value.long_name();

        let Some(arg) = profile_option(subcommand, &long) else {
            let others = others.get_or_insert_with(bench_subcommands);

            if (others.iter()).any(|(_, other)| profile_option(other, &long).is_some()) {
                continue;
            }

            return Err(format!(
                "the profile `{}` sets `{}`, and no bench subcommand takes `--{long}`",
                value.profile, value.key
            ));
        };

        let value = placed(value);

        let values = words(&value, arg).ok_or_else(|| {
            format!(
                "the profile `{}` sets `{}` to {}, which `--{long}` does not take",
                value.profile, value.key, value.value
            )
        })?;

        if (explicit.iter()).any(|&explicit| args_exclude(subcommand, arg, explicit)) {
            continue;
        }

        defaults.push(ProfileDefault {
            id: arg.get_id().to_string(),
            values,
        });
    }

    Ok(defaults)
}

/// `value` with a sky's relative paths under the directory of the
/// `.voxbenchconfig` holding its profile. A built-in profile's sky keeps its
/// paths for the app to place. A value that doesn't parse as a sky passes
/// through for `--sky` to reject.
fn placed(mut value: ProfileValue) -> ProfileValue {
    let ProfileOrigin::File(config) = &value.origin else {
        return value;
    };

    if value.long_name() != "sky" {
        return value;
    }

    let Ok(sky) = serde_json::from_value::<SkyEntry>(value.value.clone()) else {
        return value;
    };

    let directory = config
        .parent()
        .expect("a `.voxbenchconfig` sits in a directory");

    value.value = serde_json::to_value(sky.under(directory)).expect("a sky writes as JSON");

    value
}

/// The words a line writes for `value`'s value at `arg`. An option that
/// appends takes a list of any length, and an option that takes several
/// values takes a list of as many. An object gives its JSON text. Returns
/// `None` for any other value.
fn words(value: &ProfileValue, arg: &Arg) -> Option<Vec<String>> {
    let word = |value: &Value| match value {
        Value::Bool(flag) => Some(flag.to_string()),
        Value::Number(number) => Some(number.to_string()),
        Value::String(text) => Some(text.clone()),
        Value::Object(_) => Some(value.to_string()),
        Value::Null | Value::Array(_) => None,
    };

    let several = (arg.get_num_args()).filter(|count| count.max_values() > 1);
    let appends = matches!(arg.get_action(), ArgAction::Append);

    match (&value.value, several) {
        (Value::Array(values), Some(count))
            if (count.min_values()..=count.max_values()).contains(&values.len()) =>
        {
            values.iter().map(word).collect()
        }

        (Value::Array(values), None) if appends => values.iter().map(word).collect(),
        (Value::Array(_), _) | (_, Some(_)) => None,
        (value, None) => word(value).map(|word| vec![word]),
    }
}
