//! `bashOutputMaxChars`（SA-314；REQ-294 FR-294-03，對標 Claude Code）。

use serde::{Deserialize, Deserializer};

const MIN: u64 = 4_000;
const MAX: u64 = 128_000;

/// Bash 輸出上限（字元），已夾在 4,000～128,000。不是正整數時解析失敗，由設定載入流程警告並忽略。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BashOutputMaxChars(usize);

impl BashOutputMaxChars {
    pub fn get(self) -> usize {
        self.0
    }
}

impl<'de> Deserialize<'de> for BashOutputMaxChars {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let chars = std::num::NonZeroU64::deserialize(deserializer)?;
        Ok(Self(chars.get().clamp(MIN, MAX) as usize))
    }
}

#[cfg(test)]
mod tests;
