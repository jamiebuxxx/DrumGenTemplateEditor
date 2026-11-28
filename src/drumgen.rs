#![allow(dead_code)]
use rand::prelude::*;
use std::fs;
use std::io::prelude::*;
use log::{info, debug, warn};

/// Number of drum parts (lanes) in a template.
pub const PARTS: usize = 4;
/// Number of velocity layers per part. Index 0 = 127 (hard), 1 = 100 (medium), 2 = 60 (soft).
pub const LAYERS: usize = 3;
/// Number of 16th-note steps per sequence.
pub const STEPS: usize = 32;
/// Maximum step value (probability in tens of percent: 10 = 100%).
pub const MAX_STEP_VALUE: u8 = 10;
/// Velocity sent for each layer index.
pub const LAYER_VELOCITIES: [u8; LAYERS] = [127, 100, 60];
/// Encoded size of one sequence (two 4-bit steps per byte).
pub const SEQUENCE_BYTES: usize = STEPS / 2;
/// Encoded size of one part.
pub const PART_BYTES: usize = SEQUENCE_BYTES * LAYERS;
/// Encoded size of a whole template file. There is no header or checksum.
pub const TEMPLATE_BYTES: usize = PART_BYTES * PARTS;

/// A template as plain step values: `matrix[part][layer][step]`.
pub type PatternMatrix = [[[u8; STEPS]; LAYERS]; PARTS];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    TooShort { len: usize },
}

impl std::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DecodeError::TooShort { len } => write!(
                f,
                "template data is {} bytes, expected {}",
                len, TEMPLATE_BYTES
            ),
        }
    }
}

impl std::error::Error for DecodeError {}

/// Check that `filename` is a valid DrumGen template name for the NGEN SD card:
/// a stem of 1-8 characters (A-Z, 0-9, `_`, `-`) and a `.hex` extension
/// (case-insensitive). Returns the normalized upper-case name, e.g. `RITUAL01.HEX`.
pub fn validate_filename(filename: &str) -> Result<String, String> {
    let (stem, ext) = filename
        .rsplit_once('.')
        .ok_or_else(|| format!("'{}' has no .hex extension", filename))?;
    if !ext.eq_ignore_ascii_case("hex") {
        return Err(format!("'{}' must use the .hex extension", filename));
    }
    if stem.is_empty() || stem.len() > 8 {
        return Err(format!(
            "'{}' name must be 1-8 characters (got {})",
            filename,
            stem.len()
        ));
    }
    if let Some(c) = stem
        .chars()
        .find(|c| !(c.is_ascii_alphanumeric() || *c == '_' || *c == '-'))
    {
        return Err(format!(
            "'{}' contains '{}'; use only A-Z, 0-9, _ and -",
            filename, c
        ));
    }
    Ok(format!("{}.HEX", stem.to_ascii_uppercase()))
}

#[derive(Debug, Copy, Clone)]
/*
    DrumGenSequence is a struct that represents a sequence of 32 steps.
    Each step can have a value between 0 - 10 that determines the probability of the step (also from 0-10).
    The sequence is stored in an array of 32 u8 values.
*/
pub struct DrumGenSequence {
    pub steps: [u8; 32],
}

impl DrumGenSequence {
    pub fn new() -> DrumGenSequence {
        DrumGenSequence {
            steps: [0; 32],
        }
    }
    
    pub fn set_step(&mut self, step: usize, value: u8) {
        match step {
            0..=31 => {
                let final_value = match value {
                    0..=15 => value,
                    16..=255 => 15,
                };
                self.steps[step] = final_value
            },
            _ => panic!("Step out of range"),
        }
    }

    /*
        Encode the sequence to a byte array.
    */
    pub fn convert(&self) -> Vec<u8> {
        let mut result: Vec<u8> = vec![0; 16];
        for i in 0..self.steps.len() {
            let step_value = self.steps[i];
            let index = i / 2;
            if i % 2 == 0 {
                result[index] = (step_value % 16) & 15;
            } else {
                let mut value = (step_value % 16) & 15;
                value = value << 4;
                result[index] = result[index] | value;
            }

        }
        result
    }

    pub fn decode(&mut self, data: Vec<u8>) {
        debug!("Decoding data: {:?} ({} bytes)", data, data.len());
        for i in 0..self.steps.len() {
            let index = i / 2;
            let value = data[index];
            debug!("i: {}, index: {}, value: {}", i, index, value);
            if i % 2 == 0 {
                self.steps[i] = value & 15;
            } else {
                self.steps[i] = value >> 4;
            }
        }
    }

    pub fn randomize(&mut self, min: u8, max: u8, probability: u8) {
        // Create random object
        let mut rng = rand::thread_rng();
        for i in 0..self.steps.len() {
            // Generate random value between 0 - 10
            if rng.gen_range(0..100) < probability {
                if min > max {
                    let value : u8 = rng.gen_range(max..min) as u8;
                    self.set_step(i, value);

                } else 
                if max - min == 0 {
                    self.set_step(i, min);
                } else {
                    let value : u8 = rng.gen_range(min..max) as u8;
                    self.set_step(i, value);
                }
            }
        }
    }

    pub fn repeat(&mut self, start: usize, steps: usize) {
        for i in start..self.steps.len() {
            let step = self.steps[start + ((i - start) % steps)];
            self.set_step(i, step);
        }
    }

    pub fn get_step(&self, step: usize) -> u8 {
        if step < self.steps.len() {
            self.steps[step]
        } else {
            0
        }
    }

    pub fn shift(&mut self, value: i8) {
        let mut new_steps: [u8; 32] = [0; 32];
        for i in 0..self.steps.len() {
            let index: i16 = (i as i16 + value as i16) % self.steps.len() as i16;
            if index < 0 {
                new_steps[i] = self.steps[(self.steps.len() as i16 + index) as usize];
            } else {
                new_steps[i] = self.steps[index as usize];
            }
        }
        self.steps = new_steps;
    }

    pub fn add(&mut self, value:i8) {
        for i in 0..self.steps.len() {
            let mut new_value = self.steps[i] as i8 + value;
            new_value = {
                if new_value < 0 {
                    0
                } else if new_value > 10 {
                    10
                } else {
                    new_value
                }
            };
            self.steps[i] = new_value as u8;
        }
    }

    pub fn clear(&mut self) {
        for i in 0..self.steps.len() {
            self.steps[i] = 0;
        }
    }
}

#[derive(Debug, Copy, Clone)]
pub struct DrumGenLayer {
    pub sequence: [DrumGenSequence; 3]
}

impl DrumGenLayer {
    pub fn new() -> DrumGenLayer {
        DrumGenLayer {
            sequence: [DrumGenSequence::new(); 3]
        }
    }

    pub fn convert(&self) -> Vec<u8> {
        let mut result: Vec<u8> = vec![0; 48];
        for i in 0..self.sequence.len() {
            let sequence = &self.sequence[i];
            let sequence_result = sequence.convert();
            for j in 0..sequence_result.len() {
                let index = j + (i * 16);
                result[index] = sequence_result[j];
            }
        }
        result
    }

    pub fn decode(&mut self, data: Vec<u8>) {
        for i in 0..self.sequence.len() {
            let mut sequence_data: Vec<u8> = Vec::new();
            for j in 0..16 {
                let index = j + (i * 16);
                sequence_data.push(data[index]);
            }
            self.sequence[i].decode(sequence_data);
        }
    }
}

#[derive(Debug, Copy, Clone)]
pub struct DrumGen {
    pub parts: [DrumGenLayer; 4]
}

impl DrumGen {
    pub fn new() -> DrumGen {
        DrumGen {
            parts: [DrumGenLayer::new(); 4]
        }
    }

    pub fn convert(&self) -> Vec<u8> {
        let mut result: Vec<u8> = Vec::new();
        for i in 0..self.parts.len() {
            let layer = &self.parts[i];
            let layer_result = layer.convert();
            for j in 0..layer_result.len() {
                result.push(layer_result[j]);
            }
        }
        result
    }

    /// Build a template from plain step values (`matrix[part][layer][step]`).
    /// Values above `MAX_STEP_VALUE` are clamped.
    pub fn from_matrix(matrix: &PatternMatrix) -> DrumGen {
        let mut template = DrumGen::new();
        for p in 0..PARTS {
            for l in 0..LAYERS {
                for s in 0..STEPS {
                    template.parts[p].sequence[l].set_step(s, matrix[p][l][s].min(MAX_STEP_VALUE));
                }
            }
        }
        template
    }

    /// Return the template as plain step values (`matrix[part][layer][step]`).
    pub fn to_matrix(&self) -> PatternMatrix {
        let mut matrix = [[[0; STEPS]; LAYERS]; PARTS];
        for p in 0..PARTS {
            for l in 0..LAYERS {
                matrix[p][l] = self.parts[p].sequence[l].steps;
            }
        }
        matrix
    }

    /// Load a template from disk. On error the template is left unchanged.
    pub fn parse_file(&mut self, filepath: String) -> std::io::Result<()> {
        let mut file = fs::File::open(&filepath)?;

        // Read file content and parse to bytes
        let mut data: Vec<u8> = Vec::new();
        file.read_to_end(&mut data)?;
        info!("Parsing file: {}", filepath);
        info!("File size: {}", data.len());
        debug!("File content: {:?}", data);
        self.decode(data)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
    }

    pub fn save_file(&self, filepath: String) -> std::io::Result<()> {
        let mut file = fs::File::create(&filepath)?;
        let data = self.convert();
        // Save data to file
        info!("Saving file to: {}", filepath);
        file.write_all(&data)?;
        info!("File size: {}", data.len());
        debug!("File content: {:?}", data);
        Ok(())
    }

    /// Decode raw template bytes. Fails without changing the template if
    /// `data` is shorter than `TEMPLATE_BYTES`; extra trailing bytes are ignored.
    pub fn decode(&mut self, data: Vec<u8>) -> Result<(), DecodeError> {
        if data.len() < TEMPLATE_BYTES {
            return Err(DecodeError::TooShort { len: data.len() });
        }
        if data.len() > TEMPLATE_BYTES {
            warn!(
                "Template data is {} bytes; ignoring {} trailing bytes",
                data.len(),
                data.len() - TEMPLATE_BYTES
            );
        }
        for i in 0..self.parts.len() {
            let mut layer_data: Vec<u8> = Vec::new();
            for j in 0..48 {
                let index = j + (i * 48);
                layer_data.push(data[index]);
            }
            self.parts[i].decode(layer_data);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A matrix where every cell gets a distinct-ish value in 0..=10.
    fn sample_matrix() -> PatternMatrix {
        let mut m = [[[0; STEPS]; LAYERS]; PARTS];
        for p in 0..PARTS {
            for l in 0..LAYERS {
                for s in 0..STEPS {
                    m[p][l][s] = ((p * 7 + l * 5 + s * 3) % 11) as u8;
                }
            }
        }
        m
    }

    #[test]
    fn encoded_size_is_192_bytes() {
        assert_eq!(TEMPLATE_BYTES, 192);
        assert_eq!(DrumGen::new().convert().len(), TEMPLATE_BYTES);
    }

    #[test]
    fn round_trip_preserves_every_step() {
        let m = sample_matrix();
        let bytes = DrumGen::from_matrix(&m).convert();
        let mut decoded = DrumGen::new();
        decoded.decode(bytes).unwrap();
        assert_eq!(decoded.to_matrix(), m);
    }

    #[test]
    fn last_step_survives_decode() {
        let mut m = [[[0; STEPS]; LAYERS]; PARTS];
        for p in 0..PARTS {
            for l in 0..LAYERS {
                m[p][l][STEPS - 1] = MAX_STEP_VALUE;
            }
        }
        let mut decoded = DrumGen::new();
        decoded.decode(DrumGen::from_matrix(&m).convert()).unwrap();
        assert_eq!(decoded.to_matrix(), m);
    }

    #[test]
    fn byte_layout_matches_spec() {
        // part 2, layer 1 (medium), steps 4 (even -> low nibble) and 5 (odd -> high nibble)
        let mut m = [[[0; STEPS]; LAYERS]; PARTS];
        m[2][1][4] = 3;
        m[2][1][5] = 9;
        let bytes = DrumGen::from_matrix(&m).convert();
        let offset = 2 * PART_BYTES + 1 * SEQUENCE_BYTES + 4 / 2;
        assert_eq!(bytes[offset], 0x93);
        assert_eq!(bytes.iter().filter(|b| **b != 0).count(), 1);
    }

    #[test]
    fn from_matrix_clamps_to_max() {
        let mut m = [[[0; STEPS]; LAYERS]; PARTS];
        m[0][0][0] = 200;
        assert_eq!(DrumGen::from_matrix(&m).to_matrix()[0][0][0], MAX_STEP_VALUE);
    }

    #[test]
    fn short_data_is_rejected_without_changes() {
        let m = sample_matrix();
        let mut template = DrumGen::from_matrix(&m);
        let err = template.decode(vec![0xFF; 100]).unwrap_err();
        assert_eq!(err, DecodeError::TooShort { len: 100 });
        assert_eq!(template.to_matrix(), m);
    }

    #[test]
    fn trailing_bytes_are_ignored() {
        let m = sample_matrix();
        let mut bytes = DrumGen::from_matrix(&m).convert();
        bytes.extend_from_slice(&[0xAA; 8]);
        let mut decoded = DrumGen::new();
        decoded.decode(bytes).unwrap();
        assert_eq!(decoded.to_matrix(), m);
    }

    #[test]
    fn file_round_trip() {
        let path = std::env::temp_dir().join(format!("drumgen_test_{}.hex", std::process::id()));
        let path_str = path.display().to_string();
        let m = sample_matrix();
        DrumGen::from_matrix(&m).save_file(path_str.clone()).unwrap();
        assert_eq!(fs::metadata(&path).unwrap().len(), TEMPLATE_BYTES as u64);
        let mut loaded = DrumGen::new();
        loaded.parse_file(path_str).unwrap();
        let _ = fs::remove_file(&path);
        assert_eq!(loaded.to_matrix(), m);
    }

    #[test]
    fn missing_file_is_an_error() {
        let mut t = DrumGen::new();
        assert!(t.parse_file("/nonexistent/dir/NOPE.HEX".to_string()).is_err());
    }

    #[test]
    fn filename_validation() {
        assert_eq!(validate_filename("JASBEAT.HEX").unwrap(), "JASBEAT.HEX");
        assert_eq!(validate_filename("ritual01.hex").unwrap(), "RITUAL01.HEX");
        assert_eq!(validate_filename("DGT_0001.Hex").unwrap(), "DGT_0001.HEX");
        assert!(validate_filename("TOOLONG99.HEX").is_err());
        assert!(validate_filename(".HEX").is_err());
        assert!(validate_filename("BEAT.TXT").is_err());
        assert!(validate_filename("BEAT").is_err());
        assert!(validate_filename("MY BEAT.HEX").is_err());
        assert!(validate_filename("BEAT.1.HEX").is_err());
    }
}

