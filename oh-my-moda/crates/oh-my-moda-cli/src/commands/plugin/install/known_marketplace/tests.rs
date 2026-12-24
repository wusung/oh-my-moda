use super::*;

#[test]
fn local_manifest_paths_reads_directory_and_file_sources() {
    let settings = r#"{"extraKnownMarketplaces": {
        "d": {"source": {"source": "directory", "path": "/opt/mk"}},
        "f": {"source": {"source": "file", "path": "/opt/x/marketplace.json"}},
        "g": {"source": {"source": "git", "url": "https://example.invalid/r.git"}}
    }}"#;
    let mut paths = local_manifest_paths(settings);
    paths.sort();
    assert_eq!(
        paths,
        vec![
            PathBuf::from("/opt/mk/.claude-plugin/marketplace.json"),
            PathBuf::from("/opt/x/marketplace.json"),
        ]
    );
}

#[test]
fn local_manifest_paths_empty_on_bad_or_missing_section() {
    assert!(local_manifest_paths("not json").is_empty());
    assert!(local_manifest_paths("{}").is_empty());
}

#[test]
fn manifest_lists_plugin_matches_exact_name() {
    let manifest = r#"{"name": "mk", "plugins": [{"name": "d093pl"}, {"name": "other"}]}"#;
    assert!(manifest_lists_plugin(manifest, "d093pl"));
    assert!(!manifest_lists_plugin(manifest, "d093"));
    assert!(!manifest_lists_plugin(manifest, ""));
    assert!(!manifest_lists_plugin("{}", "d093pl"));
    assert!(!manifest_lists_plugin("broken", "d093pl"));
}

#[test]
fn empty_name_is_never_found() {
    assert!(!is_plugin_in_marketplace(""));
}
