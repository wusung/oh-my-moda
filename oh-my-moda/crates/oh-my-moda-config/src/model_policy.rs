//! REQ-175：模型選擇治理（availableModels／availableModelsMatch／deniedModels／enforceAvailableModels）。
//!
//! 本模組為純函式、無 I/O、無隨機，符合 NFR-175-04（判定決定性）。
//! 計算時機：settings 載入時（`load_with_report` → `merge_and_validate`）計算並快取於
//! `Settings::model_policy`；子行程繼承相同設定（FR-175-12）。
//!
//! FR-175-10（與 REQ-174 的 FR-174-13 對接）：`filter_fallback_chain` 為獨立可測函式；
//! fallback chain 解析路徑（SA-174）合入後於解析時呼叫，不合入也不影響本模組其他功能。

/// availableModelsMatch 的比對模式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MatchMode {
    /// 前綴比對（預設）：E 允許 M == E、或 M 以 `E + "-"` 開頭且餘段符合 `[0-9a-z.-]+`。
    #[default]
    Prefix,
    /// 精確比對：M == E；E 末段為純數字（`claude-opus-5`、`claude-opus-4-5`）時允許 M == E + "-" + 8 位日期。
    Exact,
}

/// 保留字條目：在 exact 模式的 availableModels 與所有 deniedModels 中一律忽略
/// （對齊 CC："best, opusplan, and default entries are ignored"）。
const RESERVED_ENTRIES: [&str; 3] = ["best", "opusplan", "default"];

const FAMILIES: [&str; 3] = ["opus", "sonnet", "haiku"];

/// 合併後的有效 policy（managed／file 層裁決完成）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelPolicy {
    /// None = 未設（或空陣列視同未設，OQ-2）。
    pub available: Option<Vec<String>>,
    /// deniedModels 生效清單（reserved 已剔除）。空 = 未封鎖任何模型。
    pub denied: Vec<String>,
    pub match_mode: MatchMode,
    pub enforce: bool,
}

/// Default（無顯式指定模型）解析結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DefaultResolution {
    /// Default 不需改道（在清單內且未被 deny，或 enforce 關閉且未被 deny）。
    Unchanged,
    /// Default 被改道至清單第一個可用條目（FR-175-07／OQ-6：不查 endpoint）。
    Rerouted { from: String, to: String },
    /// 無任何可用條目，或 Default 被 deny 且無可用改道目標：啟動必須失敗（FR-175-05d／FR-175-07）。
    Blocked,
}

/// 家族別名（opus／sonnet／haiku）字面值。
pub fn is_family_alias(s: &str) -> bool {
    FAMILIES.contains(&s)
}

pub fn is_reserved_entry(s: &str) -> bool {
    RESERVED_ENTRIES.contains(&s)
}

/// resolve_model_alias 的字串版本：僅裸字串完全相符 `opus`/`sonnet`/`haiku` 才解析，
/// 語意與 settings::resolve_model_alias 一致。
pub fn resolve_alias_str(name: &str) -> String {
    let var = match name {
        "opus" => Some("OMMD_DEFAULT_OPUS_MODEL"),
        "sonnet" => Some("OMMD_DEFAULT_SONNET_MODEL"),
        "haiku" => Some("OMMD_DEFAULT_HAIKU_MODEL"),
        _ => None,
    };
    match var {
        // 舊名 ANTHROPIC_DEFAULT_*_MODEL 後備由 crate::env::lookup_env 處理（REQ-184）
        Some(v) => crate::env::lookup_env(v).unwrap_or_else(|| name.to_string()),
        None => name.to_string(),
    }
}

/// 模型屬於哪個家族（若屬於）。
/// 判定依據：字面或解析後的值等於家族名，或以 `claude-<family>-` 開頭。
fn family_of(s: &str) -> Option<&'static str> {
    for fam in FAMILIES {
        if s == fam {
            return Some(fam);
        }
        if s.starts_with("claude-") && s.len() > "claude-".len() {
            let rest = &s["claude-".len()..];
            if rest.starts_with(fam) && rest[fam.len()..].starts_with('-') {
                return Some(fam);
            }
        }
    }
    None
}

/// exact 模式 dated 例外的前提：E 的末段為純數字（`claude-opus-5`、`claude-opus-4-5` 皆可）。
/// 對齊 AC-175-05（`claude-opus-5` 允許 `claude-opus-5-20250901`）與 FR-175-04（`claude-opus-4-5`
/// 允許 `claude-opus-4-5-20251101`）。
fn has_trailing_numeric_segment(entry: &str) -> bool {
    match entry.rsplit('-').next() {
        Some(seg) => !seg.is_empty() && seg.bytes().all(|b| b.is_ascii_digit()),
        None => false,
    }
}

/// 條目 E 是否允許模型 M（FR-175-03 prefix／FR-175-04 exact）。
/// 比對皆為 ASCII 大小寫敏感。
pub fn entry_matches(entry: &str, model: &str, mode: MatchMode) -> bool {
    // 家族別名：兩種模式皆允許整個家族（FR-175-03c / FR-175-04）。
    if is_family_alias(entry) {
        let fam = entry;
        let e_resolved = resolve_alias_str(entry);
        for cand in [model.to_string(), resolve_alias_str(model)] {
            if cand == e_resolved || cand == entry {
                return true;
            }
            if family_of(&cand) == Some(fam) {
                return true;
            }
        }
        return false;
    }
    match mode {
        MatchMode::Prefix => {
            if model == entry {
                return true;
            }
            if let Some(rest) = model.strip_prefix(entry).and_then(|r| r.strip_prefix('-')) {
                // FR-175-03(b)：M == E + "-" + 一個或多個 [0-9a-z.-]+ 片段
                return !rest.is_empty()
                    && rest.chars().all(|c| {
                        c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '-'
                    });
            }
            false
        }
        MatchMode::Exact => {
            if model == entry {
                return true;
            }
            // FR-175-04／AC-175-05 dated 例外：E 末段為純數字時，允許
            // M == E + "-" + 8 位日期（如 claude-opus-4-5-20251101）
            if has_trailing_numeric_segment(entry) {
                if let Some(suffix) = model.strip_prefix(entry).and_then(|r| r.strip_prefix('-')) {
                    return suffix.len() == 8 && suffix.bytes().all(|b| b.is_ascii_digit());
                }
            }
            false
        }
    }
}

impl ModelPolicy {
    /// availableModels 生效條目（保留字一律剔除；清單順序保留，FR-175-04「一律忽略」）。
    fn available_entries(&self) -> Option<Vec<&str>> {
        self.available.as_ref().map(|list| {
            list.iter()
                .filter(|e| !is_reserved_entry(e))
                .map(|s| s.as_str())
                .collect()
        })
    }

    /// deny 優先於 allow（FR-175-05/06，any-true-denies）。
    pub fn is_denied(&self, model: &str) -> bool {
        self.denied
            .iter()
            .any(|e| entry_matches(e, model, self.match_mode))
    }

    /// 模型是否可被選用／執行：未被 deny 且（未設清單或命中清單）。
    pub fn is_allowed(&self, model: &str) -> bool {
        if self.is_denied(model) {
            return false;
        }
        match self.available_entries() {
            None => true,
            Some(entries) => entries
                .iter()
                .any(|e| entry_matches(e, model, self.match_mode)),
        }
    }

    /// FR-323-24/26/27：自訂供應商的模型允許性。
    /// - `denied` 任一條目以 `entry_matches` 符合 `full` 或 `name` → `false`。
    /// - 沒有設定 `available` → `true`。
    /// - 有設定時，只看以「`<供應商>/`」開頭的條目，且 `entry_matches(條目, full, …)` 成立才允許；
    ///   `opus` 等家族條目與沒有前綴的條目不算。
    pub fn is_allowed_custom(&self, full: &str, name: &str) -> bool {
        if self
            .denied
            .iter()
            .any(|e| entry_matches(e, full, self.match_mode) || entry_matches(e, name, self.match_mode))
        {
            return false;
        }
        match &self.available {
            None => true,
            Some(entries) => entries.iter().any(|e| {
                let Some((_provider, _rest)) = e.split_once('/') else {
                    return false; // 沒有前綴的條目（含 opus 家族）不算
                };
                entry_matches(e, full, self.match_mode)
            }),
        }
    }

    /// 清單順序首個未被 deny 的條目（OQ-6：不查 endpoint）。
    pub fn first_available(&self) -> Option<String> {
        self.first_available_with(&|_| None)
    }

    /// `name_of` 對自訂供應商的模型回傳供應商後的名稱；完整名稱或它被封鎖都算（D-409）。
    fn is_denied_with(&self, model: &str, name_of: &dyn Fn(&str) -> Option<String>) -> bool {
        self.is_denied(model) || name_of(model).is_some_and(|name| self.is_denied(&name))
    }

    fn first_available_with(&self, name_of: &dyn Fn(&str) -> Option<String>) -> Option<String> {
        let entries = self.available_entries()?;
        entries
            .into_iter()
            .find(|e| !self.is_denied_with(e, name_of))
            .map(|s| s.to_string())
    }

    /// FR-175-07／FR-175-05(d)：Default 解析結果裁決。
    pub fn resolve_default(&self, base: &str) -> DefaultResolution {
        self.resolve_default_with(base, &|_| None)
    }

    /// 同 [`Self::resolve_default`]；`name_of` 見 [`Self::is_denied_with`]。自訂供應商的模型在
    /// `enforceAvailableModels` 下依 [`Self::is_allowed_custom`] 判斷。
    pub(crate) fn resolve_default_with(&self, base: &str, name_of: &dyn Fn(&str) -> Option<String>) -> DefaultResolution {
        let denied = self.is_denied_with(base, name_of);
        let available_nonempty = matches!(&self.available, Some(v) if !v.is_empty());
        if !self.enforce {
            // FR-175-05(d)：被 deny 的模型不得作為 Default 執行（OQ-5 fail-closed）。
            return if denied {
                DefaultResolution::Blocked
            } else {
                DefaultResolution::Unchanged
            };
        }
        if !available_nonempty {
            // enforceAvailableModels 對未設／空清單無作用（FR-175-07）；deny 仍優先。
            return if denied {
                DefaultResolution::Blocked
            } else {
                DefaultResolution::Unchanged
            };
        }
        let allowed = match name_of(base) {
            Some(name) => self.is_allowed_custom(base, &name),
            None => self.is_allowed(base),
        };
        if allowed {
            return DefaultResolution::Unchanged;
        }
        match self.first_available_with(name_of) {
            Some(to) => DefaultResolution::Rerouted {
                from: base.to_string(),
                to,
            },
            None => DefaultResolution::Blocked,
        }
    }

    /// 啟動錯誤訊息用：允許清單的人類可讀內容（不含憑證）。
    pub fn allowed_display(&self) -> String {
        match &self.available {
            Some(list) if !list.is_empty() => list.join(", "),
            _ => "（未設 availableModels，僅受 deniedModels 限制）".to_string(),
        }
    }

    /// 啟動錯誤訊息用：被封鎖清單的人類可讀內容。
    pub fn denied_display(&self) -> String {
        if self.denied.is_empty() {
            "（無）".to_string()
        } else {
            self.denied.join(", ")
        }
    }
}

