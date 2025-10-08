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

// Components
pub use crate::components::{
    BorderBackground, BorderFrame, CursorBlink, CursorColor, CursorForField, ImePreEditState,
    InputIme, InputImeFocus, InputImeSettings, InputImeState, PreeditUnderline, TextFieldBorder,
    TextInputFocus,
};

// Font metrics
pub use crate::font_metrics::{FontMetrics, FontMetricsResource};

// Undo/Redo
pub use crate::undo_redo::{History, Operation};

// Resources
pub use crate::CursorBlinkConfig;

// Re-export commonly used Bevy types for convenience
pub use bevy::prelude::{
    Bundle, Color, Commands, Component, Entity, Justify, MessageReader, MessageWriter, Query, Res,
    ResMut, Resource, Timer, TimerMode, Transform, Vec2, Vec3, With, Without,
};

// Re-export Bevy text and input types
pub use bevy::input::{
    keyboard::{Key, KeyCode, KeyboardInput},
    mouse::MouseButton,
    ButtonInput,
};
pub use bevy::sprite::Text2d;
pub use bevy::text::{TextColor, TextFont, TextLayout};
pub use bevy::window::{Ime, Window};
