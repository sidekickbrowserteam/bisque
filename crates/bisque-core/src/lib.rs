//! # bisque-core
//!
//! The platform-free half of Bisque: state machines and algorithms with **no egui dependency**,
//! no clocks and no IO. A machine takes semantic events and pushes effects into a caller-owned
//! buffer; the egui layer (`bisque-ui`) turns raw input into those events and carries out the
//! effects (focus, scrolling, value changes, announcements).
//!
//! Because nothing here draws or reads input, every behavior can be unit-tested, property-tested
//! and fuzzed on its own. See `PLAN.md` §4.2.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod announce;
pub mod calendar;
pub mod change;
pub mod collection;
pub mod color;
pub mod combobox;
pub mod date;
pub mod datefield;
pub mod datepattern;
pub mod drag;
pub mod focus_scope;
pub mod geometry;
pub mod grid;
pub mod hover;
pub mod layer;
pub mod listbox;
pub mod locale;
pub mod menu;
pub mod modality;
pub mod navigation;
pub mod number;
pub mod numberfield;
pub mod position;
pub mod press;
pub mod radio;
pub mod range;
pub mod roving;
pub mod scroll;
pub mod selection;
pub mod slider;
pub mod tags;
pub mod toast;
pub mod toggle;
pub mod tooltip;
pub mod tree;
pub mod typeahead;

pub use announce::{Announcer, Politeness};
pub use change::Change;
pub use collection::{Collection, Item, Section};
pub use color::{Channel, Color, ColorSpace};
pub use date::{Date, DateRange, Weekday};
pub use datepattern::{DatePart, DatePattern};
pub use focus_scope::{FocusScope, FocusScopeConfig};
pub use geometry::{Axis, Point, Rect, Side, Sides};
pub use hover::{DelayGroup, HoverConfig, HoverIntent};
pub use layer::{DismissReason, LayerConfig, LayerStack};
pub use locale::{Arrow, Direction, English, Message, Plural, Step, Strings};
pub use modality::{Modality, ModalityTracker, PointerType};
pub use selection::{Selection, SelectionBehavior, SelectionConfig, SelectionMode};
pub use typeahead::Typeahead;
