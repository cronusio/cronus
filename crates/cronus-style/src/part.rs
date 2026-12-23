//! The properties of a part.

/// What a table sets of a part. What it leaves out is `None`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PartStyle {
    /// The space around the part.
    pub margin: Sides,
    /// The space between the edges of the part and what stands in it.
    pub padding: Sides,
    /// The space between the things that stand in it.
    pub gap: Option<f32>,
    /// The size of the letters and symbols in the part.
    pub text_size: Option<f32>,
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub min_width: Option<f32>,
    pub min_height: Option<f32>,
    pub max_width: Option<f32>,
    pub max_height: Option<f32>,
}

/// A number for each side.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sides {
    pub top: Option<f32>,
    pub right: Option<f32>,
    pub bottom: Option<f32>,
    pub left: Option<f32>,
}

/// The names of all properties, as they are written.
pub(crate) const PROPERTIES: [&str; 19] = [
    "margin",
    "margin_top",
    "margin_right",
    "margin_bottom",
    "margin_left",
    "padding",
    "padding_top",
    "padding_right",
    "padding_bottom",
    "padding_left",
    "gap",
    "text_size",
    "size",
    "width",
    "height",
    "min_width",
    "min_height",
    "max_width",
    "max_height",
];

/// Where the numbers of a property go.
pub(crate) enum Slot<'a> {
    One(&'a mut Option<f32>),
    Sides(&'a mut Sides),
    /// One number for two places.
    Both(&'a mut Option<f32>, &'a mut Option<f32>),
}

impl PartStyle {
    /// The place of a property, or nothing when no property has this name.
    pub(crate) fn slot(&mut self, property: &str) -> Option<Slot<'_>> {
        Some(match property {
            "margin" => Slot::Sides(&mut self.margin),
            "margin_top" => Slot::One(&mut self.margin.top),
            "margin_right" => Slot::One(&mut self.margin.right),
            "margin_bottom" => Slot::One(&mut self.margin.bottom),
            "margin_left" => Slot::One(&mut self.margin.left),
            "padding" => Slot::Sides(&mut self.padding),
            "padding_top" => Slot::One(&mut self.padding.top),
            "padding_right" => Slot::One(&mut self.padding.right),
            "padding_bottom" => Slot::One(&mut self.padding.bottom),
            "padding_left" => Slot::One(&mut self.padding.left),
            "gap" => Slot::One(&mut self.gap),
            "text_size" => Slot::One(&mut self.text_size),
            "size" => Slot::Both(&mut self.width, &mut self.height),
            "width" => Slot::One(&mut self.width),
            "height" => Slot::One(&mut self.height),
            "min_width" => Slot::One(&mut self.min_width),
            "min_height" => Slot::One(&mut self.min_height),
            "max_width" => Slot::One(&mut self.max_width),
            "max_height" => Slot::One(&mut self.max_height),
            _ => return None,
        })
    }

    /// This style with everything that `over` sets in place of its own.
    pub(crate) fn varied(self, over: &Self) -> Self {
        Self {
            margin: self.margin.varied(over.margin),
            padding: self.padding.varied(over.padding),
            gap: over.gap.or(self.gap),
            text_size: over.text_size.or(self.text_size),
            width: over.width.or(self.width),
            height: over.height.or(self.height),
            min_width: over.min_width.or(self.min_width),
            min_height: over.min_height.or(self.min_height),
            max_width: over.max_width.or(self.max_width),
            max_height: over.max_height.or(self.max_height),
        }
    }
}

impl Sides {
    pub(crate) fn new([top, right, bottom, left]: [f32; 4]) -> Self {
        Self {
            top: Some(top),
            right: Some(right),
            bottom: Some(bottom),
            left: Some(left),
        }
    }

    fn varied(self, over: Self) -> Self {
        Self {
            top: over.top.or(self.top),
            right: over.right.or(self.right),
            bottom: over.bottom.or(self.bottom),
            left: over.left.or(self.left),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{PROPERTIES, PartStyle, Sides, Slot};

    /// A style with one property set.
    fn with(property: &str, value: f32) -> PartStyle {
        let mut style = PartStyle::default();
        match style.slot(property).unwrap() {
            Slot::One(place) => *place = Some(value),
            Slot::Sides(place) => *place = Sides::new([value; 4]),
            Slot::Both(width, height) => (*width, *height) = (Some(value), Some(value)),
        }
        style
    }

    #[test]
    fn every_property_has_a_place_of_its_own_that_a_variant_takes_over() {
        for (at, property) in PROPERTIES.into_iter().enumerate() {
            let (before, after) = (with(property, 1.0), with(property, 2.0));
            assert_ne!(before, PartStyle::default(), "{property}");
            assert_eq!(before.varied(&after), after, "{property}");
            // What a variant does not say stays.
            assert_eq!(before.varied(&PartStyle::default()), before, "{property}");
            for other in &PROPERTIES[at + 1..] {
                if property != "size" && *other != "size" {
                    assert_ne!(with(property, 1.0), with(other, 1.0), "{property} {other}");
                }
            }
        }
        let both = with("size", 3.0);
        assert_eq!((both.width, both.height), (Some(3.0), Some(3.0)));
        assert!(PartStyle::default().slot("colour").is_none());
    }
}
