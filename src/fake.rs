//! The fake of headless runs (`nsh test`): the fake
//! `"nsh-screen-guard"` ([`nsh_core::fake`]), installed before an app
//! starts. A test calls it by name (TS `app.fake("nsh-screen-guard",
//! method, args)`, Rust `Headless::call_fake`): `count` `[]` lists the
//! live guards, `guarded` `[]` says whether there are any, `captured
//! `[bool]` reads or sets whether the screen is being recorded, and
//! `supported` `[]` says whether the platform supports the guard.

use std::sync::atomic::Ordering;

use nsh_core::{JsonValue, fake::Fake};

use crate::{COUNTER, set_captured};

/// The name tests call the fake by.
pub(crate) const NAME: &str = "nsh-screen-guard";

static ACTIVE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether a headless run installed the fake: the platform must not be
/// touched then.
pub(crate) fn active() -> bool {
    ACTIVE.load(Ordering::Acquire)
}

/// The fake screen guard.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct FakeScreenGuard;

impl Fake for FakeScreenGuard {
    fn install(&self) {
        ACTIVE.store(true, Ordering::Release);
        COUNTER.reset();
        set_captured(false);
    }

    fn call(&self, method: &str, args: &[JsonValue]) -> Result<JsonValue, String> {
        match method {
            "count" => Ok(JsonValue::from(COUNTER.count() as u64)),
            "guarded" => Ok(JsonValue::Bool(COUNTER.count() > 0)),
            "captured" => {
                if let Some(value) = args.first() {
                    let value = value
                        .as_bool()
                        .ok_or_else(|| "the captured value must be a boolean".to_string())?;
                    set_captured(value);
                }
                Ok(JsonValue::Bool(crate::captured()))
            }
            "supported" => Ok(JsonValue::Bool(true)),
            _ => Err(format!(
                "the fake {NAME:?} has no method {method:?} (count, guarded, captured, supported)"
            )),
        }
    }
}
