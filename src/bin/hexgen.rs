//! Command-line tool for creating and inspecting DrumGen `.hex` templates.
//!
//!   hexgen blank                         print an empty grid to fill in
//!   hexgen encode <grid.txt> <OUT.HEX>   write a template from a text grid
//!   hexgen decode <FILE.HEX>             print a template as a text grid
//!
//! See `src/grid.rs` for the grid format.

use std::path::Path;
use std::process::ExitCode;

use drum_gen_template_editor::drumgen::{validate_filename, DrumGen, LAYERS, PARTS, STEPS};
use drum_gen_template_editor::grid::{format_grid, parse_grid};

const USAGE: &str = "\
Usage:
  hexgen blank                                print an empty grid to fill in
  hexgen encode <grid.txt|-> <OUT.HEX> [--force]
                                              write a template from a text grid
                                              (--force: overwrite an existing file)
  hexgen decode <FILE.HEX>                    print a template as a text grid

Output names must be 1-8 characters (A-Z, 0-9, _, -) plus .HEX, e.g. RITUAL01.HEX.
Copy the file to /DRUMGEN on the NGEN SD card.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("blank") if args.len() == 1 => {
            print!("{}", format_grid(&[[[0; STEPS]; LAYERS]; PARTS]));
            Ok(())
        }
        Some("encode") if args.len() == 3 || (args.len() == 4 && args[3] == "--force") => {
            encode(&args[1], &args[2], args.len() == 4)
        }
        Some("decode") if args.len() == 2 => decode(&args[1]),
        Some("-h") | Some("--help") | Some("help") => {
            println!("{}", USAGE);
            return ExitCode::SUCCESS;
        }
        _ => {
            eprintln!("{}", USAGE);
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("hexgen: {}", e);
            ExitCode::FAILURE
        }
    }
}

fn encode(input: &str, output: &str, force: bool) -> Result<(), String> {
    let out_path = Path::new(output);
    let file_name = out_path
        .file_name()
        .ok_or_else(|| format!("'{}' is not a file path", output))?
        .to_string_lossy();
    let normalized = validate_filename(&file_name)?;
    let out_path = out_path.with_file_name(&normalized);
    if out_path.exists() && !force {
        return Err(format!(
            "{} already exists (use --force to overwrite)",
            out_path.display()
        ));
    }

    let text = if input == "-" {
        std::io::read_to_string(std::io::stdin()).map_err(|e| format!("reading stdin: {}", e))?
    } else {
        std::fs::read_to_string(input).map_err(|e| format!("reading {}: {}", input, e))?
    };
    let matrix = parse_grid(&text).map_err(|e| format!("{}: {}", input, e))?;

    DrumGen::from_matrix(&matrix)
        .save_file(out_path.display().to_string())
        .map_err(|e| format!("writing {}: {}", out_path.display(), e))?;
    eprintln!("Wrote {}", out_path.display());
    Ok(())
}

fn decode(input: &str) -> Result<(), String> {
    let mut template = DrumGen::new();
    template
        .parse_file(input.to_string())
        .map_err(|e| format!("{}: {}", input, e))?;
    print!("{}", format_grid(&template.to_matrix()));
    Ok(())
}
