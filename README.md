# bevy_text_input_plus

[![Crates.io](https://img.shields.io/crates/v/bevy_text_input_plus.svg)](https://crates.io/crates/bevy_text_input_plus)
[![Documentation](https://docs.rs/bevy_text_input_plus/badge.svg)](https://docs.rs/bevy_text_input_plus)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20OR%20Apache--2.0-blue.svg)](https://github.com/yourusername/bevy_text_input_plus)

IME-compatible multi-line text input plugin for the [Bevy](https://bevyengine.org/) game engine with full support for multi-byte character input (Japanese, Chinese, Korean).

## Features

- **🌐 Full IME Support**: Proper Input Method Editor integration for Japanese, Chinese, Korean, and other multi-byte languages
- **📝 Multi-line Text Input**: Support for both single-line and multi-line text fields
- **🎯 Advanced Focus Management**: Click-to-focus and Tab/Shift+Tab navigation between fields
- **👁️ Visual Cursor**: Blinking cursor with customizable color and accurate positioning
- **🎨 Customizable Appearance**: Configurable borders, colors, fonts, and text alignment
- **⌨️ Text Navigation**: Arrow key navigation, Home/End keys support

## Quick Start

Add to your `Cargo.toml`:

```toml
[dependencies]
bevy = "0.17"
bevy_text_input_plus = "0.1"
```

Basic usage:

```rust
use bevy::prelude::*;
use bevy_text_input_plus::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(ImeTextInputPlusPlugin)
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
    
    // Basic text input field
    commands.spawn((
        InputIme::new(),
        Transform::from_translation(Vec3::new(0.0, 0.0, 1.0)),
    ));
}
```

## Examples

### Basic Text Input

```rust
// Simple text field
commands.spawn((
    InputIme::new(),
    Transform::from_translation(Vec3::new(0.0, 0.0, 1.0)),
));

// Text field with initial content
commands.spawn((
    InputIme::with_text("Hello, World!"),
    Transform::from_translation(Vec3::new(0.0, -50.0, 1.0)),
));

// Focused field
commands.spawn((
    InputIme::focused(),
    Transform::from_translation(Vec3::new(0.0, -100.0, 1.0)),
));
```

### Multi-line Text Field

```rust
commands.spawn((
    InputIme::multiline(),
    Transform::from_translation(Vec3::new(0.0, 0.0, 1.0)),
));
```


### Custom Styling

```rust
commands.spawn((
    InputIme::new(),
    TextFont {
        font: font_handle.clone(),
        font_size: 24.0,
        ..default()
    },
    TextColor(Color::srgb(0.2, 0.8, 0.2)),
    Transform::from_translation(Vec3::new(0.0, 0.0, 1.0)),
    TextFieldBorder {
        focused_color: Color::srgb(0.0, 0.8, 1.0),
        unfocused_color: Color::srgb(0.5, 0.5, 0.5),
        background_color: Some(Color::srgba(1.0, 1.0, 1.0, 0.1)),
        border_thickness: 2.0,
        ..default()
    },
));
```

### Advanced Configuration

```rust
commands.spawn((
    InputIme::new(),
    InputImeSettings {
        multiline: true,
        readonly: false,
        max_chars: Some(100),
        ..default()
    },
    Transform::from_translation(Vec3::new(0.0, 0.0, 1.0)),
));
```

## Configuration Options

### InputImeSettings

- `multiline`: Enable multi-line text input
- `readonly`: Make the field read-only
- `max_chars`: Set maximum character limit (Option<usize>)
- `mask_character`: Character to use for password masking (Option<char>)

### TextFieldBorder

- `enabled`: Whether to show the border
- `width`: Border width in pixels
- `height`: Border height in pixels
- `focused_color`: Border color when focused
- `unfocused_color`: Border color when not focused
- `background_color`: Background fill color (Option<Color>)
- `border_thickness`: Border line thickness

### Visual Customization

- Custom fonts via `InputIme::with_font()`
- Text colors via `InputIme::with_color()`
- Cursor colors via `CursorColor` component
- Cursor blink rate via `CursorBlink` component

## Accessing Text Content

```rust
fn read_text_system(query: Query<&InputImeState>) {
    for state in query.iter() {
        println!("Current text: {}", state.text());
        println!("Cursor position: {}", state.cursor_pos());
    }
}
```

## Keyboard Controls

- **Arrow Keys**: Move cursor
- **Home/End**: Move to start/end of line
- **Tab/Shift+Tab**: Navigate between fields
- **Backspace/Delete**: Remove characters
- **Enter**: New line (in multi-line mode)

## IME Support

The plugin fully supports Input Method Editors for multi-byte character input:

- **Preedit Text**: Shows composition text with underline
- **Candidate Window**: Proper positioning of IME candidate selection
- **Commit Events**: Seamless text insertion after composition
- **Cursor Positioning**: Accurate cursor placement during IME input

## Platform Support

- **macOS**: Full support (v0.1.0)
- **Windows/Linux**: Planned for future releases

## Examples

Run the included examples to see the plugin in action:

```bash
# Basic text input demonstration
cargo run --example basic_input

# Multi-line text with IME support
cargo run --example multiline_ime

# Focus management and Tab navigation
cargo run --example focus_input
```

## Architecture

The plugin uses Bevy's Required Components API for a clean, composable architecture:

- **InputIme**: Main component with convenience constructors
- **InputImeState**: Text content and cursor management
- **InputImeFocus**: Focus state tracking
- **ImePreEditState**: IME composition handling
- **TextFieldBorder**: Visual border configuration
- **CursorBlink**: Cursor animation control

## Contributing

Contributions are welcome! Please feel free to submit issues and pull requests.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.