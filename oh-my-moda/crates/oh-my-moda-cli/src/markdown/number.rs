//! 清單項目的符號：編號依層數改用字母或羅馬數字（與 Claude Code 相同）。

/// 羅馬數字最大可表示的號碼；更大的用數字。
const MAX_ROMAN: u64 = 3999;

const ROMAN: [(u64, &str); 13] = [
    (1000, "m"), (900, "cm"), (500, "d"), (400, "cd"), (100, "c"), (90, "xc"), (50, "l"), (40, "xl"), (10, "x"),
    (9, "ix"), (5, "v"), (4, "iv"), (1, "i"),
];

/// 項目的符號（含其後的空白）。`level` 是外層清單的層數；由 0 開始的清單（`from_zero`）全部用數字。
pub(super) fn marker(number: Option<u64>, level: usize, from_zero: bool) -> String {
    match (number, level) {
        (Some(n), _) if from_zero => format!("{n}. "),
        (None, _) => "- ".to_string(),
        (Some(n @ 1..), 1) => format!("{}. ", letters(n)),
        (Some(n @ 1..=MAX_ROMAN), 2) => format!("{}. ", roman(n)),
        (Some(n), _) => format!("{n}. "),
    }
}

/// 1＝`a`、26＝`z`、27＝`aa`。
fn letters(mut n: u64) -> String {
    let mut out = Vec::new();
    while n > 0 {
        out.push((b'a' + ((n - 1) % 26) as u8) as char);
        n = (n - 1) / 26;
    }
    out.iter().rev().collect()
}

fn roman(mut n: u64) -> String {
    let mut out = String::new();
    for (value, digits) in ROMAN {
        while n >= value {
            out.push_str(digits);
            n -= value;
        }
    }
    out
}
