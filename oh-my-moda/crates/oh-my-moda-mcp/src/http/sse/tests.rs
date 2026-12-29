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

/// 只有 `id`、沒有 `data` 的事件，`id` 仍要算數（接續用）。
#[test]
fn id_without_data_still_counts() {
    let got = events(&[b"id: e1\n\n"]);
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].id.as_deref(), Some("e1"));
    assert_eq!(got[0].data, "");
}

/// `data` 是空字串的事件，`id` 也要算數。
#[test]
fn empty_data_id_still_counts() {
    let got = events(&[b"id: e1\ndata:\n\n"]);
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].id.as_deref(), Some("e1"));
}

/// `id:` 為空字串時視為沒有 id。
#[test]
fn empty_id_is_none() {
    let got = events(&[b"id:\ndata: {}\n\n"]);
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].id, None);
}

/// 只收到 `id:` 行、未遇到空行就斷線時，該 `id` 不算數（不派送事件）。
#[test]
fn id_only_without_blank_line_is_not_dispatched() {
    let mut parser = Parser::default();
    let got = parser.feed(b"id: e1\n").unwrap();
    assert!(got.is_empty(), "未遇到空行不得派送：{got:?}");
    // 後續補上空行才派送。
    let got = parser.feed(b"\n").unwrap();
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].id.as_deref(), Some("e1"));
}

/// 只有 `retry` 的事件也要派送，接續的等待時間才會更新；後面的事件沿用先前的 `id`。
#[test]
fn retry_only_event_and_id_carry_over() {
    let got = events(&[b"id: e1\ndata: {}\n\nretry: 250\n\n: comment\n\n"]);
    assert_eq!(got.len(), 2, "只有註解時不派送：{got:?}");
    assert_eq!((got[1].id.as_deref(), got[1].retry), (Some("e1"), Some(250)));
}
