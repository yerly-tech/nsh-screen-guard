//! The guard on Android: the window gets `FLAG_SECURE` (blank in
//! screenshots, recordings and the recent-apps thumbnail) and its root
//! view drops touches while another window covers it
//! (`filterTouchesWhenObscured`). Both calls run on the UI thread through
//! nsh, and the flags are restored when the last guard goes.
//!
//! Google: https://developer.android.com/reference/android/view/WindowManager.LayoutParams#FLAG_SECURE
//! https://developer.android.com/reference/android/view/Window#addFlags(int)
//! https://developer.android.com/reference/android/view/Window#clearFlags(int)
//! https://developer.android.com/reference/android/view/View#setFilterTouchesWhenObscured(boolean)
//! (the Android reference, read before this code).
//!
//! nsh 0.10.1 has no public activity-created or other lifecycle callback an
//! nshm can register: the activity tracking in `Permissions.java` is
//! private to nsh. The guard therefore covers the activity in front when the
//! first guard starts. A window made later (an activity recreated for a
//! configuration change, or another activity brought to front) is not
//! guarded; the README states that limit. The guarded window is kept as a
//! global ref, so `clear` restores the window `apply` changed, not whichever
//! activity is in front when the last guard goes.
//!
//! This calls the runtime activity accessor that nsh 0.10.1's public
//! `presenting_activity` wraps, inside the JNI native frame nsh runs
//! main-thread tasks in, where the app class loader finds it.

use std::sync::Mutex;

use nsh::jni::{
    JNIEnv,
    objects::{GlobalRef, JValue},
};

/// Whether this platform supports the guard.
pub(super) const SUPPORTED: bool = true;

/// `WindowManager.LayoutParams.FLAG_SECURE`.
const FLAG_SECURE: i32 = 0x0000_2000;

#[derive(Clone, Copy, Debug)]
struct Saved {
    had_secure: bool,
    filtered: bool,
}

/// The window `apply` changed, and what it was before.
struct Guarded {
    window: GlobalRef,
    saved: Saved,
}

static SAVED: Mutex<Option<Guarded>> = Mutex::new(None);

/// Applies the guard to the window in front on the UI thread.
pub(super) fn apply() {
    drop(nsh_core::element::run_on_main_thread(|| {
        if let Err(error) = set(true) {
            log::warn!("screen guard: cannot guard the window: {error}");
        }
    }));
}

/// Restores the window `apply` guarded on the UI thread, even when another
/// activity is in front by now.
pub(super) fn clear() {
    drop(nsh_core::element::run_on_main_thread(|| {
        if let Err(error) = set(false) {
            log::warn!("screen guard: cannot clear the window guard: {error}");
        }
    }));
}

/// Android reports no recording state here; `FLAG_SECURE` blanks the
/// capture itself.
pub(super) fn captured() -> bool {
    false
}

fn set(enable: bool) -> Result<(), String> {
    nsh::with_env(|env| {
        if enable {
            let Some(window) = window(env)? else {
                return Ok(());
            };
            {
                let saved = SAVED.lock().unwrap_or_else(|e| e.into_inner());
                if saved.is_some() {
                    return Ok(());
                }
            }
            let root = root(env, &window)?;
            let window_ref = env.new_global_ref(&window)?;
            let attributes = env
                .call_method(
                    &window,
                    "getAttributes",
                    "()Landroid/view/WindowManager$LayoutParams;",
                    &[],
                )?
                .l()?;
            let flags = env.get_field(&attributes, "flags", "I")?.i()?;
            let filtered = env
                .call_method(&root, "getFilterTouchesWhenObscured", "()Z", &[])?
                .z()?;
            {
                let mut saved = SAVED.lock().unwrap_or_else(|e| e.into_inner());
                *saved = Some(Guarded {
                    window: window_ref,
                    saved: Saved {
                        had_secure: flags & FLAG_SECURE != 0,
                        filtered,
                    },
                });
            }
            env.call_method(&window, "addFlags", "(I)V", &[JValue::Int(FLAG_SECURE)])?;
            env.call_method(
                &root,
                "setFilterTouchesWhenObscured",
                "(Z)V",
                &[JValue::Bool(1)],
            )?;
        } else {
            let Some(guarded) = SAVED.lock().unwrap_or_else(|e| e.into_inner()).take() else {
                return Ok(());
            };
            let Guarded { window, saved } = guarded;
            let root = root(env, &window)?;
            if !saved.had_secure {
                env.call_method(&window, "clearFlags", "(I)V", &[JValue::Int(FLAG_SECURE)])?;
            }
            if !saved.filtered {
                env.call_method(
                    &root,
                    "setFilterTouchesWhenObscured",
                    "(Z)V",
                    &[JValue::Bool(0)],
                )?;
            }
        }
        Ok(())
    })
    .map_err(|error| error.to_string())
}

/// The activity in front and its window.
fn window<'local>(
    env: &mut JNIEnv<'local>,
) -> nsh::jni::errors::Result<Option<nsh::jni::objects::JObject<'local>>> {
    let activity = env
        .call_static_method(
            "com/longbridge/nsh/Permissions",
            "front",
            "()Landroid/app/Activity;",
            &[],
        )?
        .l()?;
    if activity.is_null() {
        return Ok(None);
    }
    let window = env
        .call_method(&activity, "getWindow", "()Landroid/view/Window;", &[])?
        .l()?;
    Ok(Some(window))
}

/// The window root view that drops touches through another window.
fn root<'local>(
    env: &mut JNIEnv<'local>,
    window: &nsh::jni::objects::JObject<'_>,
) -> nsh::jni::errors::Result<nsh::jni::objects::JObject<'local>> {
    let decor = env
        .call_method(window, "getDecorView", "()Landroid/view/View;", &[])?
        .l()?;
    env.call_method(&decor, "getRootView", "()Landroid/view/View;", &[])?
        .l()
}
