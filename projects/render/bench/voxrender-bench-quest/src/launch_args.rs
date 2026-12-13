use crate::{Error, Result};
use android_activity::AndroidApp;
use jni::{
    JValue, JavaVM, jni_sig, jni_str,
    objects::{JObject, JString},
    refs::Global,
    sys::jobject,
};

/// The `args` extra the activity's launch carries, or `None` for a launch
/// without one.
pub fn launch_args(app: &AndroidApp) -> Result<Option<String>> {
    // SAFETY: android-activity's VM pointer holds the process's live VM.
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) };
    let activity = app.activity_as_ptr() as jobject;

    vm.attach_current_thread(|env| {
        // SAFETY: the activity's global reference stays live while `app`
        // does, and the cast leaves it unowned.
        let activity = unsafe { env.as_cast_raw::<Global<JObject>>(&activity)? };

        let intent = env
            .call_method(
                &*activity,
                jni_str!("getIntent"),
                jni_sig!("()Landroid/content/Intent;"),
                &[],
            )?
            .l()?;

        let key = env.new_string("args")?;

        let args = env
            .call_method(
                &intent,
                jni_str!("getStringExtra"),
                jni_sig!("(Ljava/lang/String;)Ljava/lang/String;"),
                &[JValue::Object(&key)],
            )?
            .l()?;

        if args.is_null() {
            return Ok(None);
        }

        let args = env.cast_local::<JString>(args)?;

        args.try_to_string(env).map(Some)
    })
    .map_err(Error::LaunchArgs)
}
