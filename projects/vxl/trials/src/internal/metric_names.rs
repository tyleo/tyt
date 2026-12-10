/// The process metrics by key, each beside its label.
pub const METRIC_NAMES: [(&str, &str); 13] = [
    ("cost", "cost in dollars"),
    ("minutes", "minutes"),
    ("turns", "turns"),
    ("passes", "passes"),
    ("vxlCalls", "vxl commands"),
    ("vxlErrors", "vxl commands that failed"),
    ("buildErrors", "builds that failed"),
    ("toolErrors", "tool calls that failed"),
    ("openChecks", "check lines in the final report"),
    ("staleRender", "model edited after its last render"),
    ("peakContext", "peak context in thousands of tokens"),
    ("compactions", "compactions"),
    ("skillReads", "reads of a skill file"),
];
