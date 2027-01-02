//! 單一 settings 檔的分段解析（FR-153-12/13/15）。

use anyhow::Result;
use serde::Deserialize;
use std::path::Path;
use super::policy_layers::take_policy_keys;
use super::{
    hook_on_failure, hook_policy, layer_merge, parse_fallback_value, provider, sandbox, skill_shell, skills, statusline,
    worktree, BashOutputMaxChars, CheckpointSettings, ContextSettings, FallbackParse, HooksSettings, HttpHookLimits,
    KeybindingsSettings, ModelSettings, PermissionsSettings, PluginRedirectsSettings, ProvidersSettings, Settings, SkillListingSettings,
    SkillsSettings, VimSettings, WorktreeSettings,
};

pub(super) fn deserialize_tools<'de, D>(deserializer: D) -> Result<Option<Vec<String>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    // 工具清單：字串（逗號／空白分隔）或字串陣列。
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum ToolsValue {
        String(String),
        Seq(Vec<String>),
    }
    match ToolsValue::deserialize(deserializer)? {
        // REQ-013：括號內不切（`"Bash(git *) Edit"` → 兩項）。
        ToolsValue::String(s) => Ok(Some(crate::tool_rules::split_tool_list(&s))),
        ToolsValue::Seq(seq) => Ok(Some(seq)),
    }
}

/// settings 檔案的分段解析結果：每個 section 獨立解析（FR-153-13）。
/// `failures` 記錄各 section 的失敗原因（已去除可能夾帶的檔案內容）；
/// `fail_closed` 為 true 代表 permissions 或 sandbox section 解析失敗。
#[derive(Debug)]
pub struct ParsedSettings {
    pub settings: Settings,
    /// "section：reason" 清單；空 = 全部成功。
    pub failures: Vec<String>,
    /// permissions 或 sandbox section 解析失敗（或整檔無法解析）。
    pub fail_closed: bool,
    /// `fallbackModel` 頂層鍵的解析結果（REQ-174）。
    pub fallback: FallbackParse,
    /// `providers` 區段的逐層解析警告（僅供呼叫者決定是否顯示，不傳給 `strip_failed`）。
    pub notices: Vec<String>,
}

/// 解析單一層 settings 的 `tools` 原始值（`None` = 該鍵缺席）。
/// 可以是字串（以逗號或空白分隔）或字串陣列。
fn parse_tools_value(value: Option<&serde_json::Value>) -> Option<Vec<String>> {
    value.and_then(|v| {
        if v.is_string() {
            let s = v.as_str().unwrap();
            // Split by comma or whitespace, trim, drop empty
            let mut vec = Vec::new();
            for part in s.split(|c: char| c == ',' || c.is_whitespace()) {
                let part = part.trim();
                if !part.is_empty() {
                    vec.push(part.to_string());
                }
            }
            Some(vec)
        } else if v.is_array() {
            let mut vec = Vec::new();
            if let Some(arr) = v.as_array() {
                for item in arr {
                    if item.is_string() {
                        vec.push(item.as_str().unwrap().to_string());
                    }
                }
            }
            Some(vec)
        } else {
            None
        }
    })
}

/// 去除 serde 錯誤訊息中夾帶的引號字串內容，避免把 settings 內容（可能含敏感值）印到 stderr（NFR-153-06）。
pub(super) fn sanitize_parse_error(msg: &str) -> String {
    let mut out = String::with_capacity(msg.len());
    let mut in_quote = false;
    for c in msg.chars() {
        match c {
            '"' => {
                in_quote = !in_quote;
                out.push('"');
                if in_quote {
                    out.push('…');
                }
            }
            _ if in_quote => {} // 內容不輸出
            _ => out.push(c),
        }
    }
    out
}

/// REQ-338：顯示、複製、通知偏好設定鍵（頂層鍵；本輪僅讀取與驗證，不新增功能，值不生效）。
/// 型別錯誤由 `from_file` 鍵級降級處理（該鍵退回預設、不 fail-closed、不使整個 settings 檔失效）。
struct DisplayInteraction {
    auto_scroll_enabled: Option<bool>,
    wheel_scroll_acceleration_enabled: Option<bool>,
    syntax_highlighting_disabled: Option<bool>,
    max_prose_width: Option<u64>,
    emoji_completion_enabled: Option<bool>,
    terminal_progress_bar_enabled: Option<bool>,
    terminal_title_from_rename: Option<bool>,
    footer_links_regexes: Option<Vec<String>>,
    pr_status_footer_enabled: Option<bool>,
    away_summary_enabled: Option<bool>,
    copy_on_select: Option<bool>,
    copy_full_response: Option<bool>,
    diff_tool: Option<String>,
    external_editor_context: Option<bool>,
    spellcheck: Option<serde_json::Value>,
    show_notification_previews: Option<bool>,
    input_needed_notif_enabled: Option<bool>,
}

/// 讀取 REQ-338 的 17 個頂層偏好設定鍵；型別錯誤各自退回預設（None），不 fail-closed。
fn parse_display_interaction(obj: &serde_json::Map<String, serde_json::Value>) -> DisplayInteraction {
    DisplayInteraction {
        auto_scroll_enabled: obj.get("autoScrollEnabled").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default(),
        wheel_scroll_acceleration_enabled: obj.get("wheelScrollAccelerationEnabled").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default(),
        syntax_highlighting_disabled: obj.get("syntaxHighlightingDisabled").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default(),
        max_prose_width: obj.get("maxProseWidth").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default(),
        emoji_completion_enabled: obj.get("emojiCompletionEnabled").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default(),
        terminal_progress_bar_enabled: obj.get("terminalProgressBarEnabled").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default(),
        terminal_title_from_rename: obj.get("terminalTitleFromRename").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default(),
        footer_links_regexes: obj.get("footerLinksRegexes").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default(),
        pr_status_footer_enabled: obj.get("prStatusFooterEnabled").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default(),
        away_summary_enabled: obj.get("awaySummaryEnabled").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default(),
        copy_on_select: obj.get("copyOnSelect").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default(),
        copy_full_response: obj.get("copyFullResponse").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default(),
        diff_tool: obj.get("diffTool").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default(),
        external_editor_context: obj.get("externalEditorContext").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default(),
        spellcheck: obj.get("spellcheck").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default(),
        show_notification_previews: obj.get("showNotificationPreviews").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default(),
        input_needed_notif_enabled: obj.get("inputNeededNotifEnabled").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default(),
    }
}

impl Settings {
    /// 分段解析 settings 檔（FR-153-12/13/15）：各 section 獨立解析；permissions/sandbox 失敗 → `fail_closed`；整檔不可讀 → `Err`。
    pub(super) fn from_file<P: AsRef<Path>>(path: P) -> Result<ParsedSettings> {
        let path = path.as_ref();
        Ok(Self::from_obj(layer_merge::read_obj(path)?, path))
    }

    /// 分段解析已讀入的頂層物件（`path` 僅供 fail-closed 來源標示）。
    pub(super) fn from_obj(
        obj: serde_json::Map<String, serde_json::Value>,
        path: &Path,
    ) -> ParsedSettings {
        let mut obj = worktree::normalize_keys(sandbox::normalize_keys(crate::permission_mode::normalize_default_mode(obj))); // D-058：permissions.defaultMode；D-142：sandbox 鍵名；D-152：worktree.baseRef
        let mut failures = hook_on_failure::drop_invalid(&mut obj); // SA-311：須在解析各區段之前
        failures.extend(crate::permission_mode::invalid_value::reset(&mut obj)); // SA-307
        failures.extend(super::model_overrides::drop_invalid(&mut obj)); // SA-177：同上
        macro_rules! section {
            ($key:literal, $ty:ty) => {{
                match obj.get($key) {
                    None => <$ty>::default(),
                    Some(v) => match serde_json::from_value::<$ty>(v.clone()) {
                        Ok(s) => s,
                        Err(e) => {
                            failures.push(format!("{}：{}", $key, sanitize_parse_error(&e.to_string())));
                            <$ty>::default()
                        }
                    },
                }
            }};
        }
        let model = section!("model", ModelSettings);
        let permissions: PermissionsSettings = layer_merge::object_section(&obj, "permissions", &mut failures);
        let keybindings = section!("keybindings", KeybindingsSettings);
        let hooks = section!("hooks", HooksSettings);
        let skills = section!("skills", SkillsSettings);
        let skill_overrides = skills::parse_overrides(obj.get("skillOverrides"), &mut failures);
        let plugin_redirects = section!("pluginRedirects", PluginRedirectsSettings);
        let context = section!("context", ContextSettings);
        let worktree = section!("worktree", WorktreeSettings);
        let sandbox = sandbox::parse(&obj, &mut failures);
        let checkpoint = section!("checkpoint", CheckpointSettings);
        let auto_mode = crate::auto_mode::parse_section(obj.get("autoMode"), &mut failures);
        let output_style = section!("outputStyle", Option<String>);
        let vim = section!("vim", VimSettings);
        let model_policy_raw = take_policy_keys(&obj);
        let fallback = parse_fallback_value(obj.get("fallbackModel"));
        let fail_closed_source = hook_policy::fail_closed_source(&failures, path);
        let fail_closed = fail_closed_source.is_some();

        let provider::parse::ProviderLayerParse { providers, disabled: providers_disabled, notices } = provider::parse::parse_providers_section(obj.get("providers"));
        let display = parse_display_interaction(&obj);

        let settings = Settings {
            model,
            permissions,
            keybindings,
            hooks, hook_switches: hook_policy::HookSwitches::parse(&obj),
            skill_shell: skill_shell::parse(&obj),
            skills,
            skill_overrides,
            skill_listing: SkillListingSettings::parse(&obj, &mut failures), http_hooks: HttpHookLimits::parse(&obj, &mut failures),
            plugin_redirects,
            context,
            worktree,
            sandbox,
            checkpoint,
            auto_mode,
            output_style, bash_output_max_chars: section!("bashOutputMaxChars", Option<BashOutputMaxChars>),
            agent: section!("agent", Option<String>), // SA-035 / FR-035-05：設定鍵 `agent`（主會話代理）
            vim,
            statusline: section!("statusLine", statusline::StatusLineSettings), // REQ-076 / SA-096
            permissions_fail_closed: fail_closed,
            fail_closed_source,
            // REQ-173：頂層 `disableAutoMode`（GateValue 反序列化不會失敗：任何值皆歸類）
            disable_auto_mode: obj.get("disableAutoMode").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default(),
            model_policy_raw,
            model_overrides: section!("modelOverrides", std::collections::BTreeMap<String, String>),
            tools: parse_tools_value(obj.get("tools")),
            providers,
            providers_disabled,
            inference_idp_oidc: obj.get("inferenceIdpOidc").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default(),
            // REQ-338：顯示／複製／通知偏好設定鍵（本輪僅讀取與驗證，不新增功能；型別錯誤退回預設，不 fail-closed）。
            auto_scroll_enabled: display.auto_scroll_enabled,
            wheel_scroll_acceleration_enabled: display.wheel_scroll_acceleration_enabled,
            syntax_highlighting_disabled: display.syntax_highlighting_disabled,
            max_prose_width: display.max_prose_width,
            emoji_completion_enabled: display.emoji_completion_enabled,
            terminal_progress_bar_enabled: display.terminal_progress_bar_enabled,
            terminal_title_from_rename: display.terminal_title_from_rename,
            footer_links_regexes: display.footer_links_regexes,
            pr_status_footer_enabled: display.pr_status_footer_enabled,
            away_summary_enabled: display.away_summary_enabled,
            copy_on_select: display.copy_on_select,
            copy_full_response: display.copy_full_response,
            diff_tool: display.diff_tool,
            external_editor_context: display.external_editor_context,
            spellcheck: display.spellcheck,
            show_notification_previews: display.show_notification_previews,
            input_needed_notif_enabled: display.input_needed_notif_enabled,
            allowed_tools: crate::tool_rules::list_from_keys(&obj, &["allowedTools", "allowed_tools"]), // REQ-013
            disallowed_tools: crate::tool_rules::list_from_keys(&obj, &["disallowedTools", "disallowed_tools"]),
            layer_keys: layer_merge::LayerKeys::collect(&obj, &failures), // 須在所有 section! 之後
            // fallback_model 等 per-層欄位在 merge_and_validate 合併後填入；閘門狀態由 apply_gates_to_settings 填入
            ..Settings::default()
        };
        ParsedSettings { settings, failures, fail_closed, fallback, notices }
    }
}

#[cfg(test)]
mod tests;
