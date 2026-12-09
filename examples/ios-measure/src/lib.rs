use nsh_base::theme;
use nsh_core::element::desktop::window as app_window;
use nsh_core::prelude::*;

#[native_module("screen-guard-ios-measure/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

#[component]
pub fn App() -> impl IntoElement {
    let guard = nsh_screen_guard::guard();
    let captured = nsh_screen_guard::captured();
    let content = move || {
        let _ = &guard;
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
                        .child(text(if captured { "captured" } else { "not captured" }))
                        .child(text("guarded secret").text_size(px(28.0))),
                ),
            )
    };
    app_window().id("main").content(content)
}
