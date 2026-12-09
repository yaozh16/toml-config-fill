//! Maps configuration fields to typed, sparse overrides without copying their defaults.
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

pub trait ConfigField {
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
