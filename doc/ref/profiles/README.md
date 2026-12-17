# Profiles

A profile saves a vxl command's flags under a name, and the command's
`--profile` flag applies them. Every command that takes `--profile` loads and
merges its profiles by the rules on this page. Each command's reference holds
what differs from one command to the next. `vxl profile --help` lists the
command groups whose commands take profiles.

## Loading

A command loads its profiles from three places, in this order:

1. The command's built-in profiles, when it ships any
2. The user's `~/.vxlconfig`
3. Each `.vxlconfig` from the git root down to the working directory

Outside a git repository, the command skips the third place.

Each `.vxlconfig` holds a command's profiles under the command's key, such as
`object.render.profiles`. When two places define one name, the later place's
profile replaces the earlier one whole. A profile in the working directory's
`.vxlconfig` can redefine a built-in this way.

The places merge into one set of names before any `basedOn` or `*From` list
resolves. Suppose the user's `~/.vxlconfig` defines `base` and a profile
`detailed` that builds on it. A repository's `.vxlconfig` that redefines `base`
then changes `detailed` too, even though `detailed` sits in the user's file.

`vxl profile <command> list`, such as `vxl profile object render list`, prints
the merged set, grouped by the place that supplies each name.

## Bases and imports

A profile can build on other profiles through two kinds of list.

`basedOn` lists the profile's bases. Each base comes in whole, with everything
the base imports in turn, and the profile's settings sit over it.

A `*From` key, such as `valuesFrom` or `viewsFrom`, imports one part of each
profile it lists. Each listed profile brings the part as it resolves it, with
what its bases and imports add to that part. A command's `--*-from` flags, such
as `--values-from`, apply one part of a profile the same way.

Bases and imports chain to any depth. A cycle errors, whatever mix of `basedOn`
and `*From` keys forms it. So does a name that no place defines. Before a run
applies any part of a profile, it checks every list of that profile and of each
profile the lists reach. A run that applies only a profile's views still errors
on a misspelled name in the profile's `lightsFrom`.

## Merging

A run lands each profile it applies, with the bases and imports the profile
brings, and merges them into one set of settings. These rules decide which
profile's setting wins:

1. A flag beats every profile
2. A profile beats every profile it imports, at any depth
3. Two profiles side by side that set the same setting error, and the error
   reports both
4. A profile lands once per run, however many flags and imports bring it

Two profiles sit side by side when neither imports the other, wherever they come
from: two `--profile` flags, two bases of one profile, two entries of one
`*From` list, or a base beside an import. A profile that imports both sides
settles their overlap by setting the value itself.

Which imports count depends on the setting. For a setting inside a part, a
profile imports the profiles it reaches through `basedOn` and that part's
`*From` key. A setting outside every part follows `basedOn` alone.

Importing decides the winner, never the order of the flags. In this config,
`poster` builds on `wide`, and `narrow` stands alone:

```jsonc
{
  "object": {
    "render": {
      "profiles": {
        "narrow": { "width": 512 },
        "poster": { "basedOn": ["wide"], "width": 4096 },
        "wide": { "width": 2048 },
      },
    },
  },
}
```

`--profile wide --profile poster` and `--profile poster --profile wide` both
render 4096 pixels wide, and `wide` lands once. `narrow` and `wide` sit side by
side, so

```sh
vxl object render turret.voxj
  --profile narrow
  --profile wide
```

errors with "the profiles `narrow` and `wide` both set width, and neither
imports the other".

Repeating a name in `--profile` errors. A command that takes a single
`--profile` still merges that profile with its bases by these rules.

## Flag order

The order of the `--profile` flags changes the result where the profiles add to
an ordered list instead of claiming settings.

First, `vxl object mesh` and `vxl palette edit` join their profiles' values into
one ordered [program](../mesh/value-language.md#programs), where each binding
applies to everything after it. The profiles land in the order of the
`--profile` flags. Each profile's values follow the values of the profiles it
imports, its bases first and then its `valuesFrom` imports, each list in order.
A later profile can read and rebind a name an earlier profile bound. Suppose
`matte` binds `roughness = 0.9` and `wet` binds `roughness = roughness * 0.5`.
Under `--profile matte --profile wet` the rest of the program uses a roughness
of 0.45, and under `--profile wet --profile matte` it uses 0.9.

Second, [`vxl palette show`](../../plan/open/vxl-commands/reference/palette/show.md)
prints its collections in the order their selectors land. A profile's selectors
land the same way, after the selectors of the profiles it imports, so the order
of the `--profile` flags sets the print order.
