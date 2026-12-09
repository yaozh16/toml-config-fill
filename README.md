# toml-config-fill

`toml-config-fill` loads TOML files into Rust structs. It can fill in missing settings while keeping existing values, comments, and unknown keys.

<!-- installation:begin -->
## Installation

```sh
cargo add toml-config-fill
```
<!-- installation:end -->

<!-- quick-start:begin -->
## Quick start

This example loads server settings from a TOML file and supplies a default value for `port`.

- **Configuration struct** — `Server` defines the `host` and `port` fields.
- **TOML file** — `config.toml` stores the existing settings in the `[app.server]` table.
- **Application** — A call to `Server::load_and_save` loads the settings and writes default values for missing keys.

### Define the configuration struct

Derive `Config` for `Server`. Implement `RootConfig` to load the configuration from a file.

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
```

The `#[serde(default = "default_port")]` attribute tells `load_and_save` to call `default_port()` when the `port` key is missing.

### Existing TOML settings

`config.toml` contains a `host` key in the `[app.server]` table.

```toml
[app.server]
host = "localhost" # Local development
```

### Load the configuration

`load_and_save` takes a table path with one element per level. The path `&["app", "server"]` selects `[app.server]`. Use `&[]` to select the top level of the file.

```rust
use std::path::Path;

let config = Server::load_and_save(Path::new("config.toml"), &["app", "server"])?;
```

`load_and_save` returns a `Server` and writes the default value for `port` to `config.toml`. The field's doc comment becomes a TOML comment above the new key.

```toml
[app.server]
host = "localhost" # Local development
# Port to listen on.
port = 8080
```

Use `Server::load` to read the configuration without writing defaults back to the file.
<!-- quick-start:end -->

## Documentation

Read the [user guide](https://docs.rs/toml-config-fill/latest/toml_config_fill/) for defaults, nested configuration, overrides, and file write behavior. The guide is included in the published crate and its rustdoc home page.

Run `cargo doc --open` to browse the API documentation locally. Maintainers can use the [code layout](https://github.com/yaozh16/toml-config-fill/blob/main/docs/architecture/code-layout.md) and [documentation inventory](https://github.com/yaozh16/toml-config-fill/blob/main/docs/architecture/doc-layout.md).

<!-- license:begin -->
## License

[MulanPSL-2.0](https://github.com/yaozh16/toml-config-fill/blob/main/LICENSE)
<!-- license:end -->
