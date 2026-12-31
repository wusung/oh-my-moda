use super::{lines, State};
use uuid::Uuid;

#[test]
fn only_ascii_names_replace_the_command() {
    let id = Uuid::nil();
    let first = |command| lines(command, id).lines().nth(1).unwrap().split(' ').next().unwrap().to_string();
    for (given, shown) in [("mytool", "mytool"), ("my_tool-2", "my_tool-2"), ("abc\n", "abc")] {
        assert_eq!(first(Some(given)), shown, "{given:?}");
    }
    for bad in ["my tool", "my;rm", "-tool", "a/b", "", "\n", "工具", "mytöol", "a\x1b[31m", "a\r", "a\nb"] {
        assert_eq!(first(Some(bad)), "ommd", "{bad:?}");
    }
    assert_eq!(lines(None, id), format!("Resume this session with:\nommd --resume {id}\n"));
}

#[test]
fn only_a_session_that_got_a_message_is_resumable() {
    let (a, b) = (Uuid::new_v4(), Uuid::new_v4());
    let mut state = State { current: Some(a), sent: Vec::new() };
    assert_eq!(state.resumable(), None);
    state.sent();
    assert_eq!(state.resumable(), Some(a));
    state.current = Some(b);
    assert_eq!(state.resumable(), None);
    state.current = None;
    state.sent();
    assert_eq!(state.resumable(), None);
}
