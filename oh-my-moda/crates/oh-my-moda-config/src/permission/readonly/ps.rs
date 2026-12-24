//! `ps` 只放行列舉的寫法（REQ-304「`ps` 的條件」）。
//!
//! 以標準語法解析失敗時，`ps` 會把同一組引數改用 BSD 語法重新解析；這時 `e` 是「顯示環境變數」，
//! 會列出其他行程的金鑰。會觸發的寫法很多，有些只在有控制終端機時出現，所以沒有列舉的一律詢問。
//! `tests/real_programs/ps.rs` 以真正的 `ps` 核對這兩份字母。

use super::files::Scope;
use super::Checked;
use crate::bash_script::ShellWord;

/// 不帶 `-` 的群組接受的字母。
pub(super) const BSD: &str = "afjuwx";
/// `-` 開頭的群組接受的字母；都不取值。
pub(super) const STANDARD: &str = "AadefFHjlLw";

pub(super) fn check(args: &[ShellWord], _: &Scope) -> Checked {
    let args: Vec<String> = args.iter().map(ShellWord::text).collect();
    let listed = args.iter().all(|a| is_group(a, BSD)) || args.iter().all(|a| is_standard(a)) || selects_processes(&args);
    if listed { Ok(()) } else { Err("ps may show environment variables".to_string()) }
}

fn is_group(text: &str, letters: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| letters.contains(c))
}

fn is_standard(arg: &str) -> bool {
    arg.strip_prefix('-').is_some_and(|group| is_group(group, STANDARD))
}

/// 一個 `-p 編號`，其他引數是不含 `e` 的群組。
fn selects_processes(args: &[String]) -> bool {
    let Some(at) = args.iter().position(|a| a == "-p") else { return false };
    let is_number = |n: &str| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit());
    let others = args[..at].iter().chain(args.iter().skip(at + 2));
    args.get(at + 1).is_some_and(|ids| ids.split(',').all(is_number)) && others.into_iter().all(|a| is_standard(a) && !a.contains('e'))
}
