//! 把伺服器輸出中的代入值換回 `${VAR}`（FR-299-08）。

/// 較短的值不替換，以免破壞一般文字。
const MIN_CHARS: usize = 8;

/// 本次展開實際代入的值與變數名稱；`Debug` 不印出值。
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Redactor {
    /// (值, 變數名稱)，長的在前：較短的值可能是較長者的一部分。
    values: Vec<(String, String)>,
}

impl std::fmt::Debug for Redactor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Redactor").field("values", &self.values.len()).finish()
    }
}

impl Redactor {
    pub(super) fn add(&mut self, value: &str, name: &str) {
        // stderr 逐行收集，多行的值也要能逐行比對。
        let lines = value.lines().filter(|line| line.len() < value.len());
        for part in std::iter::once(value).chain(lines) {
            if part.chars().count() >= MIN_CHARS && !self.values.iter().any(|(v, _)| v == part) {
                self.values.push((part.to_string(), name.to_string()));
            }
        }
        self.values.sort_by_key(|(v, _)| std::cmp::Reverse(v.len()));
    }

    pub fn redact(&self, text: &str) -> String {
        self.values.iter().fold(text.to_string(), |text, (value, name)| text.replace(value, &format!("${{{name}}}")))
    }
}
