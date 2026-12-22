use gpui::prelude::*;
use gpui::*;
use gpui_rsx::{component, rsx};

#[component]
fn Greeting(label: SharedString) -> impl IntoElement {
    div().child(label)
}

fn main() {
    let _ = rsx! { <Greeting /> }.into_element();
    let _ = Greeting().build();
}
