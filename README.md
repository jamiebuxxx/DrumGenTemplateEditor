# DrumGen Template Editor for NGEN

## About

GUI-based template editor for the [DrumGen generator](https://ngen.spektroaudio.com/generators/#drumgen) available in [NGEN – Algorithmic MIDI Workstation](https://spektroaudio.com/ngen).

![](images/editor_screenshot.png)

The editor is written in Rust and it uses the [egui](https://egui.rs) + eframe framework.

## Installation

### macOS

1 - [Download the latest version for macOS](https://github.com/SpektroAudio/DrumGenTemplateEditor/releases/download/v0.1.1/drumgen_template_editor-macos-v0.1.1.zip)

2 - Extract the zip file and move the .app file to the Applications folder

3 - Open the Terminal application and run ```xattr -d com.apple.quarantine /Applications/DrumGen\ Template\ Editor.app``` to remove macOS quarantine

### Windows / Linux

1 - Make sure you have Rust installed. If not, you can install it by following the instructions at [rustup.rs](https://rustup.rs)

2 - Clone this repository: ```git clone https://github.com/SpektroAudio/DrumGenTemplateEditor.git && cd DrumGenTemplateEditor```

3 - Run `cargo run --release` in the root of the repository.  

## Usage

The editor lets you create new DrumGen templates, load and edit existing ones, and save them to disk as .hex files.

Each template contains 32-step probability sequences for 4 parts with 3 velocity layers each that can be edited using the sliders.  

The editor also includes options for randomizing layers (with adjustable random settings) and shifting the sequence back and forth.

It's also possible to edit multiple steps in the same layer at once by holding down numbers 1-8 on the keyboard while dragging the sliders.

*Attention*: DrumGen HEX filenames must have at most 8 characters and the .hex extension (e.g. `drum0001.hex`).

To use your templates in NGEN, copy the .hex file created to the DRUMGEN folder (/DRUMGEN) on your NGEN SD card.

## Command-line tool (`hexgen`)

`hexgen` creates and inspects templates from plain-text grids, without the GUI:

```sh
cargo run --bin hexgen -- blank > beat.txt              # empty grid to fill in
cargo run --bin hexgen -- encode beat.txt RITUAL01.HEX  # grid -> template
cargo run --bin hexgen -- decode RITUAL01.HEX           # template -> grid
```

A grid has 12 rows of 32 values (0-10, where 10 = 100% probability; `.` also means 0). The rows go part 1 hard (velocity 127), part 1 medium (100), part 1 soft (60), part 2 hard, and so on through part 4 soft. Text after `#` is a comment. `encode` rejects names that NGEN can't load and won't overwrite an existing file unless you pass `--force`.

## File format

A template is exactly 192 bytes of raw binary with no header or checksum: 4 parts × 3 velocity layers × 16 bytes. Each byte holds two steps; the even step is in the low nibble and the odd step in the high nibble. The byte for a step is at `part * 48 + layer * 16 + step / 2`. See `src/drumgen.rs`.

## Development

```sh
cargo run --release        # GUI editor
cargo test                 # format, grid and filename tests
cargo bundle --release     # macOS .app (requires cargo-bundle)
```

---

For more information about NGEN, visit [spektroaudio.com](https://spektroaudio.com).
