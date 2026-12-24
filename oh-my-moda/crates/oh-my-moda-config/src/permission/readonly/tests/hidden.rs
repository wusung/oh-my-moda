//! 會讓畫面與實際內容不同的字元（D-172 修正輪 2 第 5 點）。

use super::Fx;

#[test]
fn hidden_characters_are_never_read_only() {
    let fx = Fx::new();
    let hidden = ['\u{1}', '\u{8}', '\r', '\u{1b}', '\u{7f}', '\u{85}', '\u{ad}', '\u{200b}', '\u{200d}', '\u{200e}', '\u{202e}', '\u{2028}', '\u{2060}', '\u{2066}', '\u{3164}', '\u{feff}', '\u{e0041}'];
    for c in hidden {
        for command in ["true", "echo", "ls", "cat", "printf %s", "grep x"] {
            fx.asks(&[&format!("{command} a{c}b"), &format!("{command} 'a{c}b'"), &format!("ls; {command} a # {c}"), &format!("{command} a.txt | cat <<'E'\n{c}\nE")]);
        }
    }
}

#[test]
fn ordinary_unicode_names_are_accepted() {
    let fx = Fx::new();
    for name in ["說明.txt", "🚀.md", "❤\u{fe0f}.md", "café.txt", "ひらがな"] {
        fx.put(&format!("home/work/{name}"));
        fx.read_only(&[&format!("cat {name}"), &format!("ls '{name}'"), &format!("echo {name}\tx\ntrue")]);
    }
}
