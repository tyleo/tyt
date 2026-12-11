use crate::CliValue;
use sdfj_builder::JavaScriptRuntime;

impl CliValue for JavaScriptRuntime {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (JavaScriptRuntime::Bun, "bun", "Run the model under Bun"),
        (JavaScriptRuntime::Deno, "deno", "Run the model under Deno"),
        (
            JavaScriptRuntime::Node,
            "node",
            "Run the model under Node 24 or later",
        ),
    ];
}
