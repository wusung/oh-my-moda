use super::strip_sequences as strip;

#[test]
fn csi_sequences_are_removed() {
    assert_eq!(strip(b"\x1b[A\x1b[B\n"), b"\n".to_vec());
    assert_eq!(strip(b"\x1b[1;5C n\n"), b" n\n".to_vec());
    assert_eq!(strip(b"\x1b[A\x1b[B\x1bx\x1b[An\n"), b"n\n".to_vec());
}

#[test]
fn ss3_sequences_are_removed() {
    assert_eq!(strip(b"\x1bOA\n"), b"\n".to_vec());
    assert_eq!(strip(b"\x1bOPn\n"), b"n\n".to_vec());
}

#[test]
fn alt_combinations_are_removed() {
    assert_eq!(strip(b"\x1bx\n"), b"\n".to_vec());
    assert_eq!(strip(b"y\x1b.n\n"), b"yn\n".to_vec());
}

#[test]
fn incomplete_tail_is_kept_for_escape_flow() {
    assert_eq!(strip(b"n\x1b"), b"n\x1b".to_vec());
    assert_eq!(strip(b"\x1b["), b"\x1b[".to_vec());
    assert_eq!(strip(b"\x1b[1;"), b"\x1b[1;".to_vec());
    assert_eq!(strip(b"\x1bO"), b"\x1bO".to_vec());
    assert_eq!(strip(b"\x1b\n"), b"\x1b\n".to_vec());
    assert_eq!(strip(b"\x1b[\n"), b"\x1b[\n".to_vec());
}

#[test]
fn esc_before_esc_is_kept() {
    assert_eq!(strip(b"\x1b\x1b"), b"\x1b\x1b".to_vec());
}

#[test]
fn paste_markers_are_kept() {
    assert_eq!(strip(b"\x1b[200~y\x1b[201~\n"), b"\x1b[200~y\x1b[201~\n".to_vec());
    assert_eq!(strip(b"\x1b[200~\x1b[Ay\x1b[201~\n"), b"\x1b[200~\x1b[Ay\x1b[201~\n".to_vec());
    assert_eq!(strip(b"\x1b[200~a\x1bb\x1b[201~\n"), b"\x1b[200~a\x1bb\x1b[201~\n".to_vec());
    assert_eq!(strip(b"\x1b[A\x1b[200~a\x1b[201~\x1bx\n"), b"\x1b[200~a\x1b[201~\n".to_vec());
}

#[test]
fn plain_answers_are_unchanged() {
    assert_eq!(strip(b"yes\n"), b"yes\n".to_vec());
    assert_eq!(strip(b"\n"), b"\n".to_vec());
    assert_eq!(strip("是\n".as_bytes()), "是\n".as_bytes().to_vec());
}
