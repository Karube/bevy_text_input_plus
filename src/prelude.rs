//! Prelude for bevy_text_input_plus
//!
//! This module provides a convenient way to import all the commonly used
//! types and traits from the bevy_text_input_plus crate.
//!
//! # Usage
//!
//! ```rust
//! use bevy_text_input_plus::prelude::*;
//! ```

// Core plugin
pub use crate::ImeTextInputPlusPlugin;

// Bundles
pub use crate::bundle::{InputImeBundle, CursorBundle};

// Components
pub use crate::components::{
    InputIme, ImePreEditState, TextInputFocus, CursorBlink, PreeditUnderline,
    TextFieldBorder, BorderBackground, BorderFrame
};

// Font metrics
pub use crate::font_metrics::{FontMetrics, FontMetricsResource};

// Undo/Redo
pub use crate::undo_redo::{History, Operation};

// Resources
pub use crate::CursorBlinkConfig;

// Re-export commonly used Bevy types for convenience
pub use bevy::prelude::{
    Color, Vec2, Vec3, Transform, Timer, TimerMode, JustifyText,
    Entity, Commands, Query, Res, ResMut, EventReader, EventWriter,
    Component, Bundle, Resource, With, Without,
};

// Re-export Bevy text and input types
pub use bevy::text::{Text2d, TextFont, TextLayout, TextColor};
pub use bevy::input::{
    keyboard::{Key, KeyCode, KeyboardInput},
    ButtonInput, mouse::MouseButton,
};
pub use bevy::window::{Window, Ime};