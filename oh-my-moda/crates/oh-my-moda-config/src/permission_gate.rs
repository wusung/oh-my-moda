//! REQ-173：權限模式閘門（`disableBypassPermissionsMode` / `disableAutoMode`）。
//! 閘門鍵的原始值語意與跨層 any-true-wins 評估；閘門發生在 decide() 之前。

use std::path::{Path, PathBuf};
use serde::Deserialize;
use crate::settings::{FallbackParse, PermissionMode, PermissionPrompts, Settings};

/// 單一閘門鍵的原始值語意。
/// - 字串 `"disable"`（大小寫敏感，與 CC 對齊）→ 閘門啟用。
/// - 布林 `false` 或缺席 → 閘門不啟用。
/// - 其他一切（`true`、`"yes"`、`1`、`null`、物件、陣列）→ 閘門啟用＋警告（fail-closed，寧鎖不放）。
/// `Ambiguous` 保留原始值的 JSON 表示（`true`/`"yes"`/`1`/`null`/`{}`/…），供 AC-173-05 警告顯示該鍵值。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum GateValue {
    #[default]
    Absent,
    Off,
    On,
    /// 原始值非 `"disable"` 字串亦非 `false`；`String` 為該值經 `serde_json::Value::to_string()` 後的表示
    Ambiguous(String),
}

impl<'de> Deserialize<'de> for GateValue {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let v = serde_json::Value::deserialize(deserializer)?;
        Ok(match v {
            serde_json::Value::String(s) if s == "disable" => GateValue::On,
            serde_json::Value::Bool(false) => GateValue::Off,
            _ => GateValue::Ambiguous(v.to_string()),
        })
    }
}

/// 單一閘門的評估結果（跨層 any-true-wins）。
#[derive(Debug, Clone, Default)]
pub struct GateState {
    /// 閘門是否啟用。
    pub enabled: bool,
    /// 觸發閘門的來源檔絕對路徑（未啟用時為 None）。
    pub source: Option<String>,
    /// 觸發閘門的鍵名（供警告與 `/permissions` 顯示使用）。
    pub key: Option<String>,
}

/// bypass 閘門的值提取（`permissions.disableBypassPermissionsMode`）。
pub fn pick_bypass(s: &Settings) -> (GateValue, Option<&str>) {
    (
        s.permissions.disable_bypass_permissions_mode.clone(),
        Some("permissions.disableBypassPermissionsMode"),
    )
}

/// auto 閘門的值提取（頂層 `disableAutoMode` 與 `permissions.disableAutoMode` 別名取 OR）。
pub fn pick_auto(s: &Settings) -> (GateValue, Option<&str>) {
    let top = s.disable_auto_mode.clone();
    let perm = s.permissions.disable_auto_mode.clone();
    if matches!(&top, GateValue::On) || matches!(&perm, GateValue::On) {
        let key = if matches!(&top, GateValue::On) {
            "disableAutoMode"
        } else {
            "permissions.disableAutoMode"
        };
        return (GateValue::On, Some(key));
    }
    if matches!(&top, GateValue::Ambiguous(_)) {
        return (top, Some("disableAutoMode"));
    }
    if matches!(&perm, GateValue::Ambiguous(_)) {
        return (perm, Some("permissions.disableAutoMode"));
    }
    (GateValue::Off, None)
}

/// 評估單一閘門鍵在 managed ∪ 各非 managed 檔案層的 any-true-wins 結果。
/// 任何一層為 On/Ambiguous 即啟用；Off/Absent 不解除其他層已設下的 "disable"。
/// 來源須指向實際啟用閘門的檔案：managed 優先，其次取優先序最高者（file_layers
/// 為低→高順序，故反轉迭代；先命中者即為最高優先序）。
pub fn eval_gate(
    managed: &Option<(String, PathBuf, Settings, FallbackParse)>,
    file_layers: &[(String, PathBuf, Settings, FallbackParse)],
    pick: fn(&Settings) -> (GateValue, Option<&str>),
    warnings: &mut Vec<String>,
) -> GateState {
    let mut enabled = false;
    let mut source: Option<String> = None;
    let mut key: Option<String> = None;
    let mut ambiguous_warned = false;

    let mut consider = |path: &Path, s: &Settings| {
        let (v, k) = pick(s);
        match v {
            GateValue::On => {
                enabled = true;
                if source.is_none() {
                    source = Some(absolute_source(path));
                    key = k.map(|s| s.to_string());
                }
            }
            GateValue::Ambiguous(raw) => {
                enabled = true;
                if source.is_none() {
                    source = Some(absolute_source(path));
                    key = k.map(|s| s.to_string());
                }
                if !ambiguous_warned {
                    warnings.push(format!(
                        "閘門鍵值 {raw} 非 \"disable\" 亦非 false，視為啟用（fail-closed）：{}",
                        path.display()
                    ));
                    ambiguous_warned = true;
                }
            }
            GateValue::Off | GateValue::Absent => {}
        }
    };

    // managed 層最高優先：先評估，若已啟用則鎖定來源（managed 的 false 不解除 file 層 disable）。
    if let Some((_, path, s, _)) = managed {
        consider(path, s);
    }
    // 非 managed 層由高優先序到低優先序評估；任一層設 disable 即啟用，source 鎖定為
    // 實際啟用閘門的最高優先序檔案（多檔同時啟用時只列一個）。
    for (_, path, s, _) in file_layers.iter().rev() {
        consider(path, s);
    }

    GateState { enabled, source, key }
}

/// 應用閘門到 mode/prompts（在 decide() 之前呼叫）。
pub fn apply_gate(
    mode: PermissionMode,
    prompts: PermissionPrompts,
    bypass_gate: &GateState,
    auto_gate: &GateState,
) -> (PermissionMode, PermissionPrompts) {
    let mut mode = mode;
    let mut prompts = prompts;
    if bypass_gate.enabled {
        if mode == PermissionMode::BypassPermissions {
            mode = PermissionMode::Manual;
        }
        prompts = PermissionPrompts::User; // FR-173-05(b)：prompts: auto 不生效，依 Manual 模式處理
    }
    if auto_gate.enabled && mode == PermissionMode::Auto {
        mode = PermissionMode::Manual;
    }
    (mode, prompts)
}

/// `/permissions` 的閘門狀態行（REQ-173 AC-173-10）：每個閘門一行，啟用時含來源檔路徑。
pub fn render_gate_lines(bypass_gate: &GateState, auto_gate: &GateState) -> String {
    let line = |name: &str, g: &GateState| {
        let state = if g.enabled {
            format!("啟用（來源：{}）", g.source.as_deref().unwrap_or("未知"))
        } else {
            "未啟用".to_string()
        };
        format!("閘門 {name}：{state}\n")
    };
    line("disableBypassPermissionsMode", bypass_gate) + &line("disableAutoMode", auto_gate)
}

/// 評估 bypass／auto 兩個閘門（managed ∪ 各非 managed 檔案層，any-true-wins）；須在 merge 取走各層之前呼叫。
pub fn eval_gates(
    managed: &Option<(String, PathBuf, Settings, FallbackParse)>,
    file_layers: &[(String, PathBuf, Settings, FallbackParse)],
    warnings: &mut Vec<String>,
) -> (GateState, GateState) {
    let bypass_gate = eval_gate(managed, file_layers, pick_bypass, warnings);
    let auto_gate = eval_gate(managed, file_layers, pick_auto, warnings);
    (bypass_gate, auto_gate)
}

/// FR-173-09：來源檔絕對路徑（專案層候選路徑是相對於 cwd 的路徑）。只做字面轉換，不解析 symlink、不碰檔案。
fn absolute_source(path: &Path) -> String {
    std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf()).display().to_string()
}

/// FR-173-09 機讀警告（不含 `warning: ` 前綴）：要求的 mode／prompts 被閘門擋下時，每個閘門至多一行。
/// 傳入值須為套用 [`apply_gate`] 之前的要求值；設定檔與 CLI 旗標共用。
/// `prompts: auto` 受 bypass 閘門約束（FR-173-05(b)），同時要求 BypassPermissions 時只報 mode。
pub fn gate_warnings(
    mode: PermissionMode,
    prompts: PermissionPrompts,
    bypass_gate: &GateState,
    auto_gate: &GateState,
) -> Vec<String> {
    let line = |g: &GateState, default_key: &str, requested: &str| {
        format!(
            "permission-mode-gate key={} source={} requested={requested} fallback=Manual",
            g.key.as_deref().unwrap_or(default_key),
            g.source.as_deref().unwrap_or("unknown"),
        )
    };
    let mut out = Vec::new();
    if bypass_gate.enabled {
        let requested = if mode == PermissionMode::BypassPermissions {
            Some("BypassPermissions")
        } else if prompts == PermissionPrompts::Auto {
            Some("prompts:auto")
        } else {
            None
        };
        out.extend(requested.map(|r| line(bypass_gate, "permissions.disableBypassPermissionsMode", r)));
    }
    if auto_gate.enabled && mode == PermissionMode::Auto {
        out.push(line(auto_gate, "disableAutoMode", "Auto"));
    }
    out
}

/// 將閘門評估結果寫入 settings，並將設定檔要求被擋下的 FR-173-09 警告加入 warnings
/// （由 `warning_lines()` 於啟動 stderr 輸出）。CLI 旗標的要求由 CLI 以 [`gate_warnings`] 補上。
pub fn apply_gates_to_settings(
    settings: &mut Settings,
    bypass_gate: GateState,
    auto_gate: GateState,
    warnings: &mut Vec<String>,
) {
    let p = &settings.permissions;
    warnings.extend(gate_warnings(p.mode, p.prompts, &bypass_gate, &auto_gate));
    settings.disable_bypass_gate = bypass_gate;
    settings.disable_auto_gate = auto_gate;
}
