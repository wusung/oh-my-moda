use super::McpTransport::{self, *};

#[test]
fn type_wins_and_command_decides_without_it() {
    for (kind, has_command, want) in [
        ("", true, Stdio),
        ("", false, Http),
        ("stdio", false, Stdio),
        ("STDIO", true, Stdio),
        ("http", true, Http),
        ("Streamable-HTTP", true, Http),
        ("SSE", true, Sse),
        ("ws", true, Ws),
        ("WSS", true, Unsupported("WSS".into())),
        ("websocket", true, Unsupported("websocket".into())),
        (" stdio", true, Unsupported(" stdio".into())),
    ] {
        assert_eq!(McpTransport::resolve(kind, has_command), want, "{kind:?} {has_command}");
    }
}

#[test]
fn display_escapes_control_characters() {
    assert_eq!(Unsupported("a\x1b[2J".into()).to_string(), "a\\u{1b}[2J");
    assert_eq!(format!("{:<6}|", Sse), "sse   |");
}
