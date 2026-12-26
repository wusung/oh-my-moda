use super::{is_closed, is_covered};
use crate::bash_script::{scan, substitutions};

struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }

    fn text(&mut self) -> String {
        const PARTS: [&str; 29] = [
            "$(", ")", "${", "}", "${x:-a}", "$[", "${ ", "; }", "a", " ", "$(pwd)", "$((", "))", "'", "\"", ";", "|", "<(", ">(", "a[", "]", "#", "\n", "$x", "/", "case a in ", "a)", "esac", "<<E\n",
        ];
        (0..1 + self.below(9)).map(|_| PARTS[self.below(PARTS.len())]).collect()
    }
}

/// `literal` 在 `scan` 全部成功時略過 `substitutions`：找到的命令必須都已經在 `scan` 的結果中。
#[test]
fn scanning_finds_everything_the_second_pass_finds() {
    let mut random = Random(0x0D22_5000_0000_0001);
    let mut compared = 0;
    for _ in 0..200_000 {
        let text = random.text();
        let found = scan(&text, &mut 1_000_000);
        if !found.broken.is_empty() || found.subs.is_empty() || !is_covered(&text) {
            continue;
        }
        compared += 1;
        let (subs, done) = substitutions(&text);
        assert!(done.is_ok(), "{text:?}");
        assert!(subs.iter().all(|sub| found.subs.contains(sub)), "{text:?}");
    }
    assert!(compared > 5_000, "{compared}");
}

/// 已經掃描過的文字中，完整的片段不必再掃描。
#[test]
fn closed_text_gives_the_same_commands_anywhere() {
    let mut random = Random(0x0D22_5000_0000_0002);
    let mut compared = 0;
    for _ in 0..2_000_000 {
        let text = random.text();
        if !is_closed(&text) {
            continue;
        }
        let whole = format!("{}{text}{}", random.text(), random.text());
        let (inner, outer) = (scan(&text, &mut 1_000_000), scan(&whole, &mut 1_000_000));
        if inner.subs.is_empty() || !outer.broken.is_empty() {
            continue;
        }
        compared += 1;
        assert!(inner.subs.iter().all(|sub| outer.subs.contains(sub)), "{text:?} in {whole:?}");
    }
    assert!(compared > 1_000, "{compared}");
}
