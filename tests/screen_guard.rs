//! The guard counter through a headless app (`nsh_testing`): the fake
//! counts live guards, nesting keeps the count up, dropping releases one
//! at a time, and the fake follows capture state.

use std::sync::Mutex;

use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;
use serde_json::json;

const FAKE: &str = "nsh-screen-guard";

/// The app tests of this binary take turns: the fake and the counter are
/// process-wide.
static TEST_LOCK: Mutex<()> = Mutex::new(());

/// The guards a holding app keeps.
static HELD: Mutex<Vec<nsh_screen_guard::Guard>> = Mutex::new(Vec::new());

#[component]
fn Blank() -> impl IntoElement {
    view()
}

#[component]
fn Holding() -> impl IntoElement {
    let mut held = HELD.lock().unwrap_or_else(|e| e.into_inner());
    if held.is_empty() {
        held.push(nsh_screen_guard::guard());
        held.push(nsh_screen_guard::guard());
    }
    drop(held);
    view()
}

fn start(holding: bool) -> Headless {
    let config = EngineConfig {
        ui_sets: vec![nsh_screen_guard::registry()],
        ..EngineConfig::new(if holding {
            nsh_testing::windowed_root::<Holding>()
        } else {
            nsh_testing::windowed_root::<Blank>()
        })
    };
    let mut app = Headless::start(config).expect("the engine starts");
    app.first_render().expect("the app renders");
    app
}

#[test]
fn the_fake_counts_guards_and_follows_capture() {
    let _turn = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    HELD.lock().unwrap_or_else(|e| e.into_inner()).clear();
    let mut app = start(true);
    assert_eq!(app.call_fake(FAKE, "guarded", &[]).unwrap(), json!(true));
    assert_eq!(app.call_fake(FAKE, "count", &[]).unwrap(), json!(2));

    // One guard goes: the other still guards.
    drop(HELD.lock().unwrap_or_else(|e| e.into_inner()).pop());
    assert_eq!(app.call_fake(FAKE, "count", &[]).unwrap(), json!(1));

    // The last goes: nothing is guarded any more.
    HELD.lock().unwrap_or_else(|e| e.into_inner()).clear();
    assert_eq!(app.call_fake(FAKE, "guarded", &[]).unwrap(), json!(false));
    assert_eq!(app.call_fake(FAKE, "count", &[]).unwrap(), json!(0));

    assert_eq!(
        app.call_fake(FAKE, "captured", &[json!(true)]).unwrap(),
        json!(true)
    );
    assert_eq!(app.call_fake(FAKE, "captured", &[]).unwrap(), json!(true));
    assert_eq!(
        app.call_fake(FAKE, "captured", &[json!(false)]).unwrap(),
        json!(false)
    );
    assert_eq!(app.call_fake(FAKE, "supported", &[]).unwrap(), json!(true));
    assert!(app.call_fake(FAKE, "unknown", &[]).is_err());
}

#[test]
fn releasing_twice_releases_one_guard() {
    let _turn = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    HELD.lock().unwrap_or_else(|e| e.into_inner()).clear();
    let mut app = start(false);
    let mut first = nsh_screen_guard::guard();
    let second = nsh_screen_guard::guard();
    assert_eq!(app.call_fake(FAKE, "count", &[]).unwrap(), json!(2));
    first.release();
    assert_eq!(app.call_fake(FAKE, "count", &[]).unwrap(), json!(1));
    first.release();
    assert_eq!(app.call_fake(FAKE, "count", &[]).unwrap(), json!(1));
    drop(second);
    assert_eq!(app.call_fake(FAKE, "count", &[]).unwrap(), json!(0));
}

#[test]
fn a_guard_held_across_a_reset_does_not_wrap() {
    let _turn = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    HELD.lock().unwrap_or_else(|e| e.into_inner()).clear();
    let mut app = start(false);
    let old = nsh_screen_guard::guard();
    assert_eq!(app.call_fake(FAKE, "count", &[]).unwrap(), json!(1));
    drop(app);

    let mut fresh_app = start(false);
    assert_eq!(fresh_app.call_fake(FAKE, "count", &[]).unwrap(), json!(0));
    drop(old);
    assert_eq!(fresh_app.call_fake(FAKE, "count", &[]).unwrap(), json!(0));
    let fresh = nsh_screen_guard::guard();
    assert_eq!(fresh_app.call_fake(FAKE, "count", &[]).unwrap(), json!(1));
    assert_eq!(
        fresh_app.call_fake(FAKE, "guarded", &[]).unwrap(),
        json!(true)
    );
    drop(fresh);
    assert_eq!(fresh_app.call_fake(FAKE, "count", &[]).unwrap(), json!(0));
}

#[test]
fn the_fake_refuses_a_non_boolean_captured() {
    let _turn = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    HELD.lock().unwrap_or_else(|e| e.into_inner()).clear();
    let mut app = start(false);
    let err = app
        .call_fake(FAKE, "captured", &[json!("yes")])
        .expect_err("a non-boolean captured value is refused");
    assert_eq!(err.to_string(), "the captured value must be a boolean");
}

#[test]
fn the_set_declares_the_ts_face() {
    let ts = nsh_core::element::declarations(&nsh_screen_guard::registry(), &[]);
    for declared in [
        "ScreenGuardNative",
        "guard(",
        "supported(",
        "captured(",
        "Guard",
        "release(",
    ] {
        assert!(ts.contains(declared), "{declared} is not declared:\n{ts}");
    }
}
