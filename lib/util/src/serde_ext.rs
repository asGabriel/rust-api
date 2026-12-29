use serde::{Deserialize, Deserializer};

/// Tells an absent field from an explicit `null` in PATCH requests. Paired with
/// `#[serde(default)]`: an absent field falls back to `None`, while `null`
/// becomes `Some(None)`.
pub fn deserialize_nullable<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}
