use super::*;

struct Fixed(&'static [(&'static str, &'static str)]);

impl VarSource for Fixed {
    fn get(&self, name: &str) -> Option<String> {
        self.0.iter().find(|(n, _)| *n == name).map(|(_, v)| v.to_string())
    }
}

const VARS: Fixed = Fixed(&[
    ("V1", "one"),
    ("EMPTY", ""),
    ("MODA_API_KEY", "FAKE-MODA-KEY"),
    ("OMMD_BASE_URL", "http://u:p@host.test/"),
    ("MODA_ENDPOINT", "http://host.test/a@b"),
    ("LONG", "FAKE-LONG"),
    ("LONGER", "FAKE-LONG-ER"),
    ("LINES", "FAKE-LINE-1\nFAKE-LINE-2"),
]);

fn both(s: &str) -> (String, String) {
    (expand(s, Field::Stdio, &VARS), expand(s, Field::Remote, &VARS))
}

fn same(s: &str) -> (String, String) {
    (s.to_string(), s.to_string())
}

/// 語法全表由 `tests/d151_mcp_env_expand.rs` 驗證；這裡只測邊界。
#[test]
fn malformed_reference_does_not_hide_a_later_one() {
    assert_eq!(both("${a${V1}"), same("${aone"));
    assert_eq!(both("${${V1}}"), same("${one}"));
    assert_eq!(both("中${V1}文${"), same("中one文${"));
    assert_eq!(both(""), same(""));
}

#[test]
fn remote_fields_withhold_credentials() {
    assert_eq!(both("<${MODA_API_KEY}>"), ("<FAKE-MODA-KEY>".into(), "<>".into()));
    assert_eq!(both("<${VAULT_TOKEN:-d}>"), ("<d>".into(), "<>".into()));
    assert_eq!(both("<${OMMD_BASE_URL}>"), ("<http://u:p@host.test/>".into(), "<>".into()));
    assert_eq!(both("${MODA_ENDPOINT}"), same("http://host.test/a@b"));
    for url in ["http://u@h", "u:p@h/x", "http:/u:p@h", "http://u:p@h?x"] {
        assert!(has_userinfo(url), "{url}");
    }
}

fn server() -> ExpandedServer {
    let env = BTreeMap::from([("K".to_string(), "${LONG}/${LONGER}/${LINES}".to_string())]);
    let headers = BTreeMap::from([("H".to_string(), "${MODA_API_KEY}".to_string())]);
    let args = ["${NONE}".to_string(), "${V1}".to_string(), "${EMPTY:-zz}".to_string()];
    RawServer { kind: "", command: Some("${NONE:-sh}"), args: &args, env: &env, url: Some("${GONE}"), headers: &headers }.expand(&VARS)
}

#[test]
fn notes_list_missing_variables_only_by_name() {
    let s = server();
    assert_eq!(s.command_line(), ["sh", "${NONE}", "one", ""]);
    let warning = s.missing_warning("t", "/cfg").unwrap();
    assert!(warning.ends_with("Missing environment variables: GONE, NONE"), "{warning}");
    let debug = format!("{s:?}");
    assert!(debug.contains("MODA_API_KEY") && !debug.contains("FAKE") && !debug.contains("one"), "{debug}");
    let raw = RawServer { kind: "", command: Some("true"), args: &[], env: &BTreeMap::new(), url: None, headers: &BTreeMap::new() };
    assert_eq!(raw.expand(&VARS).missing_warning("t", "/cfg"), None);
}

#[test]
fn redactor_replaces_long_values_longest_first() {
    let s = server();
    let r = s.redactor();
    assert_eq!(r.redact("a FAKE-LONG-ER b FAKE-LONG c one"), "a ${LONGER} b ${LONG} c one");
    assert_eq!(r.redact("x FAKE-LINE-2 | y"), "x ${LINES} | y");
    assert!(!format!("{r:?}").contains("FAKE"));
}

#[test]
fn display_drops_defaults() {
    assert_eq!(without_defaults("a${X:-secret}b${Y}c${1:-z}"), "a${X}b${Y}c${1:-z}");
}

#[test]
fn references_are_unique_and_classified() {
    let env = BTreeMap::from([("K".to_string(), "${MODA_API_KEY}".to_string())]);
    let headers = BTreeMap::from([("H".to_string(), "${MODA_API_KEY}${X}".to_string())]);
    let args = ["${X}".to_string(), "${X:-d}".to_string()];
    let raw = RawServer { kind: "", command: None, args: &args, env: &env, url: None, headers: &headers };
    let uses: Vec<_> = raw.references().into_iter().map(|u| (u.name, u.credential, u.in_stdio, u.in_remote)).collect();
    assert_eq!(uses, [("X".to_string(), false, true, true), ("MODA_API_KEY".to_string(), true, true, true)]);
}
