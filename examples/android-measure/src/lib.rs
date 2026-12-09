use std::{cell::RefCell, rc::Rc};

use nsh_base::theme;
use nsh_core::element::desktop::window as app_window;
use nsh_core::prelude::*;

#[native_module("screen-guard-android-measure/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

#[component]
pub fn App() -> impl IntoElement {
    let guarded = signal(false);
    let guard = Rc::new(RefCell::new(None::<nsh_screen_guard::Guard>));
    let content = move || {
        let press_guard = guard.clone();
        view()
            .flex_1()
            .bg(move || theme().background)
            .text_color(move || theme().foreground)
            .child(
                view().flex_1().p_safe_area().child(
                    view()
                        .flex_1()
                        .items_center()
                        .justify_center()
                        .gap_4()
                        .child(text(move || {
                            if guarded.get() {
                                "Guarded"
                            } else {
                                "Unguarded"
                            }
                        }))
                        .child(text("secret").text_size(px(28.0)))
                        .child(
                            view()
                                .px_5()
                                .py_3()
                                .rounded(px(10.0))
                                .bg(move || theme().primary)
                                .active(|s| s.opacity(0.6))
                                .on_press(move || {
                                    if guarded.get() {
                                        press_guard.borrow_mut().take();
                                        guarded.set(false);
                                    } else {
                                        *press_guard.borrow_mut() = Some(nsh_screen_guard::guard());
                                        guarded.set(true);
                                    }
                                })
                                .child(
                                    text(move || {
                                        if guarded.get() {
                                            "Show secret"
                                        } else {
                                            "Hide secret"
                                        }
                                    })
                                    .text_size(px(17.0))
                                    .text_color(move || theme().primary_foreground),
                                ),
                        ),
                ),
            )
    };
    app_window().id("main").content(content)
}
