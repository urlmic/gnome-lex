// SPDX-FileCopyrightText: 2026 Gnome Lex
// SPDX-License-Identifier: LGPL-3.0-or-later

//! Legal document and learning operations. Disable default features to use
//! the library without the GTK desktop runtime.

pub mod cards;
pub mod db;
pub mod hints;
pub mod importer;
pub mod model;
pub mod refs;

#[cfg(feature = "gtk-ui")]
mod application;
#[cfg(feature = "gtk-ui")]
mod config;
#[cfg(feature = "gtk-ui")]
mod desktop;
#[cfg(feature = "gtk-ui")]
mod settings;
#[cfg(feature = "gtk-ui")]
mod widgets;
#[cfg(feature = "gtk-ui")]
mod window;

#[cfg(feature = "gtk-ui")]
pub use desktop::run;

pub mod reader_slice;

// The portable reader has no initialized gettext catalog. Keep the source
// messages in headless builds; the existing GTK application still localizes.
#[cfg(feature = "gtk-ui")]
pub(crate) use gettextrs::gettext;

#[cfg(not(feature = "gtk-ui"))]
pub(crate) fn gettext(message: &str) -> String {
    message.to_owned()
}
