# Typed TOML configuration

`toml-config-fill` reads TOML into Rust structs and can write missing defaults back to the file. Completion preserves existing values, comments, and unknown keys. Use it when an application owns typed settings but users also edit the configuration file.

## Installation

```sh
cargo add toml-config-fill
```

## Example: define and load a configuration

This example defines server settings and fills a missing port value in a TOML file. It uses Serde with its `derive` feature for `Serialize`.

The `Server` struct derives `Serialize` and `Config`. The `Config` derive generates its `Deserialize` implementation. The `RootConfig` implementation provides file loading and saving methods.

```rust
use serde::Serialize;
use toml_config_fill::{Config, RootConfig};

#[derive(Serialize, Config)]
struct Server {
    host: String,
    /// Port to listen on.
    #[serde(default = "default_port")]
    port: u16,
}

fn default_port() -> u16 {
    8080
}

impl RootConfig for Server {}

# fn main() -> Result<(), Box<dyn std::error::Error>> {
# let directory = tempfile::tempdir()?;
let path = std::path::Path::new("config.toml");
# let path = &directory.path().join("config.toml");
std::fs::write(path, "[app.server]\nhost = \"localhost\" # Keep this comment\n")?;
let server = Server::load_and_save(path, &["app", "server"])?;
assert_eq!(server.port, 8080);
assert!(std::fs::read_to_string(path)?.contains("# Port to listen on.\nport = 8080"));
# Ok(())
# }
```

The resulting table contains the existing host and the missing port:

```toml
[app.server]
host = "localhost" # Keep this comment
# Port to listen on.
port = 8080
```

The locator has one element for each table level. `&["app", "server"]` selects `[app.server]`, and `&[]` selects the document root. A locator element is a literal key, so `&["app.server"]` selects a single key containing a dot. Existing locator components must be regular TOML tables. A scalar, array, or inline table at a locator component produces `ConfigError::ExpectedTable`.

## Choose a file operation

| Operation | Result | File behavior |
| --- | --- | --- |
| `RootConfig::load` | Returns the parsed configuration with defaults | Reads without writing or creating backups |
| `RootConfig::load_and_save` | Returns the parsed configuration with defaults | Creates a missing file or table and fills missing fields when needed |
| `RootConfig::update` | Saves an existing configuration value | Replaces the selected table, including its previous values, comments, and unknown keys |

`load_and_save` preserves entries outside the selected table and existing entries inside it. A complete configuration causes no write. Field documentation supplies comments for newly inserted entries. Existing entries do not receive new documentation comments just because the Rust comments changed.

`update` keeps the surrounding document but rebuilds the selected table from the value and its field documentation. With an empty locator, it replaces the whole document table. It writes even when the serialized value has not changed.

## Defaults and required fields

Defaults follow the Serde declarations on your configuration:

- `#[serde(default)]` on a field uses that field type's `Default` implementation.
- `#[serde(default = "function_name")]` calls the named function when the field is absent.
- `#[serde(default)]` on the struct uses the struct's `Default` implementation for missing fields.
- A required field without a default must be present. Missing or invalid values produce `ConfigError::InvalidValue`.
- An absent `Option<T>` field can deserialize as `None`. Use `#[serde(skip_serializing_if = "Option::is_none")]` to omit it from TOML output.

A missing file or selected table is parsed as an empty table. Loading succeeds only if the type can be read from that empty table. Defaults fill absent values. They do not repair a value with the wrong type.

Parsing also serializes the resulting value to determine which keys are missing. A value that cannot be represented in TOML can therefore fail during a read, even with `load`.

## Nested configuration and Serde names

Derive `Config` on nested configuration structs to propagate their field metadata and documentation. Only types used directly for file operations need `RootConfig`.

```rust
use serde::Serialize;
use toml_config_fill::{Config, ConfigState, toml_edit::DocumentMut};

#[derive(Default, Serialize, Config)]
struct Logging {
    /// Enable detailed output.
    #[serde(default)]
    verbose: bool,
}

#[derive(Serialize, Config)]
struct Application {
    #[serde(default, rename = "logging", alias = "legacy_logging")]
    log: Logging,
}

# fn main() -> Result<(), Box<dyn std::error::Error>> {
let document: DocumentMut = "[legacy_logging]\n".parse()?;
let (config, state) = Application::parse_toml_table(document.as_table())?;
assert!(!config.log.verbose);
assert_eq!(state, ConfigState::Dirty);
let output = config.try_to_toml_table()?;
assert!(output.contains_key("logging"));
# Ok(())
# }
```

Serde names such as `rename` and `rename_all` determine the output keys. `alias` accepts an alternative input key. Completion keeps an existing alias instead of adding a second entry under the output name. A newly serialized table uses the output name. Flattened fields are written into their containing table.

Completion visits nested tables, inline tables, and existing configuration entries in arrays of tables. Arrays are matched by position. It also fills missing fields in configuration values stored in `BTreeMap` and `HashMap`. Map keys identify dynamic entries and are not reported as unknown struct fields.

An `Option<Vec<T>>` field supports optional lists of configurations derived with `Config`. For a field named `proxies`, an absent key gives `None`, `proxies = []` gives `Some` with an empty list, and `[[proxies]]` entries give `Some` with configuration values. Present entries retain field aliases and support default completion, field comments, and unknown-field reporting, as with `Vec<T>`. Use `#[serde(skip_serializing_if = "Option::is_none")]` to omit an absent list when writing.

File loading reports detected unknown configuration fields to standard error. Unknown keys remain in the file during completion. Serde attributes such as `deny_unknown_fields` can instead make deserialization fail.

## Express explicit overrides

For a struct named `Server`, the derive also generates `ServerOverrides`. Each serialized field becomes an `Option` of its override type. The generated struct and its fields retain the visibility of the corresponding configuration declarations. `Default` leaves all override fields unset.

```rust
use serde::Serialize;
use toml_config_fill::{Config, toml_edit};

#[derive(Serialize, Config)]
struct Server {
    host: String,
    port: u16,
}

# fn main() -> Result<(), Box<dyn std::error::Error>> {
let overrides = ServerOverrides {
    port: Some(9000),
    ..Default::default()
};
let document = toml_edit::ser::to_document(&overrides)?;
assert_eq!(document["port"].as_integer(), Some(9000));
assert!(!document.contains_key("host"));
# Ok(())
# }
```

The generated type implements `Serialize`. It represents explicit values for an application to apply or store. The library does not provide an automatic merge operation or generate `Deserialize` for the override type.

`ConfigField::Overrides` determines the payload for each field:

| Configuration field | Override payload |
| --- | --- |
| Supported scalar type | The scalar value |
| Struct derived with `Config` | Its generated override struct |
| `Option<T>` | `T::Overrides` |
| Vector, set, or map | The complete collection |

The outer `None` always means no explicit override. For `Option<T>`, there is no separate generated value that means clear the field to `None`. Fields skipped during serialization are omitted from the generated override struct. Custom field types must implement `ConfigField` to specify their serializable override payload.

## Work with tables in memory

Use `Config::parse_toml_table` to read a `Table` without file I/O. It returns the configuration and a `ConfigState`. `Clean` means the serialized configuration has no missing keys to fill. `Dirty` means completion is needed. This state describes missing keys, not arbitrary differences between serialized and original text.

Use `Config::try_to_toml_table` to build a new table with field comments. It returns serialization errors. The convenience method `Config::to_toml_table` panics on serialization failure in derived implementations. Neither method preserves an existing document because each builds a new table.

## File writes, backups, and errors

Before replacing an existing file, a write stores an exact copy of its previous contents beside it. Backup names use a UTC timestamp and a collision index, such as `config.20261209T103000.001.toml.bak`. The library does not remove old backups.

Writes create missing parent directories, write and sync a temporary file in the destination directory, and then persist it at the destination. A new configuration file has no backup. The API does not coordinate concurrent writers.

| Error | Cause |
| --- | --- |
| `ConfigError::Io` | Reading, creating directories, writing, backing up, or replacing a file failed |
| `ConfigError::Toml` | The document has invalid TOML syntax |
| `ConfigError::ExpectedTable` | An existing locator component is not a regular table |
| `ConfigError::InvalidValue` | Deserialization or serialization of the configuration failed |

Parsing and serialization finish before the destination file is written. A failure in either stage leaves that file unchanged. A later I/O failure can leave created directories or a completed backup.

## Documentation in the package

This guide is stored as `docs/guide.md` inside the `toml-config-fill` crate and included in its rustdoc home page. Run `cargo doc --open` to read the API documentation locally. Run `cargo test --doc` to check the Rust examples.
