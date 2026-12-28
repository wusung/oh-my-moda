use super::*;

const SMALL: Limits = Limits { memory: 8, stored: 20, total: 1 << 30 };

/// 每個 chunk 對應一次讀取（與 `pump` 的寫入順序相同）。
fn read(chunks: &[&[u8]], limits: Limits) -> Stream {
    let mut s = Stream::default();
    for chunk in chunks {
        s.push(chunk, &limits);
    }
    s
}

fn stored(stream: &mut Stream, max: u64) -> Vec<u8> {
    let mut out = Vec::new();
    let n = stream.copy_to(&mut out, max).unwrap();
    assert_eq!(n, out.len() as u64);
    out
}

#[test]
fn stays_in_memory_up_to_the_threshold() {
    let mut s = read(&[b"1234", b"5678"], SMALL);
    assert_eq!(s.complete(), Some(&b"12345678"[..]));
    assert_eq!(stored(&mut s, 5), b"12345");
    let mut s = read(&[b"1234", b"56789"], SMALL);
    assert_eq!((s.complete(), s.head(), s.bytes()), (None, &b"12345678"[..], 9));
    assert_eq!(stored(&mut s, 100), b"123456789");
}

/// K3：兩段讀取切在字元中間。
#[test]
fn split_character_is_not_replaced() {
    for limits in [Limits::default(), SMALL] {
        let text = "中文字元";
        let (a, b) = text.as_bytes().split_at(4);
        let mut s = read(&[a, b], limits);
        assert_eq!(stored(&mut s, 100), text.as_bytes());
        assert_eq!(s.char_count(), 4);
    }
}

#[test]
fn work_file_is_capped_but_counting_continues() {
    let mut s = read(&[&[b'a'; 15], &[b'b'; 15], &[b'c'; 15]], SMALL);
    assert_eq!((s.bytes(), s.char_count()), (45, 45));
    assert_eq!(stored(&mut s, 100), [vec![b'a'; 15], vec![b'b'; 5]].concat());
    assert!(s.tail().ends_with(&[b'c'; 15]));
}

#[test]
fn tail_starts_at_a_character() {
    let text = "中".repeat(TAIL_BYTES);
    let s = read(&[text.as_bytes()], SMALL);
    let tail = String::from_utf8(s.tail()).unwrap();
    assert!(tail.chars().count() >= EXCERPT_SIDE);
}
