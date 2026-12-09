//! The iOS guard covers the key window with a system blur and the app icon
//! while its screen is captured or its scene is inactive. The inactive cover
//! is already in place for the app-switcher snapshot. Observers follow capture
//! and lifecycle changes until the last guard goes.

use std::{
    cell::RefCell,
    ptr::NonNull,
    sync::atomic::{AtomicBool, Ordering},
};

use block2::RcBlock;
use objc2::{
    MainThreadMarker, MainThreadOnly,
    rc::Retained,
    runtime::{AnyObject, ProtocolObject},
};
use objc2_foundation::{
    NSBundle, NSNotification, NSNotificationCenter, NSNotificationName, NSObjectProtocol,
    NSOperationQueue, NSString,
};
use objc2_ui_kit::{
    UIApplication, UIApplicationDidBecomeActiveNotification, UIApplicationState,
    UIApplicationWillResignActiveNotification, UIBlurEffect, UIBlurEffectStyle, UIImage,
    UIImageView, UISceneActivationState, UISceneDidActivateNotification,
    UISceneWillDeactivateNotification, UIScreen, UIScreenCapturedDidChangeNotification,
    UIViewAutoresizing, UIViewContentMode, UIVisualEffectView, UIWindow, UIWindowScene,
};

use crate::cover::should_cover;

/// Whether this platform supports the guard.
pub(super) const SUPPORTED: bool = true;

/// The last capture state read on UIKit's main thread.
static CAPTURED: AtomicBool = AtomicBool::new(false);

#[derive(Default)]
struct State {
    active: bool,
    captured: bool,
    cover: Option<Retained<UIVisualEffectView>>,
    observers: Vec<Retained<ProtocolObject<dyn NSObjectProtocol>>>,
}

thread_local! {
    /// UIKit state, touched only on the main thread.
    static STATE: RefCell<State> = RefCell::new(State::default());
}

/// Starts observing capture and lifecycle changes on the main thread.
pub(super) fn apply() {
    drop(nsh_core::element::run_on_main_thread(|| {
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        refresh(mtm, None);
        observe(mtm);
    }));
}

/// Removes the cover and every observer on the main thread.
pub(super) fn clear() {
    drop(nsh_core::element::run_on_main_thread(|| {
        let state = STATE.with(|state| std::mem::take(&mut *state.borrow_mut()));
        if let Some(cover) = state.cover {
            // UIView.h:237 `-removeFromSuperview`;
            // https://developer.apple.com/documentation/uikit/uiview/removefromsuperview (unverified).
            cover.removeFromSuperview();
        }
        let center = notification_center();
        for observer in state.observers {
            // NSNotification.h:158 `-removeObserver:`;
            // https://developer.apple.com/documentation/foundation/nsnotificationcenter/removeobserver(_:) (unverified).
            unsafe { center.removeObserver(observer.as_ref()) };
        }
    }));
}

/// The latest state read on the main thread; capture notifications keep it
/// current while a guard lives.
pub(super) fn captured() -> bool {
    if let Some(mtm) = MainThreadMarker::new() {
        CAPTURED.store(
            read_captured(mtm, key_window(mtm).as_deref()),
            Ordering::Release,
        );
    }
    CAPTURED.load(Ordering::Acquire)
}

/// Re-reads capture and, unless a lifecycle notification supplied it, the
/// current active state, then shows or hides the cover.
fn refresh(mtm: MainThreadMarker, active: Option<bool>) {
    let window = key_window(mtm);
    let captured = read_captured(mtm, window.as_deref());
    CAPTURED.store(captured, Ordering::Release);
    let active = active.unwrap_or_else(|| read_active(mtm, window.as_deref()));
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        state.captured = captured;
        state.active = active;
        if should_cover(1, state.captured, state.active) {
            if let Some(window) = window {
                let cover = state.cover.get_or_insert_with(|| make_cover(mtm, &window));
                // UIView.h:197 `@property CGRect frame` and UIView.h:200 `bounds`;
                // https://developer.apple.com/documentation/uikit/uiview/frame (unverified).
                cover.setFrame(window.bounds());
                // UIView.h:241 `-addSubview:`;
                // https://developer.apple.com/documentation/uikit/uiview/addsubview(_:) (unverified).
                window.addSubview(cover);
            }
        } else if let Some(cover) = state.cover.take() {
            // UIView.h:237 `-removeFromSuperview`;
            // https://developer.apple.com/documentation/uikit/uiview/removefromsuperview (unverified).
            cover.removeFromSuperview();
        }
    });
}

/// nsh's public presenter resolves the current surface's window first and
/// the application's key window otherwise (`presenting.rs`).
fn key_window(mtm: MainThreadMarker) -> Option<Retained<UIWindow>> {
    let controller = nsh_platform_ios::presenting_controller(mtm)?;
    // UIViewController.h:121 `@property readonly UIView *viewIfLoaded`;
    // https://developer.apple.com/documentation/uikit/uiviewcontroller/viewifloaded (unverified).
    let view = controller.viewIfLoaded()?;
    // UIView.h:235 `@property readonly UIWindow *window`;
    // https://developer.apple.com/documentation/uikit/uiview/window (unverified).
    view.window()
}

#[allow(deprecated)]
fn read_captured(mtm: MainThreadMarker, window: Option<&UIWindow>) -> bool {
    let screen = if let Some(window) = window {
        // UIWindow.h:32 `@property UIWindowScene *windowScene`;
        // https://developer.apple.com/documentation/uikit/uiwindow/windowscene (unverified).
        window.windowScene().map(|scene| {
            // UIWindowScene.h:25 `@property readonly UIScreen *screen`;
            // https://developer.apple.com/documentation/uikit/uiwindowscene/screen (unverified).
            scene.screen()
        })
    } else {
        None
    };
    let screen = screen.unwrap_or_else(|| {
        // UIScreen.h:57 `@property(class, readonly) UIScreen *mainScreen`;
        // https://developer.apple.com/documentation/uikit/uiscreen/main (unverified).
        UIScreen::mainScreen(mtm)
    });
    // UIScreen.h:74 `@property(readonly, getter=isCaptured) BOOL captured`;
    // https://developer.apple.com/documentation/uikit/uiscreen/iscaptured (unverified).
    screen.isCaptured()
}

fn read_active(mtm: MainThreadMarker, window: Option<&UIWindow>) -> bool {
    if let Some(scene) = window.and_then(|window| {
        // UIWindow.h:32 `@property UIWindowScene *windowScene`;
        // https://developer.apple.com/documentation/uikit/uiwindow/windowscene (unverified).
        window.windowScene()
    }) {
        // UIScene.h:38 `@property readonly UISceneActivationState activationState`;
        // UISceneDefinitions.h:14 `UISceneActivationStateForegroundActive`;
        // https://developer.apple.com/documentation/uikit/uiscene/activationstate (unverified).
        return scene.activationState() == UISceneActivationState::ForegroundActive;
    }
    // UIApplication.h:87 `@property(class, readonly) UIApplication *sharedApplication`;
    // https://developer.apple.com/documentation/uikit/uiapplication/shared (unverified).
    let app = UIApplication::sharedApplication(mtm);
    // UIApplication.h:137 `@property readonly UIApplicationState applicationState`;
    // UIApplication.h:63 `UIApplicationStateActive`;
    // https://developer.apple.com/documentation/uikit/uiapplication/applicationstate (unverified).
    app.applicationState() == UIApplicationState::Active
}

/// Creates the blur once; adding it to another key window moves it there.
fn make_cover(mtm: MainThreadMarker, window: &UIWindow) -> Retained<UIVisualEffectView> {
    // UIBlurEffect.h:39 `UIBlurEffectStyleSystemMaterial` and :63 `+effectWithStyle:`;
    // https://developer.apple.com/documentation/uikit/uiblureffect/style/systemmaterial (unverified).
    let blur = UIBlurEffect::effectWithStyle(UIBlurEffectStyle::SystemMaterial, mtm);
    // UIVisualEffectView.h:34 `-initWithEffect:`;
    // https://developer.apple.com/documentation/uikit/uivisualeffectview/initwitheffect(_:) (unverified).
    let cover = UIVisualEffectView::initWithEffect(UIVisualEffectView::alloc(mtm), Some(&blur));
    // UIView.h:197 `frame` and :200 `bounds`;
    // https://developer.apple.com/documentation/uikit/uiview/frame (unverified).
    cover.setFrame(window.bounds());
    // UIView.h:69/72 flexible width and height, and :224 `-setAutoresizingMask:`;
    // https://developer.apple.com/documentation/uikit/uiview/autoresizingmask (unverified).
    cover.setAutoresizingMask(
        UIViewAutoresizing::FlexibleWidth | UIViewAutoresizing::FlexibleHeight,
    );

    // NSBundle.h:110 `+mainBundle` and :462 `-objectForInfoDictionaryKey:`;
    // https://developer.apple.com/documentation/foundation/nsbundle/main (unverified).
    let icon_name = NSBundle::mainBundle()
        .objectForInfoDictionaryKey(&NSString::from_str("CFBundleIconName"))
        .and_then(|name| name.downcast::<NSString>().ok())
        .unwrap_or_else(|| NSString::from_str("AppIcon"));
    // UIImage.h:104 `+imageNamed:` loads an image from the main bundle;
    // https://developer.apple.com/documentation/uikit/uiimage/imagenamed(_:) (unverified).
    let icon = UIImage::imageNamed(&icon_name);
    // UIImageView.h:23 `-initWithImage:`;
    // https://developer.apple.com/documentation/uikit/uiimageview/initwithimage(_:) (unverified).
    let icon = UIImageView::initWithImage(UIImageView::alloc(mtm), icon.as_deref());
    // UIView.h:47 `UIViewContentModeCenter` and :330 `-setContentMode:`;
    // https://developer.apple.com/documentation/uikit/uiview/contentmode (unverified).
    icon.setContentMode(UIViewContentMode::Center);
    // UIVisualEffectView.h:30 `@property readonly UIView *contentView`;
    // https://developer.apple.com/documentation/uikit/uivisualeffectview/contentview (unverified).
    let content = cover.contentView();
    // UIView.h:197 `frame` and :200 `bounds`;
    // https://developer.apple.com/documentation/uikit/uiview/frame (unverified).
    icon.setFrame(content.bounds());
    // UIView.h:69/72 flexible width and height, and :224 `-setAutoresizingMask:`;
    // https://developer.apple.com/documentation/uikit/uiview/autoresizingmask (unverified).
    icon.setAutoresizingMask(
        UIViewAutoresizing::FlexibleWidth | UIViewAutoresizing::FlexibleHeight,
    );
    // UIView.h:241 `-addSubview:`;
    // https://developer.apple.com/documentation/uikit/uiview/addsubview(_:) (unverified).
    content.addSubview(&icon);
    cover
}

/// Uses the key window's scene notifications, as nsh's surface does, or the
/// application notifications when there is no scene.
fn observe(mtm: MainThreadMarker) {
    if STATE.with(|state| !state.borrow().observers.is_empty()) {
        return;
    }
    // UIScreen.h:27 `UIScreenCapturedDidChangeNotification`;
    // https://developer.apple.com/documentation/uikit/uiscreen/captureddidchangenotification (unverified).
    observe_one(unsafe { UIScreenCapturedDidChangeNotification }, None, None);
    let scene = key_window(mtm).and_then(|window| {
        // UIWindow.h:32 `@property UIWindowScene *windowScene`;
        // https://developer.apple.com/documentation/uikit/uiwindow/windowscene (unverified).
        window.windowScene()
    });
    if let Some(scene) = scene {
        // UIScene.h:109 `UISceneWillDeactivateNotification`;
        // https://developer.apple.com/documentation/uikit/uiscene/willdeactivatenotification (unverified).
        observe_one(
            unsafe { UISceneWillDeactivateNotification },
            Some(&scene),
            Some(false),
        );
        // UIScene.h:108 `UISceneDidActivateNotification`;
        // https://developer.apple.com/documentation/uikit/uiscene/didactivatenotification (unverified).
        observe_one(
            unsafe { UISceneDidActivateNotification },
            Some(&scene),
            Some(true),
        );
    } else {
        // UIApplication.h:574 `UIApplicationWillResignActiveNotification`;
        // https://developer.apple.com/documentation/uikit/uiapplication/willresignactivenotification (unverified).
        observe_one(
            unsafe { UIApplicationWillResignActiveNotification },
            None,
            Some(false),
        );
        // UIApplication.h:573 `UIApplicationDidBecomeActiveNotification`;
        // https://developer.apple.com/documentation/uikit/uiapplication/didbecomeactivenotification (unverified).
        observe_one(
            unsafe { UIApplicationDidBecomeActiveNotification },
            None,
            Some(true),
        );
    }
}

/// Registers one retained token; `active` is `None` for capture changes.
fn observe_one(
    name: &'static NSNotificationName,
    object: Option<&UIWindowScene>,
    active: Option<bool>,
) {
    let block = RcBlock::new(move |_: NonNull<NSNotification>| {
        if let Some(mtm) = MainThreadMarker::new() {
            refresh(mtm, active);
        }
    });
    // NSNotification.h:184 `+addObserverForName:object:queue:usingBlock:`;
    // NSOperation.h:609 `+mainQueue` delivers on the main thread;
    // https://developer.apple.com/documentation/foundation/nsnotificationcenter/addobserver(forname:object:queue:using:) (unverified).
    let observer = unsafe {
        notification_center().addObserverForName_object_queue_usingBlock(
            Some(name),
            object.map(|scene| -> &AnyObject { scene }),
            Some(&NSOperationQueue::mainQueue()),
            &block,
        )
    };
    STATE.with(|state| state.borrow_mut().observers.push(observer));
}

fn notification_center() -> Retained<NSNotificationCenter> {
    // NSNotification.h:112 `@property(class, readonly) NSNotificationCenter *defaultCenter`;
    // https://developer.apple.com/documentation/foundation/nsnotificationcenter/default (unverified).
    NSNotificationCenter::defaultCenter()
}
