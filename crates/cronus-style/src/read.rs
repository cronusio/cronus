//! Reading a table. The text goes through seeds of `serde` rather than into a value of RON: such a
//! value keeps one of two things written under the same name, loses the names inside curly brackets
//! and no longer knows on which line anything stood.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::de::{DeserializeSeed, Deserializer, Error as _, IgnoredAny, MapAccess, SeqAccess};
use serde::de::{Unexpected, Visitor};

use crate::part::{PROPERTIES, Sides, Slot};
use crate::{Error, Names, PartStyle, Sheet, Written};

/// The block of the named values.
const VALUES: &str = "values";

type Values = BTreeMap<String, f32>;

pub(crate) fn sheet(text: &str, names: Names) -> Result<Sheet, Error> {
    // Some editors begin a file with a byte order mark.
    let text = text.trim_start_matches('\u{feff}');
    // The values first, so that they may stand anywhere in the table.
    let values = seeded(text, OnlyValues)?;
    let mut parts = BTreeMap::new();
    let whole = Block {
        names,
        values: &values,
        parts: &mut parts,
        path: String::new(),
        variant: None,
    };
    seeded(text, whole)?;
    Ok(Sheet { values, parts })
}

fn seeded<'t, S: DeserializeSeed<'t>>(text: &'t str, seed: S) -> Result<S::Value, Error> {
    ron::Options::default()
        .from_str_seed(text, seed)
        .map_err(|error| Error {
            line: error.span.start.line,
            column: error.span.start.col,
            reason: error.code.to_string(),
        })
}

/// The next name of a block, which must be the first of its kind there.
fn next_name<'de, A: MapAccess<'de>>(
    map: &mut A,
    seen: &mut BTreeSet<String>,
) -> Result<Option<String>, A::Error> {
    let Some(name) = map.next_key::<String>()? else {
        return Ok(None);
    };
    if !seen.insert(name.clone()) {
        return Err(A::Error::custom(format!("`{name}` is written twice")));
    }
    Ok(Some(name))
}

/// The whole table, of which only the named values are taken.
struct OnlyValues;

impl<'de> DeserializeSeed<'de> for OnlyValues {
    type Value = Values;

    fn deserialize<D: Deserializer<'de>>(self, table: D) -> Result<Values, D::Error> {
        table.deserialize_struct("", &[], self)
    }
}

impl<'de> Visitor<'de> for OnlyValues {
    type Value = Values;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a table in round brackets")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Values, A::Error> {
        let mut values = Values::new();
        while let Some(name) = map.next_key::<String>()? {
            if name == VALUES {
                values = map.next_value_seed(NamedValues)?;
            } else {
                map.next_value::<IgnoredAny>()?;
            }
        }
        Ok(values)
    }
}

/// The block of the named values. A value may refer to one above it.
struct NamedValues;

impl<'de> DeserializeSeed<'de> for NamedValues {
    type Value = Values;

    fn deserialize<D: Deserializer<'de>>(self, block: D) -> Result<Values, D::Error> {
        block.deserialize_struct("", &[], self)
    }
}

impl<'de> Visitor<'de> for NamedValues {
    type Value = Values;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("named values in round brackets")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Values, A::Error> {
        let (mut values, mut seen) = (Values::new(), BTreeSet::new());
        while let Some(name) = next_name(&mut map, &mut seen)? {
            let value = map.next_value_seed(Number {
                values: &values,
                negative: true,
            })?;
            values.insert(name, value);
        }
        Ok(values)
    }
}

/// A block of the table: the whole of it, a part, a group of parts or a variant.
struct Block<'a> {
    names: Names,
    values: &'a Values,
    parts: &'a mut BTreeMap<String, Written>,
    /// The blocks it stands in and its own name, joined by dots, without that of a variant.
    path: String,
    /// The variant it says something of.
    variant: Option<String>,
}

impl Block<'_> {
    fn is_whole(&self) -> bool {
        self.path.is_empty()
    }

    fn is_part(&self) -> bool {
        self.names.parts.contains(&self.path.as_str())
    }

    /// The path of what is called `name` in this block.
    fn inside(&self, name: &str) -> String {
        if self.is_whole() {
            name.to_owned()
        } else {
            format!("{}.{name}", self.path)
        }
    }

    /// The names that `paths` have in this block.
    fn names_in(&self, paths: &'static [&'static str]) -> BTreeSet<&'static str> {
        let start = self.inside("");
        paths
            .iter()
            .filter_map(|path| path.strip_prefix(start.as_str()))
            .filter_map(|rest| rest.split('.').next())
            .collect()
    }

    /// The variants this block may hold. One stands straight in the block it varies, not inside
    /// another variant.
    fn variants(&self) -> BTreeSet<&'static str> {
        if self.variant.is_some() {
            return BTreeSet::new();
        }
        let start = self.inside("");
        self.names
            .variants
            .iter()
            .filter_map(|path| path.strip_prefix(start.as_str()))
            .filter(|rest| !rest.contains('.'))
            .collect()
    }

    /// Why `name` cannot stand in this block.
    fn unknown(&self, name: &str) -> String {
        let mut known: Vec<&str> = Vec::new();
        if self.is_whole() {
            known.push(VALUES);
        }
        known.extend(self.names_in(self.names.parts));
        known.extend(self.variants());
        if self.is_part() {
            known.extend(PROPERTIES);
        }
        let place = if self.is_whole() {
            "the table".to_owned()
        } else {
            format!("`{}`", self.path)
        };
        format!(
            "`{name}` is not known in {place}, which can hold: {}",
            known.join(", ")
        )
    }

    /// The style this block writes to.
    fn style(&mut self) -> &mut PartStyle {
        let written = self.parts.entry(self.path.clone()).or_default();
        match &self.variant {
            Some(variant) => written.variants.entry(variant.clone()).or_default(),
            None => &mut written.always,
        }
    }
}

impl<'de> DeserializeSeed<'de> for Block<'_> {
    type Value = ();

    fn deserialize<D: Deserializer<'de>>(self, block: D) -> Result<(), D::Error> {
        block.deserialize_struct("", &[], self)
    }
}

impl<'de> Visitor<'de> for Block<'_> {
    type Value = ();

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a block in round brackets")
    }

    fn visit_map<A: MapAccess<'de>>(mut self, mut map: A) -> Result<(), A::Error> {
        let mut seen = BTreeSet::new();
        while let Some(name) = next_name(&mut map, &mut seen)? {
            let name = name.as_str();
            if self.is_whole() && name == VALUES {
                map.next_value::<IgnoredAny>()?;
            } else if self.is_part() && PROPERTIES.contains(&name) {
                let values = self.values;
                let negative = name.starts_with("margin");
                match self.style().slot(name) {
                    Some(Slot::One(place)) => {
                        *place = Some(map.next_value_seed(Number { values, negative })?);
                    }
                    Some(Slot::Sides(place)) => {
                        *place = map.next_value_seed(EachSide { values, negative })?;
                    }
                    Some(Slot::Both(width, height)) => {
                        let value = map.next_value_seed(Number { values, negative })?;
                        (*width, *height) = (Some(value), Some(value));
                    }
                    None => return Err(A::Error::custom(self.unknown(name))),
                }
            } else {
                let (path, variant) = if self.variants().contains(name) {
                    (self.path.clone(), Some(name.to_owned()))
                } else if self.names_in(self.names.parts).contains(name) {
                    (self.inside(name), self.variant.clone())
                } else {
                    return Err(A::Error::custom(self.unknown(name)));
                };
                map.next_value_seed(Block {
                    names: self.names,
                    values: self.values,
                    parts: &mut *self.parts,
                    path,
                    variant,
                })?;
            }
        }
        Ok(())
    }
}

/// A number, or the name of a value.
#[derive(Clone, Copy)]
struct Number<'a> {
    values: &'a Values,
    /// Whether it may be under zero.
    negative: bool,
}

impl Number<'_> {
    fn checked<E: serde::de::Error>(self, number: f64) -> Result<f32, E> {
        let number = number as f32;
        if !number.is_finite() {
            return Err(E::custom("the number is too large"));
        }
        if number < 0.0 && !self.negative {
            return Err(E::custom("only a margin can be under zero"));
        }
        Ok(number)
    }

    fn named<E: serde::de::Error>(self, written: &str) -> Result<f32, E> {
        let Some(name) = written.strip_prefix('$') else {
            return Err(E::custom(format!(
                "\"{written}\" is not a number; a named value is written \"$name\""
            )));
        };
        match self.values.get(name) {
            Some(value) => self.checked(f64::from(*value)),
            None => Err(E::custom(format!("there is no value `{name}` to refer to"))),
        }
    }
}

impl<'de> DeserializeSeed<'de> for Number<'_> {
    type Value = f32;

    fn deserialize<D: Deserializer<'de>>(self, number: D) -> Result<f32, D::Error> {
        number.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Number<'_> {
    type Value = f32;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a number or \"$name\"")
    }

    fn visit_i64<E: serde::de::Error>(self, number: i64) -> Result<f32, E> {
        self.checked(number as f64)
    }

    fn visit_u64<E: serde::de::Error>(self, number: u64) -> Result<f32, E> {
        self.checked(number as f64)
    }

    fn visit_f64<E: serde::de::Error>(self, number: f64) -> Result<f32, E> {
        self.checked(number)
    }

    fn visit_str<E: serde::de::Error>(self, name: &str) -> Result<f32, E> {
        self.named(name)
    }

    // A word without quotes.
    fn visit_unit<E: serde::de::Error>(self) -> Result<f32, E> {
        Err(E::invalid_type(Unexpected::Other("a word"), &self))
    }
}

/// A number for every side, or a list of two or four of them.
struct EachSide<'a> {
    values: &'a Values,
    negative: bool,
}

impl EachSide<'_> {
    fn number(&self) -> Number<'_> {
        Number {
            values: self.values,
            negative: self.negative,
        }
    }
}

impl<'de> DeserializeSeed<'de> for EachSide<'_> {
    type Value = Sides;

    fn deserialize<D: Deserializer<'de>>(self, sides: D) -> Result<Sides, D::Error> {
        sides.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for EachSide<'_> {
    type Value = Sides;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a number, \"$name\", or a list of two or four of them")
    }

    fn visit_i64<E: serde::de::Error>(self, number: i64) -> Result<Sides, E> {
        self.number()
            .visit_i64(number)
            .map(|side| Sides::new([side; 4]))
    }

    fn visit_u64<E: serde::de::Error>(self, number: u64) -> Result<Sides, E> {
        self.number()
            .visit_u64(number)
            .map(|side| Sides::new([side; 4]))
    }

    fn visit_f64<E: serde::de::Error>(self, number: f64) -> Result<Sides, E> {
        self.number()
            .visit_f64(number)
            .map(|side| Sides::new([side; 4]))
    }

    fn visit_str<E: serde::de::Error>(self, name: &str) -> Result<Sides, E> {
        self.number()
            .visit_str(name)
            .map(|side| Sides::new([side; 4]))
    }

    fn visit_unit<E: serde::de::Error>(self) -> Result<Sides, E> {
        Err(E::invalid_type(Unexpected::Other("a word"), &self))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut list: A) -> Result<Sides, A::Error> {
        let mut numbers = Vec::new();
        while let Some(number) = list.next_element_seed(self.number())? {
            numbers.push(number);
        }
        match numbers[..] {
            [upright, across] => Ok(Sides::new([upright, across, upright, across])),
            [top, right, bottom, left] => Ok(Sides::new([top, right, bottom, left])),
            _ => Err(A::Error::invalid_length(numbers.len(), &self)),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{Error, Names, PartStyle, Sheet, Sides};

    const NAMES: Names = Names {
        parts: &["tabs.strip", "tabs.tab", "tabs.tab.name", "page"],
        variants: &["tabs.horizontal", "tabs.vertical", "page.narrow"],
    };

    fn read(text: &str) -> Sheet {
        Sheet::read(text, NAMES).unwrap()
    }

    fn fault(text: &str) -> Error {
        Sheet::read(text, NAMES).unwrap_err()
    }

    /// The style of the page of a table that writes only this about it.
    fn page(properties: &str) -> PartStyle {
        read(&format!("(values: (space: 8), page: ({properties}))")).part("page", &[])
    }

    fn sides(top: f32, right: f32, bottom: f32, left: f32) -> Sides {
        Sides::new([top, right, bottom, left])
    }

    #[test]
    fn a_padding_is_given_for_all_sides_for_two_and_two_or_for_each() {
        assert_eq!(page("padding: 4").padding, sides(4.0, 4.0, 4.0, 4.0));
        assert_eq!(page("padding: 4.5").padding, sides(4.5, 4.5, 4.5, 4.5));
        assert_eq!(page("padding: \"$space\"").padding.left, Some(8.0));
        assert_eq!(
            page("padding: [1, \"$space\"]").padding,
            sides(1.0, 8.0, 1.0, 8.0)
        );
        assert_eq!(
            page("margin: [1, 2, 3, -4]").margin,
            sides(1.0, 2.0, 3.0, -4.0)
        );
        // One side leaves the others unset.
        assert_eq!(
            page("padding_left: 8").padding,
            Sides {
                left: Some(8.0),
                ..Sides::default()
            }
        );
    }

    #[test]
    fn a_size_is_width_and_height_and_letters_have_a_size_of_their_own() {
        let square = page("size: \"$space\", text_size: 10");
        assert_eq!((square.width, square.height), (Some(8.0), Some(8.0)));
        assert_eq!(square.text_size, Some(10.0));
        // The later of two holds, as with the sides.
        let wide = page("size: 8, width: 20");
        assert_eq!((wide.width, wide.height), (Some(20.0), Some(8.0)));
    }

    #[test]
    fn the_later_of_two_that_speak_of_one_side_holds() {
        assert_eq!(
            page("padding: 4, padding_left: 8").padding,
            sides(4.0, 4.0, 4.0, 8.0)
        );
        assert_eq!(
            page("padding_left: 8, padding: 4").padding,
            sides(4.0, 4.0, 4.0, 4.0)
        );
    }

    #[test]
    fn a_variant_changes_only_what_it_names() {
        let sheet = read(
            "(tabs: (
                strip: (padding: 4, width: 100),
                tab: (height: 32, name: (gap: 1)),
                vertical: (strip: (padding_left: 8), tab: (name: (gap: 2))),
                horizontal: (),
            ))",
        );

        let strip = |variants: &[&str]| sheet.part("tabs.strip", variants);
        assert_eq!(strip(&[]).padding, sides(4.0, 4.0, 4.0, 4.0));
        assert_eq!(strip(&["horizontal"]), strip(&[]));
        assert_eq!(strip(&["vertical"]).padding, sides(4.0, 4.0, 4.0, 8.0));
        assert_eq!(strip(&["vertical"]).width, Some(100.0));
        assert_eq!(sheet.part("tabs.tab", &["vertical"]).height, Some(32.0));
        // A part inside a part.
        assert_eq!(sheet.part("tabs.tab.name", &[]).gap, Some(1.0));
        assert_eq!(sheet.part("tabs.tab.name", &["vertical"]).gap, Some(2.0));
        // Nothing is written about this one.
        assert_eq!(sheet.part("page", &["narrow"]), PartStyle::default());
    }

    #[test]
    fn a_part_may_have_variants_of_its_own() {
        let sheet = read("(page: (padding: 52, narrow: (padding: 24)))");

        assert_eq!(sheet.part("page", &[]).padding.top, Some(52.0));
        assert_eq!(sheet.part("page", &["narrow"]).padding.top, Some(24.0));
    }

    #[test]
    fn named_values_stand_anywhere_and_refer_to_those_above_them() {
        let sheet = read("(page: (gap: \"$wide\"), values: (space: 6, wide: \"$space\"))");

        assert_eq!(sheet.part("page", &[]).gap, Some(6.0));
        let values: Vec<_> = sheet.values().collect();
        assert_eq!(values, [("space", 6.0), ("wide", 6.0)]);
    }

    #[test]
    fn an_empty_table_and_a_byte_order_mark_are_no_faults() {
        assert_eq!(read("()"), Sheet::default());
        assert_eq!(read("\u{feff}()"), Sheet::default());
    }

    #[test]
    fn a_fault_is_told_with_its_line_and_what_is_wrong() {
        // The fault stands on the third line of each, after comments as a table has them.
        for (third, words) in [
            ("pading: 4,", "`pading` is not known in `page`"),
            ("padding: 4, padding: 8,", "`padding` is written twice"),
            ("padding: space,", "a word"),
            ("padding: \"space\",", "\"$name\""),
            ("padding: \"$spce\",", "no value `spce`"),
            ("padding: [1, 2, 3],", "two or four"),
            ("padding: [1, -2],", "under zero"),
            ("height: -1,", "under zero"),
            ("height: [1, 2],", "a number"),
            ("height: inf,", "too large"),
            ("height: (4),", "a number"),
            ("narrow: {gap: 4},", "opening `(`"),
            ("narrow: wide,", "opening `(`"),
            ("narrow: (narrow: ()),", "`narrow` is not known"),
            ("height 32,", "comma"),
        ] {
            let text = format!(
                "(values: (space: 8), // The values.\n    page: ( // A note.\n        {third} // One more.\n        width: 1,\n    ),\n)\n"
            );
            let error = fault(&text);
            assert_eq!(error.line, 3, "{third}: {error}");
            assert!(error.reason.contains(words), "{third}: {error}");
        }
    }

    #[test]
    fn a_fault_outside_the_parts_is_told_too() {
        for (text, line, words) in [
            ("(\ntab: (),\n)", 2, "`tab` is not known in the table"),
            // This block only holds parts and takes no property itself.
            ("(\ntabs: (gap: 4),\n)", 2, "`gap` is not known in `tabs`"),
            ("(\nvalues: (a: 1, a: 2),\n)", 2, "`a` is written twice"),
            ("(\nvalues: (a: \"$b\", b: 2),\n)", 2, "no value `b`"),
            ("(\nvalues: (a: b),\n)", 2, "a word"),
            ("(\npage: (),\npage: (),\n)", 3, "`page` is written twice"),
            (
                "(\nvalues: (),\nvalues: (),\n)",
                3,
                "`values` is written twice",
            ),
            ("{\npage: (),\n}", 1, "opening `(`"),
        ] {
            let error = fault(text);
            assert_eq!(error.line, line, "{text}: {error}");
            assert!(error.reason.contains(words), "{text}: {error}");
        }
        // A bracket that was forgotten is noticed at the end of the text.
        assert!(Sheet::read("(page: (gap: 4)", NAMES).is_err());
        assert_eq!(
            fault("(page: (gap: 4) tabs: ())").to_string().find("1:"),
            Some(0)
        );
    }
}
