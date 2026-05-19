use serde::{
    de::{Error, Visitor},
    Deserialize, Serialize,
};

#[derive(Clone, Copy, Debug, Hash, Ord, PartialOrd, PartialEq, Eq)]
pub struct Position(pub usize, pub usize);

impl From<(usize, usize)> for Position {
    fn from((x, y): (usize, usize)) -> Self {
        Self(x, y)
    }
}
impl From<&(usize, usize)> for Position {
    fn from((x, y): &(usize, usize)) -> Self {
        Position(*x, *y)
    }
}

impl Serialize for Position {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&format!("{}/{}", self.0, self.1))
    }
}

struct PositionVisitor;
impl<'de> Visitor<'de> for PositionVisitor {
    type Value = Position;

    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str("a position")
    }

    fn visit_str<E: Error>(self, str: &str) -> Result<Self::Value, E> {
        let (x, y) = str.split_once('/').ok_or(E::custom("invalid position"))?;
        Ok(Position(
            x.parse().map_err(|_| E::custom("invalid position.x"))?,
            y.parse().map_err(|_| E::custom("invalid position.y"))?,
        ))
    }
}

impl<'de> Deserialize<'de> for Position {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_any(PositionVisitor)
    }
}
