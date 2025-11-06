//! WASM bindings for pedal-steel web interface.
//!
//! This module exposes Rust functions to JavaScript via wasm-bindgen,
//! allowing web UIs to interact with the pedal-steel library.

use crate::{
    copedent::Position,
    guitar::{Guitar, NeckPositions, identify_notes_on_neck},
    tunings::tuning,
};
use rust_music_theory::{
    chord::Chord,
    note::{Note, Notes},
    scale::Scale,
};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

/// Parse a position string into a Position enum
fn parse_position(pos_str: &str) -> Result<Position, String> {
    match pos_str.to_uppercase().as_str() {
        "OPEN" => Ok(Position::Open),
        "A" => Ok(Position::A),
        "B" => Ok(Position::B),
        "C" => Ok(Position::C),
        "D" => Ok(Position::D),
        "LKL" => Ok(Position::Lkl),
        "LKV" => Ok(Position::Lkv),
        "LKR" => Ok(Position::Lkr),
        "RKL" => Ok(Position::Rkl),
        "RKR" => Ok(Position::Rkr),
        _ => Err(format!("Invalid position: {}", pos_str)),
    }
}

/// Parse multiple position strings into a Vec<Position>
fn parse_positions(pos_strs: Vec<String>) -> Result<Vec<Position>, String> {
    if pos_strs.is_empty() {
        return Ok(vec![Position::Open]);
    }

    pos_strs.iter()
        .map(|s| parse_position(s))
        .collect()
}

/// Serializable version of NeckPositions for WASM
#[derive(Serialize, Deserialize, Debug)]
pub struct WasmNeckPosition {
    pub note_name: String,
    pub string: usize,
    pub fret: usize,
}

impl From<&NeckPositions> for WasmNeckPosition {
    fn from(pos: &NeckPositions) -> Self {
        WasmNeckPosition {
            note_name: pos.note_name.clone(),
            string: pos.string,
            fret: pos.fret,
        }
    }
}

/// Get neck positions for a chord
#[wasm_bindgen]
pub fn get_chord_positions(
    tuning: &str,
    chord_name: &str,
    positions: Vec<String>,
) -> Result<JsValue, JsValue> {
    let guitar = Guitar::new("Pedal Steel", tuning);
    let position = parse_positions(positions)
        .map_err(|e| JsValue::from_str(&e))?;

    let chord = Chord::from_regex(chord_name)
        .map_err(|e| JsValue::from_str(&format!("Invalid chord: {e}")))?;

    let neck_positions = identify_notes_on_neck(&guitar, &position, &chord.notes());
    let wasm_positions: Vec<WasmNeckPosition> = neck_positions
        .iter()
        .map(WasmNeckPosition::from)
        .collect();

    serde_wasm_bindgen::to_value(&wasm_positions)
        .map_err(|e| JsValue::from_str(&format!("Serialization error: {e}")))
}

/// Get neck positions for a scale
#[wasm_bindgen]
pub fn get_scale_positions(
    tuning: &str,
    root_note: &str,
    scale_type: &str,
    positions: Vec<String>,
) -> Result<JsValue, JsValue> {
    let guitar = Guitar::new("Pedal Steel", tuning);
    let position = parse_positions(positions)
        .map_err(|e| JsValue::from_str(&e))?;

    // Create scale string in the format rust-music-theory expects
    let scale_str = format!("{} {}", root_note, scale_type);

    let scale = Scale::from_regex(&scale_str)
        .map_err(|e| JsValue::from_str(&format!("Invalid scale: {} (error: {:?})", scale_str, e)))?;

    let neck_positions = identify_notes_on_neck(&guitar, &position, &scale.notes());
    let wasm_positions: Vec<WasmNeckPosition> = neck_positions
        .iter()
        .map(WasmNeckPosition::from)
        .collect();

    serde_wasm_bindgen::to_value(&wasm_positions)
        .map_err(|e| JsValue::from_str(&format!("Serialization error: {e}")))
}

/// Get neck positions for specific notes
#[wasm_bindgen]
pub fn get_notes_positions(
    tuning_str: &str,
    notes: Vec<String>,
    positions: Vec<String>,
) -> Result<JsValue, JsValue> {
    let guitar = Guitar::new("Pedal Steel", tuning_str);
    let position = parse_positions(positions)
        .map_err(|e| JsValue::from_str(&e))?;

    // Use the tuning function to parse notes
    let notes_str = notes.join(", ");
    let pitches = tuning(&notes_str);

    if pitches.is_empty() {
        return Err(JsValue::from_str("No valid notes provided"));
    }

    let note_list: Vec<Note> = pitches.iter().map(|p| Note::new(*p, 0)).collect();

    let neck_positions = identify_notes_on_neck(&guitar, &position, &note_list);
    let wasm_positions: Vec<WasmNeckPosition> = neck_positions
        .iter()
        .map(WasmNeckPosition::from)
        .collect();

    serde_wasm_bindgen::to_value(&wasm_positions)
        .map_err(|e| JsValue::from_str(&format!("Serialization error: {e}")))
}

/// Get the default E9th tuning as a string
#[wasm_bindgen]
pub fn get_default_tuning() -> String {
    "F#, D#, G#, E, B, G#, F#, E, D, B".to_string()
}
