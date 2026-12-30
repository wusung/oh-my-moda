use super::*;

/// 依序在等待指定時間後給出一段資料；用完後為 EOF。
struct Slow(Vec<(u64, &'static [u8])>);

impl Read for Slow {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.0.is_empty() {
            return Ok(0);
        }
        let (wait, data) = self.0.remove(0);
        std::thread::sleep(Duration::from_millis(wait));
        buf[..data.len()].copy_from_slice(data);
        Ok(data.len())
    }
}

fn read(parts: Vec<(u64, &'static [u8])>, limit: u64) -> Option<String> {
    read_within(Slow(parts), Duration::from_millis(limit)).unwrap()
}

#[test]
fn only_the_first_data_has_a_limit() {
    assert_eq!(read(vec![(3000, b"late")], 50), None);
    assert_eq!(read(vec![(0, b"a"), (400, b"b\n")], 200).as_deref(), Some("ab\n"), "收到第一筆之後沒有上限");
    assert_eq!(read(vec![], 5000).as_deref(), Some(""), "EOF 不等待");
}

/// 一個字元被切在兩次讀取之間時不算錯誤；真的不是 UTF-8 才是。
#[test]
fn bytes_are_decoded_after_everything_is_read() {
    let text = "中".as_bytes();
    assert_eq!(read(vec![(0, &text[..1]), (0, &text[1..])], 5000).as_deref(), Some("中"));
    let error = read_within(&b"\xff\xfe"[..], Duration::from_secs(5)).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
}

#[test]
fn the_argument_comes_first_and_stdin_is_kept_as_is() {
    for (positional, piped, expected) in [
        ("go", "PIPED\n", "go\nPIPED\n"),
        ("go", "", "go"),
        ("", "PIPED\n", "PIPED\n"),
        ("", "  indented\n", "  indented\n"),
        ("", " \n", ""),
        ("", "", ""),
        ("", "/code-review main\n", "/code-review main"),
        ("", "  /help\n", "  /help\n"), // 前面有空白的斜線文字不當成指令，原文不變（FR-296-04）
        ("/code-review", "x\n", "/code-review\nx\n"),
    ] {
        assert_eq!(merge(positional, piped.to_string()), expected, "{positional:?} {piped:?}");
    }
}
