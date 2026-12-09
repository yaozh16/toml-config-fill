//! Exercises derived business configurations through the public TOML contract.

use std::fs;
use std::path::Path;

use serde::Serialize;
use tempfile::tempdir;
use toml_config_fill::{toml_edit::DocumentMut, Config, ConfigError, ConfigState, RootConfig};

#[derive(Debug, PartialEq, Serialize, Config)]
struct A {
    /// Nested configuration
    #[serde(rename = "B", alias = "legacy_b")]
    b: B,
    /// Root setting declared after the nested configuration
    #[serde(alias = "legacy_message")]
    message: String,
    /// Optional setting
    #[serde(skip_serializing_if = "Option::is_none")]
    optional: Option<bool>,
}

impl RootConfig for A {}

#[derive(Debug, PartialEq, Serialize, Config)]
#[serde(rename_all = "UPPERCASE")]
struct B {
    /// C comes from the inner business type
    #[serde(default = "default_c")]
    c: u16,
    /// Another level of configuration
    deeper: Option<Inner>,
}

#[derive(Debug, PartialEq, Serialize, Config)]
struct Inner {
    /// Deepest field
    enabled: bool,
}

fn default_c() -> u16 {
    456
}

#[test]
fn reads_nested_tables_and_writes_comments_at_the_serialized_keys() {
    let directory = tempdir().unwrap();
    let source = directory.path().join("source.toml");
    fs::write(
        &source,
        "A.message = \"the first line\\nthe second line\"\nA.B.C = 123\nA.B.DEEPER.enabled = true\n",
    )
    .unwrap();
    let config = A::load(&source, &["A"]).unwrap();
    assert_eq!(
        config,
        A {
            b: B {
                c: 123,
                deeper: Some(Inner { enabled: true }),
            },
            message: "the first line\nthe second line".into(),
            optional: None,
        }
    );

    let output = directory.path().join("output.toml");
    config.update(&output, &["A"]).unwrap();
    let rendered = fs::read_to_string(&output).unwrap();
    assert!(rendered.contains("# Nested configuration\n[A.B]\n"));
    assert!(rendered.contains("# C comes from the inner business type\nC = 123\n"));
    assert!(rendered.contains("# Deepest field\nenabled = true\n"));
    assert!(rendered.contains("# Root setting declared after the nested configuration\nmessage ="));
    assert!(!rendered.contains("Optional setting"));
    assert_eq!(A::load(&output, &["A"]).unwrap(), config);

    let standalone = DocumentMut::from(config.b.try_to_toml_table().unwrap()).to_string();
    assert!(standalone.contains("# Deepest field\nenabled = true\n"));
}

#[test]
fn writes_nested_defaults_once_and_reports_invalid_input_without_writing() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("settings.toml");
    let original = b"[A]\nmessage = \"host\"\nfuture = true # keep future\n[A.B]\nfuture_inner = 7\n\n[other] # keep\nvalue = true\n";
    fs::write(&path, original).unwrap();

    assert_eq!(A::load(&path, &["A"]).unwrap().b.c, 456);
    assert_eq!(fs::read(&path).unwrap(), original);
    assert_eq!(A::load_and_save(&path, &["A"]).unwrap().b.c, 456);
    let written = fs::read_to_string(&path).unwrap();
    assert!(written.contains("C = 456"));
    assert!(written.contains("future = true # keep future"));
    assert!(written.contains("future_inner = 7"));
    assert!(written.contains("[other] # keep\nvalue = true\n"));
    A::load_and_save(&path, &["A"]).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), written);
    assert_eq!(backups(directory.path()), vec![original.to_vec()]);

    let invalid = b"[A]\nmessage = \"host\"\n[A.B]\nC = \"invalid\"\n";
    fs::write(&path, invalid).unwrap();
    assert!(matches!(
        A::load_and_save(&path, &["A"]),
        Err(ConfigError::InvalidValue(_))
    ));
    assert_eq!(fs::read(&path).unwrap(), invalid);
    assert_eq!(backups(directory.path()), vec![original.to_vec()]);
}

#[test]
fn rejects_unrepresentable_values_without_replacing_the_file() {
    #[derive(Serialize, Config)]
    struct Counter {
        count: u64,
    }

    impl RootConfig for Counter {}

    let directory = tempdir().unwrap();
    let path = directory.path().join("counter.toml");
    let original = b"count = 42\n";
    fs::write(&path, original).unwrap();

    let config = Counter { count: u64::MAX };
    assert!(matches!(
        config.update(&path, &[]),
        Err(ConfigError::InvalidValue(_))
    ));
    assert_eq!(fs::read(&path).unwrap(), original);
    assert!(backups(directory.path()).is_empty());
}

#[test]
fn reads_business_defaults_inside_arrays_of_configuration_tables() {
    #[derive(Serialize, Config)]
    #[serde(default)]
    struct Limit<T> {
        /// Retry count
        count: T,
    }

    impl Default for Limit<u16> {
        fn default() -> Self {
            Self { count: 7 }
        }
    }

    #[derive(Serialize, Config)]
    struct Batch {
        limits: Vec<Limit<u16>>,
    }

    let input: DocumentMut = "[[limits]]\ncount = 3\n[[limits]]\n".parse().unwrap();
    let (config, state) = Batch::parse_toml_table(input.as_table()).unwrap();
    assert_eq!(state, ConfigState::Dirty);
    assert_eq!(config.limits[0].count, 3);
    assert_eq!(config.limits[1].count, 7);

    let output = DocumentMut::from(config.try_to_toml_table().unwrap());
    assert_eq!(output.to_string().matches("# Retry count").count(), 2);
    let (config, state) = Batch::parse_toml_table(output.as_table()).unwrap();
    assert_eq!(state, ConfigState::Clean);
    assert_eq!(config.limits[1].count, 7);
}

fn backups(directory: &Path) -> Vec<Vec<u8>> {
    fs::read_dir(directory)
        .unwrap()
        .map(Result::unwrap)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "bak"))
        .map(|path| fs::read(path).unwrap())
        .collect()
}

#[test]
fn completes_inline_configuration_without_losing_aliases_or_future_fields() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("settings.toml");
    fs::write(
        &path,
        "[A]\nlegacy_message = \"host\"\nlegacy_b = { future_inner = 7 }\nfuture = true # keep\n",
    )
    .unwrap();
    let first = A::load_and_save(&path, &["A"]).unwrap();
    let written = fs::read_to_string(&path).unwrap();
    assert!(written.contains("legacy_message"));
    assert!(written.contains("legacy_b"));
    assert!(written.contains("future_inner = 7"));
    assert!(written.contains("future = true # keep"));
    assert_eq!(A::load_and_save(&path, &["A"]).unwrap(), first);
    assert_eq!(fs::read_to_string(&path).unwrap(), written);
}

#[test]
fn completes_dynamic_groups_in_both_map_types() {
    use std::collections::{BTreeMap, HashMap};
    use std::hash::{BuildHasherDefault, DefaultHasher};

    #[derive(Debug, PartialEq, Serialize, Config)]
    struct GroupConfig {
        #[serde(default)]
        enabled: bool,
    }

    #[derive(Debug, PartialEq, Serialize, Config)]
    struct Groups {
        service_group: BTreeMap<String, GroupConfig>,
        hash_group: HashMap<String, GroupConfig, BuildHasherDefault<DefaultHasher>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        labels: Option<BTreeMap<String, String>>,
    }

    impl RootConfig for Groups {}

    let directory = tempdir().unwrap();
    let path = directory.path().join("groups.toml");
    fs::write(
        &path,
        "[service_group.blue]\nenabled = true # keep\n\n[service_group.green]\n\n[hash_group.blue]\nenabled = true\n\n[hash_group.green]\n",
    )
    .unwrap();

    let config = Groups::load_and_save(&path, &[]).unwrap();
    assert_eq!(config.service_group.len(), 2);
    assert_eq!(config.hash_group.len(), 2);
    assert!(config.service_group["blue"].enabled);
    assert!(config.hash_group["blue"].enabled);
    assert!(!config.service_group["green"].enabled);
    assert!(!config.hash_group["green"].enabled);
    assert!(config.labels.is_none());

    let written = fs::read_to_string(&path).unwrap();
    assert!(written.contains("enabled = true # keep"));
    let document: DocumentMut = written.parse().unwrap();
    assert_eq!(
        document["service_group"]["green"]["enabled"].as_bool(),
        Some(false)
    );
    assert_eq!(
        document["hash_group"]["green"]["enabled"].as_bool(),
        Some(false)
    );
    let (_, state) = Groups::parse_toml_table(document.as_table()).unwrap();
    assert_eq!(state, ConfigState::Clean);
    assert_eq!(Groups::load_and_save(&path, &[]).unwrap(), config);
    assert_eq!(fs::read_to_string(&path).unwrap(), written);

    let overrides = GroupsOverrides {
        service_group: Some(config.service_group),
        hash_group: Some(config.hash_group),
        labels: Some(BTreeMap::from([("region".to_owned(), "east".to_owned())])),
    };
    let document = toml_config_fill::toml_edit::ser::to_document(&overrides).unwrap();
    assert_eq!(
        document["service_group"]["blue"]["enabled"].as_bool(),
        Some(true)
    );
    assert_eq!(
        document["hash_group"]["green"]["enabled"].as_bool(),
        Some(false)
    );
    assert_eq!(document["labels"]["region"].as_str(), Some("east"));
}

#[test]
fn preserves_map_value_aliases_comments_and_unknown_fields() {
    use std::collections::{BTreeMap, HashMap};

    #[derive(Debug, PartialEq, Serialize, Config)]
    struct Group {
        #[serde(alias = "old_enabled")]
        enabled: bool,
        /// Retry count
        #[serde(default)]
        retries: u16,
    }

    #[derive(Debug, PartialEq, Serialize, Config)]
    struct Groups {
        tree: BTreeMap<String, Group>,
        hash: HashMap<String, Group>,
    }
    impl RootConfig for Groups {}

    for source in [
        "[tree.blue]\nold_enabled = true\nfuture = 1\n[hash.green]\nold_enabled = false\nfuture = 2\n",
        "tree = { blue = { old_enabled = true, future = 1 } }\nhash = { green = { old_enabled = false, future = 2 } }\n",
    ] {
        let directory = tempdir().unwrap();
        let path = directory.path().join("groups.toml");
        fs::write(&path, source).unwrap();
        let config = Groups::load_and_save(&path, &[]).unwrap();
        let written = fs::read_to_string(&path).unwrap();
        let document: DocumentMut = written.parse().unwrap();
        for (map, key) in [("tree", "blue"), ("hash", "green")] {
            let group = document[map][key].as_table_like().unwrap();
            assert!(group.contains_key("old_enabled"));
            assert!(!group.contains_key("enabled"));
            assert!(group.contains_key("future"));
            assert_eq!(group.get("retries").unwrap().as_integer(), Some(0));
        }
        let mut unknown = Vec::new();
        Groups::collect_unknown_fields(document.as_table(), "", &mut unknown);
        unknown.sort();
        assert_eq!(unknown, ["hash.green.future", "tree.blue.future"]);
        assert_eq!(Groups::load_and_save(&path, &[]).unwrap(), config);
        assert_eq!(fs::read_to_string(&path).unwrap(), written);
        let rendered = DocumentMut::from(config.try_to_toml_table().unwrap()).to_string();
        assert_eq!(rendered.matches("# Retry count").count(), 2);
        if source.starts_with('[') {
            assert_eq!(written.matches("# Retry count").count(), 2);
        }
    }
}

#[test]
fn reads_and_writes_sets_and_their_overrides() {
    use std::collections::{BTreeSet, HashSet};
    use std::hash::{BuildHasherDefault, DefaultHasher};

    #[derive(Debug, PartialEq, Serialize, Config)]
    struct Sets {
        tree: BTreeSet<String>,
        hash: HashSet<String, BuildHasherDefault<DefaultHasher>>,
    }
    impl RootConfig for Sets {}

    let directory = tempdir().unwrap();
    let path = directory.path().join("sets.toml");
    fs::write(&path, "tree = ['b', 'a', 'a']\nhash = ['b', 'a', 'a']\n").unwrap();
    let config = Sets::load(&path, &[]).unwrap();
    assert_eq!(config.tree.len(), 2);
    assert_eq!(config.hash.len(), 2);
    assert!(config.tree.contains("a"));
    assert!(config.hash.contains("b"));
    config.update(&path, &[]).unwrap();
    assert_eq!(Sets::load(&path, &[]).unwrap(), config);

    let overrides = SetsOverrides {
        tree: Some(config.tree),
        hash: Some(config.hash),
    };
    let document = toml_config_fill::toml_edit::ser::to_document(&overrides).unwrap();
    assert_eq!(document["tree"].as_array().unwrap().len(), 2);
    assert_eq!(document["hash"].as_array().unwrap().len(), 2);
}
