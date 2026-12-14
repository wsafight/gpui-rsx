#![deny(deprecated)]

use gpui::{div, prelude::*};
use gpui_rsx::rsx;

fn main() {
    let _ = rsx! {
        <div>{for _item in 0..2 {
            <div key="same" onClick={|_, _, _| {}} />
        }}</div>
    };
}
