//! 設定檔候選路徑與 `/permissions` 的規則檢視。

use dirs::home_dir;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use super::{layer_merge, resolve_managed_settings, Settings};
use crate::permission_rules::{writable_settings_path, InspectedRule, PermissionInspection, RuleList};

/// `~/.claude/settings.json|yaml|yml` 是否為「使用者層後備」（相對於專案層 `./.claude/...`）。
pub(crate) fn is_user_claude_settings(path: &Path) -> bool {
    home_dir()
        .map(|home| {
            let base = home.join(".claude");
            ["settings.json", "settings.yaml", "settings.yml"]
                .iter()
                .any(|f| path == base.join(f))
        })
        .unwrap_or(false)
}

/// 非 managed 設定檔候選（高→低優先序：custom → local → project → user），附 layer 標籤。
/// user 層新增 `~/.ommd/settings.json`（優先）；`~/.claude/settings.json` 降為後備。
pub fn candidate_settings_paths() -> Vec<(String, PathBuf)> {
    let custom = crate::env::lookup_env("OMMD_SETTINGS_FILE").map(PathBuf::from);
    candidate_paths(custom, crate::env::lookup_env("OMMD_SETTING_SOURCES").as_deref())
}

/// 同 [`candidate_settings_paths`]，但由參數指定 `--settings` 檔與 `--setting-sources`。
pub(crate) fn candidate_paths(custom: Option<PathBuf>, sources: Option<&str>) -> Vec<(String, PathBuf)> {
    let mut out = Vec::new();
    // Custom settings file always has highest priority
    if let Some(file) = custom {
        out.push(("custom".to_string(), file));
    }
    // REQ-050 FR-050-06：受限模式只讀 `--settings`（managed 另外載入）；`--setting-sources` 不能加回。
    if crate::restricted::active() {
        return out;
    }
    // Parse setting sources filter
    let allowed_sources = if let Some(sources) = sources {
        sources
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect::<HashSet<String>>()
    } else {
        // Default: all sources allowed
        HashSet::from(["user".to_string(), "project".to_string(), "local".to_string()])
    };
    if allowed_sources.contains("local") {
        out.push(("local".to_string(), PathBuf::from(".claude/settings.local.json")));
    }
    if allowed_sources.contains("project") {
        for f in ["ommd.json", "ommd.yaml", "ommd.yml"] {
            out.push(("project".to_string(), PathBuf::from(f)));
        }
        for f in [".claude/settings.json", ".claude/settings.yaml", ".claude/settings.yml"] {
            out.push(("project".to_string(), PathBuf::from(f)));
        }
    }
    // User sources
    if allowed_sources.contains("user") {
        if let Some(home) = home_dir() {
            for f in ["settings.json", "settings.yaml", "settings.yml"] {
                out.push(("user".to_string(), home.join(".ommd").join(f)));
            }
            for f in ["settings.json", "settings.yaml", "settings.yml"] {
                out.push(("user".to_string(), home.join(".claude").join(f)));
            }
        }
    }
    out
}

/// 檢視所有來源的權限規則（供 `/permissions` 顯示）。
/// 直接讀磁碟，因此反映的是「下次啟動會看到的狀態」。
/// 有效規則照常列出；無效規則標示「將被略過」與原因。
pub fn inspect_permission_rules() -> PermissionInspection {
    let mut rules: Vec<InspectedRule> = Vec::new();
    let mut warnings = Vec::new();

    // managed
    if let Some((layer, path)) = resolve_managed_settings() {
        match layer_merge::read_managed(&path, false, &mut Vec::new()) {
            Ok(parsed) => {
                for f in &parsed.failures {
                    warnings.push(format!("managed settings 區段無法解析：{}：{}", path.display(), f));
                }
                push_inspected(&mut rules, &parsed.settings, &layer, &path);
            }
            Err(e) => warnings.push(format!(
                "managed settings 無法載入：{}：{e:#}",
                path.display()
            )),
        }
    }
    // 非 managed 層：逐層列出（D-096：各層深合併，規則跨層串接）
    let cwd = std::env::current_dir().unwrap_or_default();
    for (layer, path) in super::local_main::with_main_local(candidate_settings_paths(), &cwd) {
        if !crate::link_registry::exists(&path) {
            continue;
        }
        if is_user_claude_settings(&path) {
            crate::env::warn_claude_settings_once();
        }
        let parsed = if super::local_main::is_main_local(&layer, &path, &cwd) {
            super::local_main::parse(&path)
        } else {
            Settings::from_file(&path)
        };
        match parsed {
            Ok(parsed) => {
                for f in &parsed.failures {
                    warnings.push(format!("settings 區段無法解析：{}：{}", layer_merge::shown_path(&path), f));
                }
                push_inspected(&mut rules, &parsed.settings, &layer, &path);
            }
            Err(e) => warnings.push(format!(
                "settings 檔無法解析：{}：{e:#}",
                path.display()
            )),
        }
    }

    PermissionInspection {
        rules,
        warnings,
        writable_target: writable_settings_path(),
    }
}

fn push_inspected(
    out: &mut Vec<InspectedRule>,
    settings: &Settings,
    layer: &str,
    path: &Path,
) {
    let source = path.display().to_string();
    for (list, rules) in [
        (RuleList::Allow, &settings.permissions.allow),
        (RuleList::Ask, &settings.permissions.ask),
        (RuleList::Deny, &settings.permissions.deny),
    ] {
        for rule in rules {
            out.push(InspectedRule {
                rule: rule.clone(),
                list,
                layer: layer.to_string(),
                source: source.clone(),
                error: layer_merge::project_allow::inspect_error(rule, list, layer, path),
            });
        }
    }
}
