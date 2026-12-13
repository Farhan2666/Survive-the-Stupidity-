//! Resolve app-private storage on Android; never assume a hardcoded /data path.
use std::path::PathBuf;

pub fn controls_path() -> Option<PathBuf> {
    private_directory().map(|p| p.join("controls.v1"))
}
#[cfg(target_os = "android")]
fn private_directory() -> Option<PathBuf> {
    use macroquad::miniquad::native::android::{attach_jni_env, ACTIVITY, ndk_sys};
    use std::ptr;
    // Called from Macroquad's already-running render thread. The Activity is
    // owned by Miniquad. All JNI locals created here are scoped to a local frame.
    unsafe {
        let activity = ACTIVITY;
        if activity.is_null() { return None; }
        let env = attach_jni_env();
        if env.is_null() { return None; }
        let j = &**env;
        if j.PushLocalFrame?(env, 8) != 0 {
            if j.ExceptionCheck?(env) != 0 { j.ExceptionClear?(env); }
            return None;
        }
        let result = (|| {
            let call = |obj: ndk_sys::jobject, name: &[u8], sig: &[u8]| -> Option<ndk_sys::jobject> {
                if obj.is_null() { return None; }
                let class = j.GetObjectClass?(env, obj);
                if class.is_null() { return None; }
                let method = j.GetMethodID?(env, class, name.as_ptr().cast(), sig.as_ptr().cast());
                if method.is_null() { return None; }
                let value = j.CallObjectMethodA?(env, obj, method, ptr::null());
                if j.ExceptionCheck?(env) != 0 || value.is_null() { None } else { Some(value) }
            };
            let dir = call(activity, b"getFilesDir\0", b"()Ljava/io/File;\0")?;
            let path = call(dir, b"getAbsolutePath\0", b"()Ljava/lang/String;\0")?;
            let len = j.GetStringLength?(env, path);
            let release = j.ReleaseStringChars?;
            let chars = j.GetStringChars?(env, path, ptr::null_mut());
            if chars.is_null() { return None; }
            let string = String::from_utf16(std::slice::from_raw_parts(chars, len as usize));
            release(env, path, chars);
            let path = PathBuf::from(string.ok()?);
            path.is_absolute().then_some(path)
        })();
        if j.ExceptionCheck?(env) != 0 { j.ExceptionClear?(env); }
        j.PopLocalFrame?(env, ptr::null_mut());
        result
    }
}
#[cfg(not(target_os = "android"))]
fn private_directory() -> Option<PathBuf> {
    let env_path = |key: &str| std::env::var_os(key).map(PathBuf::from).filter(|p| p.is_absolute());
    #[cfg(target_os = "windows")]
    let base = env_path("LOCALAPPDATA").or_else(|| env_path("APPDATA"));
    #[cfg(target_os = "macos")]
    let base = env_path("HOME").map(|p| p.join("Library/Application Support"));
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let base = env_path("XDG_CONFIG_HOME").or_else(|| env_path("HOME").map(|p| p.join(".config")));
    base.map(|p| p.join("SurviveTheStupidity"))
}
