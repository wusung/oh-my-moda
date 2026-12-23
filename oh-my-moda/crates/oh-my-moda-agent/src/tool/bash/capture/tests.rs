use super::*;

const SMALL: Limits = Limits { memory: 8, stored: 20, total: 1 << 30 };

async fn read(chunks: &[&[u8]], limits: Limits) -> io::Result<Stream> {
    let mut mock: Option<Box<dyn AsyncRead + Unpin>> = Some(Box::new(tokio::io::empty()));
    for chunk in chunks.iter().rev() {
        // 每個 chunk 是一次獨立的 read。
        mock = Some(Box::new(tokio::io::AsyncReadExt::chain(io::Cursor::new(chunk.to_vec()), mock.take().unwrap())));
    }
    read_all(&mut mock, &AtomicU64::new(0), &limits).await
}

fn stored(stream: &mut Stream, max: u64) -> Vec<u8> {
    let mut out = Vec::new();
    let n = stream.copy_to(&mut out, max).unwrap();
    assert_eq!(n, out.len() as u64);
    out
}

#[tokio::test]
async fn stays_in_memory_up_to_the_threshold() {
    let mut s = read(&[b"1234", b"5678"], SMALL).await.unwrap();
    assert_eq!(s.complete(), Some(&b"12345678"[..]));
    assert_eq!(stored(&mut s, 5), b"12345");
    let mut s = read(&[b"1234", b"56789"], SMALL).await.unwrap();
    assert_eq!((s.complete(), s.head(), s.bytes()), (None, &b"12345678"[..], 9));
    assert_eq!(stored(&mut s, 100), b"123456789");
}

/// K3：兩段讀取切在字元中間。
#[tokio::test]
async fn split_character_is_not_replaced() {
    for limits in [Limits::default(), SMALL] {
        let text = "中文字元";
        let (a, b) = text.as_bytes().split_at(4);
        let mut s = read(&[a, b], limits).await.unwrap();
        assert_eq!(stored(&mut s, 100), text.as_bytes());
        assert_eq!(s.char_count(), 4);
    }
}

#[tokio::test]
async fn work_file_is_capped_but_counting_continues() {
    let mut s = read(&[&[b'a'; 15], &[b'b'; 15], &[b'c'; 15]], SMALL).await.unwrap();
    assert_eq!((s.bytes(), s.char_count()), (45, 45));
    assert_eq!(stored(&mut s, 100), [vec![b'a'; 15], vec![b'b'; 5]].concat());
    assert!(s.tail().ends_with(&[b'c'; 15]));
}

#[tokio::test]
async fn tail_starts_at_a_character() {
    let text = "中".repeat(TAIL_BYTES);
    let s = read(&[text.as_bytes()], SMALL).await.unwrap();
    let tail = String::from_utf8(s.tail()).unwrap();
    assert!(tail.chars().count() >= EXCERPT_SIDE);
}

#[tokio::test]
async fn total_limit_is_shared_by_both_streams() {
    let limits = Limits { total: 10, ..SMALL };
    let total = AtomicU64::new(0);
    let mut one = Some(&b"123456"[..]);
    let mut two = Some(&b"12345"[..]);
    assert!(read_all(&mut one, &total, &limits).await.is_ok());
    assert!(read_all(&mut two, &total, &limits).await.unwrap_err().to_string().contains("exceeded 10 bytes"));
}
