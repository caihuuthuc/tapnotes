//! Gives cpal the JavaVM and app Context, which AAudio needs.

/// Called once from `MainActivity` before any audio: gives cpal the JavaVM and app Context.
#[unsafe(no_mangle)]
pub extern "system" fn Java_io_tapnotes_app_MainActivity_initAndroid(
    env: *mut jni::sys::JNIEnv,
    _class: jni::sys::jclass,
    context: jni::sys::jobject,
) {
    let mut env = unsafe { jni::EnvUnowned::from_raw(env) };
    let _ = env
        .with_env(|env| -> jni::errors::Result<()> {
            let ctx = unsafe { jni::objects::JObject::from_raw(env, context) };
            let global = env.new_global_ref(ctx)?;
            let vm = env.get_java_vm()?;
            // Both stay alive for the process lifetime; ndk_context never frees them.
            unsafe {
                ndk_context::initialize_android_context(
                    vm.get_raw().cast(),
                    global.into_raw().cast(),
                )
            };
            Ok(())
        })
        .into_outcome();
}
