/// The app's package.
pub const PACKAGE: &str = "com.tyleo.voxrenderbench";

/// The app's activity, as `am start` takes it.
pub const ACTIVITY: &str = "com.tyleo.voxrenderbench/android.app.NativeActivity";

/// The bench config a run pushes for the app to read.
pub const CONFIG: &str = "/sdcard/Android/data/com.tyleo.voxrenderbench/files/.voxbenchconfig";

/// Where a push of the bench config lands before it moves to [`CONFIG`].
pub const CONFIG_PUSH: &str = "/data/local/tmp/voxrender-bench-adb.voxbenchconfig";

/// The directory of the app's models on the headset.
pub const MODELS: &str = "/sdcard/Android/data/com.tyleo.voxrenderbench/files/models";

/// The tag of the app's log lines.
pub const TAG: &str = "voxrender-bench";
