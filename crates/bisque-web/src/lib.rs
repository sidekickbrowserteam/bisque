//! Bisque for screen readers in a browser.
//!
//! egui draws on a `<canvas>`, which says nothing to a screen reader, and eframe drops AccessKit's output on the web.
//! With this crate the page also has hidden elements over the canvas, with the roles, names, states and places of what
//! egui drew, the browser's focus on the one that egui has focused, and their keys going to egui.
//!
//! ```ignore
//! // In the function eframe's `WebRunner::start` gets, with the canvas it gets:
//! Box::new(move |cc| {
//!     bisque_ui::install(&cc.egui_ctx);
//!     bisque_web::install(&cc.egui_ctx, canvas)?;
//!     Ok(Box::new(MyApp::default()))
//! })
//! ```
//!
//! [`egui-web-accesskit`](https://docs.rs/egui-web-accesskit) makes the elements. It was made for egui's own widgets, so
//! this crate changes the tree before it (`tree.rs`), finishes the elements after it, and takes the keys (`dom.rs`,
//! `keys.rs`). It works for an app without Bisque's components too.
//!
//! - It is always on: a page can't ask whether there is a screen reader. So everybody types into the hidden text fields
//!   and not into eframe's own.
//! - Each app of a page has its own. An app in a shadow root too.
//! - Tab leaves the app at its last control and goes on in the page, Shift+Tab at its first. With several windows, when it
//!   has been at every control. `keep_tab` keeps it in the app. Put the canvas in an element of its own: the hidden
//!   elements are at the end of the one it is in.
//! - The page needs a `<title>` or the canvas an `aria-label`: that is the app's name.
//! - No person has tried it with a screen reader yet (research/06-web.md, section 9).
//!
//! Only for `wasm32`; on other systems the crate is empty, there eframe does it.
#![forbid(unsafe_code)]

#[cfg(target_arch = "wasm32")]
mod dom;
#[cfg(any(test, target_arch = "wasm32"))]
mod keys;
#[cfg(any(test, target_arch = "wasm32"))]
mod tab;
#[cfg(test)]
mod tests;
#[cfg(any(test, target_arch = "wasm32"))]
mod tree;
#[cfg(any(test, target_arch = "wasm32"))]
mod view;

#[cfg(target_arch = "wasm32")]
pub use dom::{install, keep_tab, remove, Error};
