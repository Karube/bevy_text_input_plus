# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is `bevy_text_input_plus` - a Rust plugin for the Bevy game engine (v0.16) that provides IME-compatible multi-line text input fields. The project focuses on proper support for multi-byte character input (Japanese, Chinese, Korean) with IME (Input Method Editor) integration.

## Current Project State

This project is actively developed and has a working implementation:
- Core plugin structure is complete with systems for input handling, focus management, and rendering
- IME event handling with `Ime::Preedit` and `Ime::Commit` support
- Text2d-based rendering (not UI components)
- Working examples demonstrating basic functionality
- v0.1.0 targets macOS only but designed for future cross-platform compatibility

## Architecture Overview

### Core Components

1. **Plugin**: `ImeTextInputPlusPlugin` - Main entry point that registers systems and resources
2. **Bundle**: `InputImeBundle` - Contains all necessary components for a text input field
3. **Components**:
   - `InputIme` - Core text input state, cursor management, and IME handling
   - `Text2d` - Bevy's text rendering component
   - `TextFont` - Font configuration
   - `TextLayout` - Text layout configuration
   - `CursorBlink` - Cursor animation state
   - `TextInputFocus` - Focus state marker
   - `History` - Undo/redo buffer
   - `TextFieldBorder` - Border configuration for text fields
   - `BorderBackground` - Background rendering component
   - `BorderFrame` - Frame rendering component

### Key Technical Decisions

- **Rendering**: Uses Text2d (not UI) for text rendering to avoid UI system limitations
- **Font Metrics**: Uses cosmic-text for accurate character width calculations
- **IME Events**: Handles `Ime::Preedit` and `Ime::Commit` events from winit
- **Undo/Redo**: Implements history buffer with configurable depth
- **Platform**: v0.1.0 targets macOS only (x86_64 & Apple Silicon)

## Development Commands

```bash
# Build the library
cargo build

# Run tests
cargo test

# Run a specific test
cargo test test_name

# Check code without building
cargo check

# Format code
cargo fmt

# Run linter
cargo clippy

# Generate documentation
cargo doc --open

# Run examples
cargo run --example basic_input
cargo run --example multiline_mac
```

## Project Structure

```
bevy_text_input_plus/
├── src/
│   ├── lib.rs             # Plugin entry point and system registration
│   ├── components.rs      # InputIme component and related types
│   ├── bundle.rs          # InputImeBundle and CursorBundle
│   ├── prelude.rs         # Public API re-exports
│   ├── systems/           # Bevy systems
│   │   ├── input.rs       # Keyboard/IME event handling
│   │   ├── render.rs      # Text/caret/preedit rendering
│   │   ├── focus.rs       # Focus management
│   │   ├── border.rs      # Border and background rendering
│   │   └── mod.rs         # System module exports
│   ├── font_metrics.rs    # Font measurement abstraction
│   └── undo_redo.rs       # History buffer implementation
├── examples/
│   ├── basic_input.rs     # Simple single-line example
│   └── multiline_mac.rs   # Multi-line with IME demo
└── assets/
    └── NotoSansJP-Regular.otf  # Japanese font for testing
```

## Key Dependencies

- `bevy = "0.16"` (exact version)
- `cosmic-text = "0.12"` for font metrics and text layout

## IME Event Handling

The core of this plugin is proper IME event handling:
- `KeyboardInput` - Regular keyboard input for English text
- `Ime::Preedit` - IME composition text (shows candidate text)
- `Ime::Commit` - Finalized IME text (confirms input)
- Updates `Window.ime_position` for candidate window positioning

## Testing Approach

1. Unit tests for:
   - Font metrics calculations
   - Undo/redo buffer operations
   - Text manipulation logic in `InputIme`

2. Integration tests:
   - IME event processing
   - Multi-line text handling
   - Focus management

3. Manual testing required for:
   - IME candidate window positioning
   - Japanese/Chinese/Korean input
   - macOS-specific IME behavior

## Important Notes

- The project uses Text2d components, not UI components (Text2dBundle was removed in Bevy 0.15)
- Each text field manages its own font configuration - no global font settings
- Focus on macOS for v0.1.0, but architecture designed for cross-platform compatibility
- Performance target: 60 FPS with 10,000 characters across 20 lines
- Memory target: ≤ 1 MiB for 10,000 character buffer

## System Architecture

The plugin uses a chained system approach to ensure proper execution order:

**Phase 1 - Input Processing** (chained before RenderSystems):
1. Focus management systems (`focus_system`, `tab_focus_system`, `ensure_focus_state`)
2. Input systems (`keyboard_input_system`, `ime_event_system`)

**Phase 2 - Rendering** (in RenderSystems set):
1. Text rendering (`text_render_system`)
2. IME position updates (`ime_position_system`)
3. Border management (`border_management_system`, `border_color_update_system`)

**Other schedules**:
- `Startup`: Cursor blink setup
- `PostStartup`: Focus state initialization

Systems are registered with `.chain()` and system sets to guarantee proper execution order.

## File Encoding

- **ALL files in this project MUST be saved in UTF-8 encoding**
- This is critical for proper handling of multi-byte characters (Japanese, Chinese, Korean)
- Ensure your editor is configured to save files as UTF-8

## Current Known Issues

Based on the todo.md file, current development priorities are:

### Medium Priority Issues
- **Cursor Display**: Cursor visibility and positioning improvements needed
- **Preedit Display**: IME composition text underline display missing

### Low Priority Features (Future Development)
- **Keyboard Shortcuts**: Ctrl+A, Ctrl+C, Ctrl+V support
- **Multi-line Support**: Enter key for line breaks
- **Text Selection**: Mouse drag and Shift+arrow selection

### Implemented Features
- IME candidate window positioning (uses TextLayoutInfo and updates `window.ime_position`)
- Border rendering system for text fields
- Basic text input and IME integration

## Future Versions

v0.2+ will add:
- Text selection and copy/paste
- Mouse drag selection
- Extended keyboard shortcuts
- Cross-platform support (Windows, Linux, Web)

## Development Guidelines

### Using Context7 for Bevy Documentation
Always use context7 to refer to the Bevy 0.16 documentation when you need to look up Bevy-specific APIs or patterns.

### Code Style
- Follow Rust idioms and conventions
- Use `cargo fmt` before committing
- Run `cargo clippy` to catch common issues
- Ensure all files are saved in UTF-8 encoding

### Testing Before Changes
- Run `cargo test` to ensure existing tests pass
- Run `cargo check` for quick compilation checks
- Test examples with `cargo run --example basic_input` or `cargo run --example multiline_mac`

## External References and Helpful Resources

- If you have any problems or questions, always refer to https://github.com/bevyengine/bevy/tree/main/examples

## Documentation Reference Guidelines

- Always use deepwiki to refer to the bevy0.16 documentation