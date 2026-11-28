//! Plain-text grid format for DrumGen templates, used by the `hexgen` CLI.
//!
//! A grid is 12 rows of 32 values, one row per (part, layer) in this order:
//! part 1 hard, part 1 medium, part 1 soft, part 2 hard, ... part 4 soft.
//! Values are 0-10 (probability in tens of percent); `.` is accepted as 0.
//! Everything after `#` on a line is a comment, and blank lines are ignored.

use crate::drumgen::{PatternMatrix, LAYERS, LAYER_VELOCITIES, MAX_STEP_VALUE, PARTS, STEPS};

const LAYER_NAMES: [&str; LAYERS] = ["hard", "medium", "soft"];

pub fn parse_grid(text: &str) -> Result<PatternMatrix, String> {
    let mut matrix = [[[0; STEPS]; LAYERS]; PARTS];
    let mut row = 0;
    for (line_no, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if row >= PARTS * LAYERS {
            return Err(format!(
                "line {}: too many rows (expected {})",
                line_no + 1,
                PARTS * LAYERS
            ));
        }
        let values: Vec<&str> = line.split_whitespace().collect();
        if values.len() != STEPS {
            return Err(format!(
                "line {}: expected {} values, found {}",
                line_no + 1,
                STEPS,
                values.len()
            ));
        }
        let (part, layer) = (row / LAYERS, row % LAYERS);
        for (step, token) in values.iter().enumerate() {
            let value: u8 = if *token == "." {
                0
            } else {
                token
                    .parse()
                    .map_err(|_| format!("line {}: '{}' is not a number", line_no + 1, token))?
            };
            if value > MAX_STEP_VALUE {
                return Err(format!(
                    "line {}: value {} at step {} is above {}",
                    line_no + 1,
                    value,
                    step + 1,
                    MAX_STEP_VALUE
                ));
            }
            matrix[part][layer][step] = value;
        }
        row += 1;
    }
    if row != PARTS * LAYERS {
        return Err(format!(
            "expected {} rows, found {}",
            PARTS * LAYERS,
            row
        ));
    }
    Ok(matrix)
}

pub fn format_grid(matrix: &PatternMatrix) -> String {
    let mut out = String::new();
    out.push_str("# DrumGen template grid: 12 rows x 32 steps, values 0-10 (x10 = % chance)\n");
    out.push_str("#        1 . . . 5 . . . 9 . . . 13. . . 17. . . 21. . . 25. . . 29. . .\n");
    for part in 0..PARTS {
        out.push_str(&format!("\n# Part {}\n", part + 1));
        for layer in 0..LAYERS {
            let row: Vec<String> = matrix[part][layer]
                .iter()
                .map(|v| v.to_string())
                .collect();
            out.push_str(&format!(
                "{}  # {} ({})\n",
                row.join(" "),
                LAYER_NAMES[layer],
                LAYER_VELOCITIES[layer]
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_then_parse_round_trips() {
        let mut m = [[[0; STEPS]; LAYERS]; PARTS];
        for p in 0..PARTS {
            for l in 0..LAYERS {
                for s in 0..STEPS {
                    m[p][l][s] = ((p + l * 2 + s) % 11) as u8;
                }
            }
        }
        assert_eq!(parse_grid(&format_grid(&m)).unwrap(), m);
    }

    #[test]
    fn dot_means_zero() {
        let row = ". ".repeat(STEPS);
        let text = format!("{}\n", row).repeat(PARTS * LAYERS);
        assert_eq!(parse_grid(&text).unwrap(), [[[0; STEPS]; LAYERS]; PARTS]);
    }

    #[test]
    fn rejects_bad_input() {
        let good_row = format!("{}\n", "0 ".repeat(STEPS));
        // too few rows
        assert!(parse_grid(&good_row.repeat(11)).is_err());
        // too many rows
        assert!(parse_grid(&good_row.repeat(13)).is_err());
        // short row
        let short = format!("{}{}\n", good_row.repeat(11), "0 ".repeat(31));
        assert!(parse_grid(&short).is_err());
        // out of range value
        let big = format!("{}11 {}\n", good_row.repeat(11), "0 ".repeat(31));
        assert!(parse_grid(&big).unwrap_err().contains("above"));
        // non-number
        let junk = format!("{}x {}\n", good_row.repeat(11), "0 ".repeat(31));
        assert!(parse_grid(&junk).is_err());
    }
}
