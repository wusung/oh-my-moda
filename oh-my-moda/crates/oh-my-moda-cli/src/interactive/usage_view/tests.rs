use super::*;

#[test]
fn keys_map_to_command_lines() {
    assert_eq!(key_command(b'd', Window::Week), Some("/usage d\n"));
    assert_eq!(key_command(b'w', Window::Day), Some("/usage w\n"));
    // r 重試時保留目前視窗。
    assert_eq!(key_command(b'r', Window::Day), Some("/usage d\n"));
    assert_eq!(key_command(b'r', Window::Week), Some("/usage w\n"));
    assert_eq!(key_command(b'x', Window::Day), None);
}

#[test]
fn key_commands_parse_back_to_the_same_window() {
    for (key, want) in [(b'd', Window::Day), (b'w', Window::Week)] {
        let line = key_command(key, Window::Day).unwrap();
        assert_eq!(usage::parse_slash(line), Some(want));
    }
}
