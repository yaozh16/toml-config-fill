//! Maps configuration fields to typed, sparse overrides without copying their defaults.
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// Selects the serializable payload for an explicit field override.
///
/// The [`Config`](crate::Config) derive wraps this payload in `Option` in the
/// generated override struct. `None` means that no override was supplied.
/// Derived structs use their generated override type. Collections use the whole
/// collection. `Option<T>` uses `T::Overrides`, with no separate clear-to-`None` value.
///
/// # Examples
///
/// Custom scalar types can use themselves as the payload:
///
/// ```
/// use serde::{Deserialize, Serialize};
/// use toml_config_fill::ConfigField;
///
/// #[derive(Deserialize, Serialize)]
/// struct Label(String);
///
/// impl ConfigField for Label {
///     type Overrides = Self;
/// }
/// ```
pub trait ConfigField {
    /// The explicit value to serialize when an override is present.
    type Overrides: Serialize;
}

macro_rules! leaf {
    ($($ty:ty),* $(,)?) => {$(
        impl ConfigField for $ty {
            type Overrides = Self;
        }
    )*};
}

leaf!(
    bool,
    String,
    u8,
    u16,
    u32,
    u64,
    u128,
    usize,
    i8,
    i16,
    i32,
    i64,
    i128,
    isize,
    f32,
    f64,
    std::path::PathBuf,
    std::num::NonZeroU32,
    std::num::NonZeroU64,
    std::num::NonZeroUsize,
);

impl<T: ConfigField> ConfigField for Option<T> {
    type Overrides = T::Overrides;
}

impl<T: Serialize> ConfigField for Vec<T> {
    type Overrides = Self;
}

// Maps use complete values in overrides, as vectors do.
impl<K: Serialize, V: Serialize> ConfigField for BTreeMap<K, V> {
    type Overrides = Self;
}

impl<K: Serialize, V: Serialize, S> ConfigField for HashMap<K, V, S> {
    type Overrides = Self;
}

impl<T: Serialize> ConfigField for BTreeSet<T> {
    type Overrides = Self;
}

impl<T: Serialize, S> ConfigField for HashSet<T, S> {
    type Overrides = Self;
}
