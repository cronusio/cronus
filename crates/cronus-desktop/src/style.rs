//! The style table, `style.ron`, as constants: the sizes and spaces of the layout. The build reads
//! the table and writes a constant for each name in it, so that a number is changed in the table
//! and nowhere else. The colours are in `palettes`.

include!(concat!(env!("OUT_DIR"), "/style.rs"));
