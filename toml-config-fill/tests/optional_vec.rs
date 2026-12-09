//! Exercises optional configuration lists through file completion and persistence.

use std::fs;

use serde::Serialize;
use tempfile::tempdir;
use toml_config_fill::{toml_edit::DocumentMut, Config, RootConfig};

#[derive(Debug, PartialEq, Serialize, Config)]
struct Proxy {
    #[serde(alias = "address")]
    host: String,
    /// Proxy port
    #[serde(default = "default_port")]
    port: u16,
}

fn default_port() -> u16 {
    8080
}

#[derive(Debug, PartialEq, Serialize, Config)]
struct App {
    /// Optional proxy list
    #[serde(skip_serializing_if = "Option::is_none")]
    proxies: Option<Vec<Proxy>>,
}

impl RootConfig for App {}

#[test]
fn completes_optional_lists_without_duplicating_aliased_fields() {
    for source in [
        "[[proxies]]\naddress = 'a' # keep\nfuture = true\n[[proxies]]\naddress = 'b'\nport = 9090\n",
        "proxies = [{ address = 'a', future = true }, { address = 'b', port = 9090 }] # keep\n",
    ] {
        let directory = tempdir().unwrap();
        let path = directory.path().join("app.toml");
        fs::write(&path, source).unwrap();
        let config = App::load_and_save(&path, &[]).unwrap();
        let proxies = config.proxies.as_ref().unwrap();
        assert_eq!(proxies.len(), 2);
        assert_eq!(proxies[0].host, "a");
        assert_eq!(proxies[0].port, 8080);
        assert_eq!(proxies[1].port, 9090);

        let written = fs::read_to_string(&path).unwrap();
        assert!(written.contains("# keep"));
        assert!(!written.contains("host"));
        let document: DocumentMut = written.parse().unwrap();
        let mut unknown = Vec::new();
        App::collect_unknown_fields(document.as_table(), "", &mut unknown);
        assert_eq!(unknown, ["proxies[0].future"]);
        if source.starts_with("[[") {
            assert!(written.contains("# Proxy port"));
        }

        // Completion must leave a reloadable file and avoid a second write or backup.
        assert_eq!(App::load_and_save(&path, &[]).unwrap(), config);
        assert_eq!(fs::read_to_string(&path).unwrap(), written);
        let backups: Vec<_> = fs::read_dir(directory.path())
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|extension| extension == "bak"))
            .collect();
        assert_eq!(backups.len(), 1);
        assert_eq!(fs::read_to_string(&backups[0]).unwrap(), source);

        let output = directory.path().join("output.toml");
        config.update(&output, &[]).unwrap();
        let rendered = fs::read_to_string(&output).unwrap();
        assert!(rendered.contains("# Optional proxy list"));
        assert_eq!(rendered.matches("# Proxy port").count(), 2);
        assert_eq!(App::load(&output, &[]).unwrap(), config);
    }
}

#[test]
fn preserves_absent_and_empty_optional_lists() {
    for (source, expected) in [("# absent\n", None), ("proxies = []\n", Some(vec![]))] {
        let directory = tempdir().unwrap();
        let path = directory.path().join("app.toml");
        fs::write(&path, source).unwrap();
        let config = App::load_and_save(&path, &[]).unwrap();
        assert_eq!(config.proxies, expected);
        assert_eq!(fs::read_to_string(&path).unwrap(), source);
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);

        let output = directory.path().join("output.toml");
        config.update(&output, &[]).unwrap();
        assert_eq!(App::load(&output, &[]).unwrap(), config);
    }
}
