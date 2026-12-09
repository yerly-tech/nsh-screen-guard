use std::{cell::RefCell, rc::Rc};

use nsh_base::theme;
use nsh_core::element::{desktop::window as app_window, modal};
use nsh_core::prelude::*;

type Lease = Rc<RefCell<Option<nsh_screen_guard::Guard>>>;

#[native_module("screen-guard-android-modal/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

fn toggle(lease: &Lease, guarded: Signal<bool>) {
    let taken = {
        let mut held = lease.borrow_mut();
        if held.is_some() {
            held.take();
            false
        } else {
            *held = Some(nsh_screen_guard::guard());
            true
        }
    };
    guarded.set(taken);
}

fn guard_control(
    lease: Lease,
    guarded: Signal<bool>,
    take_label: &'static str,
    release_label: &'static str,
) -> impl IntoElement {
    view()
        .px_5()
        .py_3()
        .rounded(px(10.0))
        .bg(move || theme().primary)
        .active(|s| s.opacity(0.6))
        .on_press(move || toggle(&lease, guarded))
        .child(
            text(move || {
                if guarded.get() {
                    release_label
                } else {
                    take_label
                }
            })
            .text_size(px(17.0))
            .text_color(move || theme().primary_foreground),
        )
}

fn plain_button(label: &'static str, on_press: impl Fn() + 'static) -> impl IntoElement {
    view()
        .px_5()
        .py_3()
        .rounded(px(10.0))
        .bg(move || theme().primary)
        .active(|s| s.opacity(0.6))
        .on_press(on_press)
        .child(
            text(label)
                .text_size(px(17.0))
                .text_color(move || theme().primary_foreground),
        )
}

#[component]
pub fn App() -> impl IntoElement {
    let guarded = signal(false);
    let modal_open = signal(false);
    let lease: Lease = Rc::new(RefCell::new(None));

    app_window().id("main").content(move || {
        let close = modal_open;
        let modal_lease = lease.clone();
        view()
            .child(
                view()
                    .flex_1()
                    .bg(move || theme().background)
                    .text_color(move || theme().foreground)
                    .child(
                        view()
                            .flex_1()
                            .p_safe_area()
                            .items_center()
                            .justify_center()
                            .gap_4()
                            .child(
                                text(move || {
                                    if guarded.get() {
                                        "Guarded"
                                    } else {
                                        "Unguarded"
                                    }
                                })
                                .text_size(px(24.0)),
                            )
                            .child(text("screen").text_size(px(28.0)))
                            .child(guard_control(
                                lease.clone(),
                                guarded,
                                "Take guard (screen)",
                                "Release guard (screen)",
                            ))
                            .child(plain_button("Open modal", move || {
                                modal_open.set(true);
                            })),
                    ),
            )
            .child(when(modal_open, move || {
                modal().child(
                    view()
                        .flex_1()
                        .bg(white())
                        .text_color(black())
                        .items_center()
                        .justify_center()
                        .gap_4()
                        .child(text("modal secret").text_size(px(32.0)))
                        .child(guard_control(
                            modal_lease.clone(),
                            guarded,
                            "Take guard (modal)",
                            "Release guard (modal)",
                        ))
                        .child(plain_button("Close modal", move || {
                            close.set(false);
                        })),
                )
            }))
    })
}
