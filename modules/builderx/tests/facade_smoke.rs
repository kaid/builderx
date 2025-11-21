#![cfg(feature = "gpui")]

use builderx::bx;
use gpui::{div, prelude::*, rgb};

#[test]
fn facade_reexports_and_default_adapter_work() {
    let mut element = bx! {
        div[flex, bg(rgb(0x111111))]{ "hi" }
    };

    assert_eq!(element.style().display, Some(gpui::Display::Flex));
}
