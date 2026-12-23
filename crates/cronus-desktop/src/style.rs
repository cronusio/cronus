//! The named values of the style table, `style.ron`, as constants: sizes and spaces of the layout.
//! The build reads the table and writes a constant for each of them, so that a number is changed in
//! the table and nowhere else. The parts of the table are in `sheet`, the colours in `palettes`.

include!(concat!(env!("OUT_DIR"), "/style.rs"));
