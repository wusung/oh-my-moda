use super::*;

fn events(chunks: &[&[u8]]) -> Vec<Event> {
    let mut parser = Parser::default();
    chunks.iter().flat_map(|c| parser.feed(c).unwrap()).collect()
}

#[test]
fn crlf_and_multiline_data_join_with_newline() {
    let got = events(&[b"data: a\r\ndata: b\r\n\r\n"]);
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].data, "a\nb");
}

#[test]
fn comments_and_bare_cr_line_ends() {
    let got = events(&[b":ping\r\rdata: x\r\r"]);
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].data, "x");
}

#[test]
fn crlf_split_across_chunks_is_one_line_end() {
    let got = events(&[b"data: x\r", b"\n\r\n"]);
    assert_eq!(got.len(), 1, "CR LF split across chunks must not add a blank line: {got:?}");
    assert_eq!(got[0].data, "x");
}

#[test]
fn id_and_retry_are_kept() {
    let got = events(&[b"id: 7\nretry: 300\ndata: {}\n\n"]);
    assert_eq!(got[0].id.as_deref(), Some("7"));
    assert_eq!(got[0].retry, Some(300));
}

#[test]
fn oversized_event_is_an_error() {
    let mut parser = Parser::default();
    let big = vec![b'a'; MAX_EVENT_BYTES + 1];
    let mut line = b"data: ".to_vec();
    line.extend_from_slice(&big);
    assert!(parser.feed(&line).is_err());
}
