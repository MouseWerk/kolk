//! Kolk: lokale KI für Chat und Programmieren. Setup, Hintergrunddienst und Fenster in einem Programm.
pub mod dienst;
pub mod einrichten;
pub mod fenster;
pub mod kern;
pub mod laden;
pub mod ansicht;
pub mod netz;
pub mod vermittler;
include!(concat!(env!("OUT_DIR"), "/dateien.rs"));
