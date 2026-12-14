use crate::{Dependencies, Error, Result};

/// The folder of sdfj-builder, whose commits also run its Deno checks.
const SDFJ_BUILDER: &str = "projects/sdf/sdfj-builder";

/// The folder of voxrender-bench-quest, whose commits also lint it for Android.
const VOXRENDER_BENCH_QUEST: &str = "projects/render/bench/voxrender-bench-quest";

/// The target voxrender-bench-quest builds for.
const ANDROID_TARGET: &str = "aarch64-linux-android";

/// The folders whose commits also rebuild the sky editor's skygen.js.
const SKYGEN_SOURCES: [&str; 3] = [
    "projects/render/formats/sky-json",
    "projects/render/skygen",
    "projects/render/skygen-wasm",
];

/// The script that builds skygen.js.
const SKYGEN_BUILD: &str = "projects/render/skygen-wasm/build.sh";

/// The sky editor's skygen.js, generated from skygen.
const SKYGEN_JS: &str = "projects/tools/sky-editor/skygen.js";

/// The target skygen.js builds for.
const WASM_TARGET: &str = "wasm32-unknown-unknown";

/// Checks formatting and lints before a commit. Errors on the first check that
/// fails, saying how to fix it.
///
/// A commit touching sdfj-builder also runs its Deno checks. A commit touching
/// voxrender-bench-quest also lints it for Android. A commit touching skygen's
/// sources also rebuilds skygen.js and errors when the staged copy differs.
/// Bypass the hook in an emergency with `git commit --no-verify`.
pub fn pre_commit(dependencies: &impl Dependencies) -> Result<()> {
    let root = dependencies.workspace_root()?;
    let fail = |message: &str| Err(Error::Dev(format!("pre-commit: {message}")));

    if !dependencies.run(&root, "cargo", &["fmt", "--all", "--", "--check"])? {
        return fail("formatting check failed - run 'cargo fmt --all', then re-stage.");
    }

    let clippy = [
        "clippy",
        "--workspace",
        "--all-targets",
        "--",
        "-D",
        "warnings",
    ];

    if !dependencies.run(&root, "cargo", &clippy)? {
        return fail("clippy reported lints - fix them, then re-commit.");
    }

    let staged = dependencies.output(&root, "git", &["diff", "--cached", "--name-only"])?;
    let staged = String::from_utf8_lossy(&staged);
    let touches = |folder: &str| {
        staged
            .lines()
            .any(|path| path.starts_with(&format!("{folder}/")))
    };
    let installed = |target: &str| -> Result<bool> {
        let targets = dependencies.output(&root, "rustup", &["target", "list", "--installed"])?;

        Ok(String::from_utf8_lossy(&targets)
            .lines()
            .any(|line| line == target))
    };

    if touches(SDFJ_BUILDER) {
        if !dependencies.on_path("deno") {
            return fail("the commit touches sdfj-builder, whose checks need deno.");
        }

        let builder = root.join(SDFJ_BUILDER);
        let checks: [&[&str]; 4] = [&["check"], &["lint"], &["fmt", "--check"], &["test"]];

        for check in checks {
            if !dependencies.run(&builder, "deno", check)? {
                return fail("sdfj-builder's deno checks failed - fix them, then re-stage.");
            }
        }
    }

    if touches(VOXRENDER_BENCH_QUEST) {
        if !installed(ANDROID_TARGET)? {
            return fail(&format!(
                "the commit touches voxrender-bench-quest, whose lints need the {ANDROID_TARGET} \
                 target."
            ));
        }

        let lint = [
            "clippy",
            "-p",
            "voxrender-bench-quest",
            "--target",
            ANDROID_TARGET,
            "--",
            "-D",
            "warnings",
        ];

        if !dependencies.run(&root, "cargo", &lint)? {
            return fail("voxrender-bench-quest's Android lints failed - fix them, then re-stage.");
        }
    }

    if SKYGEN_SOURCES.iter().any(|folder| touches(folder)) {
        if !installed(WASM_TARGET)? {
            return fail(&format!(
                "the commit touches skygen, whose skygen.js needs the {WASM_TARGET} target."
            ));
        }

        if !dependencies.run(&root, "sh", &[SKYGEN_BUILD])? {
            return fail("skygen.js failed to build - fix it, then re-stage.");
        }

        // The build leaves skygen.js in the working tree, so a difference from
        // the index means the staged copy is stale.
        if !dependencies.run(&root, "git", &["diff", "--quiet", "--", SKYGEN_JS])? {
            return fail(&format!(
                "{SKYGEN_JS} was stale - the hook rebuilt it, so stage it and re-commit."
            ));
        }
    }

    Ok(())
}
