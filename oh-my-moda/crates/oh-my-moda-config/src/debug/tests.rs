use super::*;

#[test]
fn empty_filter_shows_all() {
    assert_eq!(DebugFilter::parse("").unwrap(), DebugFilter::All);
    assert!(DebugFilter::All.allows("hooks"));
}

#[test]
fn include_filter_only_lists() {
    let f = DebugFilter::parse("hooks,mcp").unwrap();
    assert_eq!(f, DebugFilter::Include(vec!["hooks".into(), "mcp".into()]));
    assert!(f.allows("hooks"));
    assert!(f.allows("MCP"));
    assert!(!f.allows("startup"));
}

#[test]
fn exclude_filter_drops_lists() {
    let f = DebugFilter::parse("!hooks, !mcp").unwrap();
    assert_eq!(f, DebugFilter::Exclude(vec!["hooks".into(), "mcp".into()]));
    assert!(!f.allows("hooks"));
    assert!(!f.allows("mcp"));
    assert!(f.allows("startup"));
}

#[test]
fn mixed_filter_is_invalid() {
    let err = DebugFilter::parse("hooks,!mcp").unwrap_err();
    assert!(err.contains("cannot mix"), "{err}");
}

#[test]
fn status_text_reports_filter_and_output() {
    assert!(DebugConfig::status_text(None).contains("Debug mode: disabled"));
    let cfg = DebugConfig {
        filter: DebugFilter::parse("hooks,mcp").unwrap(),
        file: Some(PathBuf::from("/tmp/d.log")),
    };
    let s = DebugConfig::status_text(Some(&cfg));
    assert!(s.contains("Debug mode: enabled"), "{s}");
    assert!(s.contains("Filter: only hooks, mcp"), "{s}");
    assert!(s.contains("Output: /tmp/d.log"), "{s}");
}

#[test]
fn format_line_has_level_and_category() {
    let line = format_line("hooks", "hello");
    assert!(line.ends_with(" [DEBUG] [hooks] hello"), "{line}");
}
