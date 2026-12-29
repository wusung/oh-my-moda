//! FR-073-09（SA-317）：managed 的 `sandbox` 逐鍵合併，以及專案層放寬的鎖定。
//!
//! - [`overlay`]：managed 只覆寫它「寫出」的單一值鍵（依原始鍵存在與否，見 `LayerKeys`）；
//!   清單鍵各層聯集去重，managed 的空陣列不清除下層。
//! - [`lock_active`] 與 [`strip_locked_project`]：鎖定成立時，合併前就移除專案層的放寬項目。
//!   必須在仍知道每個項目來自哪一層時進行，故在 `merge_candidates` 逐層處理。
//!
//! `pub(super)` 的 `union_into` 亦供 D-241 沿用（見 `disallowed.rs`）。
use super::super::broken_files::{read_layer_file, LayerFile};
use super::super::sandbox::normalize_keys;
use super::super::sandbox::{CredentialsPreset, SandboxTrusted};
use super::super::{Settings, SandboxSettings};
use super::{disallowed::union_into, LayerKeys};
use serde_json::{Map, Value};
use std::path::PathBuf;

/// managed 逐鍵覆寫 file 層的 `sandbox`。`keys` 為 managed 原始設定的鍵集合。
pub(super) fn overlay(base: &mut SandboxSettings, managed: &SandboxSettings, keys: &LayerKeys) {
    if keys.has("sandbox.enabled") {
        base.enabled = managed.enabled;
    }
    if keys.has("sandbox.failIfUnavailable") {
        base.fail_if_unavailable = managed.fail_if_unavailable;
    }
    if keys.has("sandbox.allowUnsandboxedCommands") {
        base.allow_unsandboxed_commands = managed.allow_unsandboxed_commands;
    }
    if keys.has("sandbox.network.proxy") {
        base.network.proxy = managed.network.proxy.clone();
    }
    union_into(&mut base.excluded_commands, &managed.excluded_commands);
    union_into(&mut base.filesystem.allow_write, &managed.filesystem.allow_write);
    union_into(&mut base.filesystem.deny_write, &managed.filesystem.deny_write);
    union_into(&mut base.filesystem.deny_read, &managed.filesystem.deny_read);
    union_into(&mut base.network.allowed_domains, &managed.network.allowed_domains);
    union_into(&mut base.network.denied_domains, &managed.network.denied_domains);
    if keys.has("sandbox.network.allowAllUnixSockets") {
        base.network.allow_all_unix_sockets = managed.network.allow_all_unix_sockets;
    }
    union_into(&mut base.certificate_masking.paths, &managed.certificate_masking.paths);
    union_into(&mut base.filesystem.allow_read, &managed.filesystem.allow_read);
    // SA-340：managed 的信任清單與 preset（managed 寫了才覆寫，與 base 的 preset 同步）。
    union_into(&mut base.trusted.allow_read, &managed.filesystem.allow_read);
    union_into(&mut base.trusted.allow_write, &managed.filesystem.allow_write);
    if keys.has("sandbox.credentials.preset") {
        base.credentials.preset = managed.credentials.preset;
        base.trusted.preset = managed.credentials.preset;
    }
}

/// 收集可信任來源（使用者層、`--settings`）的 `allowRead`、`allowWrite` 與 `credentials.preset`（SA-340）。
/// 專案層不收集。`obj` 須已 [`normalize_keys`]。
pub(super) fn collect_trusted(trusted: &mut SandboxTrusted, is_project: bool, obj: &Map<String, Value>) {
    let Some(Value::Object(sb)) = obj.get("sandbox").filter(|_| !is_project) else { return };
    let strings = |v: Option<&Value>| -> Vec<String> {
        v.and_then(Value::as_array).into_iter().flatten().filter_map(|s| s.as_str().map(String::from)).collect()
    };
    if let Some(Value::Object(fs)) = sb.get("filesystem") {
        union_into(&mut trusted.allow_read, &strings(fs.get("allowRead")));
        union_into(&mut trusted.allow_write, &strings(fs.get("allowWrite")));
    }
    if let Some(Value::Object(cr)) = sb.get("credentials") {
        if let Some(v) = cr.get("preset").filter(|v| !v.is_null()) {
            trusted.preset = Some(CredentialsPreset::from_value(v)); // 高層覆寫低層，與單一值合併一致
        }
    }
}

/// managed 層自己的信任清單（SA-340）：managed 寫了 `preset` 才採用，清單直接取其值。
pub(super) fn managed_trusted(sb: &SandboxSettings, keys: &LayerKeys) -> SandboxTrusted {
    SandboxTrusted {
        allow_read: sb.filesystem.allow_read.clone(),
        allow_write: sb.filesystem.allow_write.clone(),
        preset: keys.has("sandbox.credentials.preset").then(|| sb.credentials.preset).flatten(),
        ..SandboxTrusted::default() // SA-336 的允許清單旗標由 merge_candidates 的 allowlist_flags 決定
    }
}

/// 專案層的 `credentials.preset` 一律忽略（FR-073-18）。`obj` 須已 [`normalize_keys`]。
pub(super) fn strip_project_preset(obj: &mut Map<String, Value>, is_project: bool) {
    if !is_project {
        return;
    }
    if let Some(Value::Object(sb)) = obj.get_mut("sandbox") {
        if let Some(Value::Object(cr)) = sb.get_mut("credentials") {
            cr.remove("preset");
        }
    }
}

/// 專案層在合併前的沙箱處理，順序固定：鎖定時移除放寬項目（FR-073-09，此時仍知道來源層）、
/// 移除不得作用的允許清單（SA-336）、移除專案層的 `credentials.preset`（SA-340）。`obj` 須已 [`normalize_keys`]。
pub(super) fn strip_project_sandbox(obj: &mut Map<String, Value>, is_project: bool, locked: bool, allowlist: (bool, bool)) {
    if locked && is_project {
        strip_locked_project(obj);
    }
    strip_policy_allowlist(obj, is_project, allowlist);
    strip_project_preset(obj, is_project);
}

/// 允許清單的生效旗標（SA-336，FR-073-03）：`(strictAllowlist, allowManagedDomainsOnly)`。
/// `strictAllowlist` 只採用 managed、使用者層與 `--settings`（任一為 true 即生效）；
/// `allowManagedDomainsOnly` 只採用 managed。專案層的同名鍵不進入。`candidates` 為高→低。
pub(super) fn allowlist_flags(managed: Option<&Settings>, candidates: &[(String, PathBuf)]) -> (bool, bool) {
    let managed_only = managed.is_some_and(|m| m.sandbox.network.allow_managed_domains_only);
    let mut strict = managed.is_some_and(|m| m.sandbox.network.strict_allow_list);
    for (layer, path) in candidates {
        if layer != "user" && layer != "custom" {
            continue;
        }
        if let LayerFile::Object(obj) = read_layer_file(layer, path) {
            let parsed = Settings::from_obj(normalize_keys(obj), path).settings;
            strict |= parsed.sandbox.network.strict_allow_list;
        }
    }
    (strict, managed_only)
}

/// 生效的允許清單旗標下，移除不得作用的 `network.allowedDomains`（SA-336，FR-073-03）。
/// `allowManagedDomainsOnly` 生效時移除所有非 managed 層的項目；`strictAllowlist` 生效時只移除專案層的項目。
/// managed 的項目由 [`overlay`] 合併，不經過這裡。`obj` 須已 [`normalize_keys`]。
pub(super) fn strip_policy_allowlist(obj: &mut Map<String, Value>, is_project: bool, flags: (bool, bool)) {
    let (strict, managed_only) = flags;
    if !(managed_only || (strict && is_project)) {
        return;
    }
    if let Some(Value::Object(sb)) = obj.get_mut("sandbox") {
        if let Some(Value::Object(net)) = sb.get_mut("network") {
            net.remove("allowedDomains");
        }
    }
}

/// 鎖定條件（FR-073-09）：有效的 `sandbox.enabled` 為 true，且 managed 或 `--settings`（custom）
/// 明確寫出 `allowUnsandboxedCommands: false`。優先序 managed > custom > user；
/// 只寫在使用者設定檔的 `false` 不構成鎖定。`candidates` 為高→低（同 `candidate_settings_paths`）。
pub(super) fn lock_active(managed: Option<&Settings>, candidates: &[(String, PathBuf)]) -> bool {
    // (是否為使用者層, 設定)，依優先序高→低。
    let mut tiers: Vec<(bool, Settings)> = managed.map(|m| (false, m.clone())).into_iter().collect();
    for (layer, path) in candidates {
        let user = layer == "user";
        if !user && layer != "custom" {
            continue;
        }
        if let LayerFile::Object(obj) = read_layer_file(layer, path) {
            tiers.push((user, Settings::from_obj(normalize_keys(obj), path).settings));
        }
    }
    let enabled = tiers
        .iter()
        .find(|(_, s)| s.layer_keys.has("sandbox.enabled"))
        .is_some_and(|(_, s)| s.sandbox.enabled);
    let admin_disallows_unsandboxed = matches!(
        tiers.iter().find(|(_, s)| s.layer_keys.has("sandbox.allowUnsandboxedCommands")),
        Some((false, s)) if !s.sandbox.allow_unsandboxed_commands
    );
    enabled && admin_disallows_unsandboxed
}

/// 鎖定時移除專案層的放寬項目（FR-073-09）。`obj` 須已 [`normalize_keys`]。
/// 專案層的 `denyRead`、`denyWrite` 不移除；`failIfUnavailable` 只移除 `false`。
pub(super) fn strip_locked_project(obj: &mut Map<String, Value>) {
    if let Some(Value::Object(sb)) = obj.get_mut("sandbox") {
        sb.remove("enabled");
        if sb.get("failIfUnavailable") == Some(&Value::Bool(false)) {
            sb.remove("failIfUnavailable");
        }
        sb.remove("excludedCommands");
        if let Some(Value::Object(fs)) = sb.get_mut("filesystem") {
            fs.remove("allowWrite");
            fs.remove("allowRead"); // SA-340：鎖定時專案層不得重新開放憑證位置
        }
        if let Some(Value::Object(net)) = sb.get_mut("network") {
            for key in ["allowedDomains", "proxy"] {
                net.remove(key);
            }
            if net.get("allowAllUnixSockets") == Some(&Value::Bool(true)) {
                net.remove("allowAllUnixSockets");
            }
        }
    }
    if let Some(Value::Object(perms)) = obj.get_mut("permissions") {
        if let Some(Value::Array(allow)) = perms.get_mut("allow") {
            allow.retain(|rule| !rule.as_str().is_some_and(is_sandbox_network_rule));
        }
    }
}

/// 使用者層或 `--settings`（custom）明確寫出 `allowUnsandboxedCommands: false` 時，回傳 true：
/// 專案層的 `allowUnsandboxedCommands: true` 不得作為放寬，應由呼叫處在合併前移除。
/// 只看最高層寫出的 user/custom 層；managed 照既有 `overlay` 以 managed 為準，
/// 不在此函式判斷（見 `lock_active` 與 `overlay`）。`candidates` 為高→低順序。
pub(super) fn admin_disallows_unsandboxed(candidates: &[(String, PathBuf)]) -> bool {
    for (layer, path) in candidates {
        if layer != "user" && layer != "custom" {
            continue;
        }
        if let LayerFile::Object(obj) = read_layer_file(layer, path) {
            let parsed = Settings::from_obj(normalize_keys(obj), path);
            if parsed.settings.layer_keys.has("sandbox.allowUnsandboxedCommands") {
                return !parsed.settings.sandbox.allow_unsandboxed_commands;
            }
        }
    }
    false
}

/// 使用者層或 `--settings`（custom）明確寫出 `allowUnsandboxedCommands: false` 時，
/// 專案層的 `allowUnsandboxedCommands: true` 不得作為放寬，合併前移除之。
/// `obj` 須已 [`normalize_keys`]。
pub(super) fn strip_project_unsandboxed(obj: &mut Map<String, Value>, is_project: bool, admin_disallows: bool) {
    if !is_project || !admin_disallows {
        return;
    }
    if let Some(Value::Object(sb)) = obj.get_mut("sandbox") {
        if sb.get("allowUnsandboxedCommands") == Some(&Value::Bool(true)) {
            sb.remove("allowUnsandboxedCommands");
        }
    }
}

/// `SandboxNetworkAccess(…)` 與 `WebFetch(domain:…)` allow 規則會改變沙箱網域清單（FR-073-03）。
fn is_sandbox_network_rule(rule: &str) -> bool {
    rule.starts_with("SandboxNetworkAccess(") || rule.starts_with("WebFetch(domain:")
}

#[cfg(test)]
mod tests;
