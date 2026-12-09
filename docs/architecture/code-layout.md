```text
toml-config-fill/             [x] Configuration library
├── src/
│   ├── lib.rs                [x] Public types, derive macro, and user guide entry point
│   ├── config.rs             [x] Configuration loading, completion, and persistence
│   ├── overrides.rs          [x] Field override contract
│   └── derive_support/       [x] Field metadata, comments, and completion state for derived code
└── tests/
    ├── config.rs             [x] Configuration file I/O tests
    ├── derive.rs             [x] Integration tests for derived configurations
    └── optional_vec.rs       [x] Optional configuration list completion and persistence tests
toml-config-fill-derive/      [x] Procedural macro crate
└── src/
    ├── lib.rs                [x] Config derive macro entry point
    ├── deserialize.rs        [x] Deserialization generation
    ├── fields.rs             [x] Field metadata generation
    └── overrides.rs          [x] Override type generation
```
