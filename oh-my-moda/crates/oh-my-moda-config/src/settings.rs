use anyhow::Result;
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
#[cfg(test)] use std::env; // settings/tests.rs 經 `use super::*` 使用
#[cfg(test)] use std::fs; // 同上
use std::path::PathBuf;
mod bash_output; pub(crate) mod broken_files;
mod context;
mod hook_command;
pub mod hook_events; pub mod hook_on_failure; pub mod hook_policy; mod hook_shape; pub mod hook_types; mod http_hook;
pub mod layer_merge;
mod model_overrides; // SA-177
mod model_access; // D-113：endpoint 與金鑰的單一取得函式
pub(crate) use model_access::key_policy;
pub use model_access::{AccessDenied, Endpoint, EndpointBlocked, EndpointSource, ModaKeyBlocked, ModelAccess};
pub(crate) mod provider; // REQ-323 第 1a 批：供應商定義與 `provider/model` 名稱解析
pub use provider::{API_CHAT_COMPLETIONS, API_RESPONSES, check_base_url, ProviderMaxTokensField, ProviderRef, ProviderSettings, ProvidersSettings, resolve_provider};
#[cfg(test)] mod managed_file_tests;
mod safe_mode;
pub mod keybindings;
pub mod sandbox;
mod skill_shell;
mod skills;
pub mod plugin_redirects;
pub mod checkpoint;
pub mod display_interaction; // REQ-338：顯示／複製／通知偏好設定鍵（讀取與驗證，不新增功能）
mod worktree;
pub mod vim;
pub mod statusline;
pub use crate::auto_mode::{AutoModeEntry, AutoModeRule, AutoModeSettings, CATEGORIES, default_auto_mode_settings};
pub use bash_output::BashOutputMaxChars; pub use context::ContextSettings;
pub use hook_command::{HookArgs, HookCommand, HookOnFailure, HookTimeout}; pub use http_hook::{HttpHookFields, HttpHookLimits};
pub use crate::settings::plugin_redirects::PluginRedirectsSettings;
pub use crate::settings::sandbox::SandboxSettings;
pub use skills::{listing_budget_from_env, SkillListingSettings, SkillOverride, SkillOverrides, SkillsSettings};
pub use crate::settings::vim::{EditorMode, VimSettings};
pub use crate::settings::checkpoint::CheckpointSettings;
pub use worktree::WorktreeSettings;
use crate::credentials::DEFAULT_PROVIDER;
use crate::model_policy::{DefaultResolution, ModelPolicy};
use crate::permission_gate;
mod fallback;
mod from_file;
mod hooks_settings;
mod inspect;
pub mod interrupt_matcher; pub mod tool_matcher;
mod keybindings_settings;
mod local_main;
mod merge;
mod model_settings;
mod permissions_settings;
mod policy_layers;
mod redacted;
mod report;
pub use fallback::{parse_fallback_model_flag, parse_fallback_value, FallbackParse};
pub use from_file::ParsedSettings;
use from_file::{deserialize_tools, sanitize_parse_error};
pub use hooks_settings::{HookMatcher, HooksSettings};
pub use inspect::inspect_permission_rules;
pub(crate) use inspect::{candidate_paths, is_user_claude_settings};
pub use inspect::candidate_settings_paths;
pub use keybindings_settings::KeybindingsSettings;
use merge::merge_and_validate;
pub use model_settings::{ModelSettings, DEFAULT_MODEL_ENDPOINT};
pub use permissions_settings::PermissionsSettings;
pub use policy_layers::PolicyRaw;
pub use report::{SettingsReport, SettingsSource};
/// Configuration settings for ommd
#[derive(Debug, Deserialize, Clone)]
pub struct Settings {
    /// Model configuration (string or object form; see `ModelSettings`' Deserialize impl)
    #[serde(default)]
    pub model: ModelSettings,
    /// Permissions configuration
    #[serde(default)]
    pub permissions: PermissionsSettings,
    /// Keybindings configuration
    #[serde(default)]
    pub keybindings: KeybindingsSettings,
    /// Hooks configuration
    #[serde(default)]
    pub hooks: HooksSettings,
    /// Skills configuration
    #[serde(default)]
    pub skills: SkillsSettings,
    /// `skillOverrides`：個別技能對模型的可見與可呼叫程度（REQ-291）。
    #[serde(default, rename = "skillOverrides")]
    pub skill_overrides: SkillOverrides,
    #[serde(skip)] pub hook_switches: hook_policy::HookSwitches, #[serde(skip)] pub hook_policy: hook_policy::HookPolicy, // D-177：單層的兩個鍵；合併後的結果
    /// `disableSkillShellExecution`：單一設定檔的值；各層判定的結果（SA-331）。
    #[serde(skip)] pub skill_shell: skill_shell::Switch, #[serde(skip)] pub skill_shell_disabled: bool,
    /// `--bare` 或 `OMMD_SIMPLE`/`CLAUDE_CODE_SIMPLE` 啟用的最小模式：不載入 CLAUDE.md／skills／命令／子代理、
    /// 不跑非 managed hooks、工具上限 Bash/Edit/Read、system prompt 精簡（REQ-021 / SA-021）。
    #[serde(skip)] pub bare: bool,
    #[serde(skip)] pub skill_listing: SkillListingSettings, #[serde(skip)] pub http_hooks: HttpHookLimits, // REQ-291：技能清單的長度上限；REQ-305：HTTP hook 白名單
    /// `pluginRedirects` 受管理設定：外掛 ID 到受管理市集副本的導向對應（REQ-267）。
    #[serde(default, rename = "pluginRedirects")]
    pub plugin_redirects: PluginRedirectsSettings,
    /// Context management configuration
    #[serde(default)]
    pub context: ContextSettings,
    /// Worktree configuration (REQ-189).
    #[serde(default)]
    pub worktree: WorktreeSettings,
    /// Sandbox configuration (FR-153-17/18 Phase 1：denyRead 軟檢查規格草案)
    #[serde(default)]
    pub sandbox: SandboxSettings,
    /// Vim editor mode configuration (REQ-077 / FR-077-01～06).
    #[serde(default)]
    pub vim: VimSettings,
    /// Checkpointing/rewind configuration (REQ-074 / FR-074-01～08).
    #[serde(default)]
    pub checkpoint: CheckpointSettings,
    /// Status line configuration (REQ-076 / FR-076-01；`settings.json` 的
    /// `statusLine` 區段；使用者層與專案層皆生效，未設定則停用）。
    #[serde(default, rename = "statusLine")]
    pub statusline: statusline::StatusLineSettings,
    /// settings（尤其 permissions 區段）解析失敗時為 true：權限相關呼叫一律拒絕
    /// （互動且 prompts==user 時退回逐次詢問）。不寫回磁碟。
    #[serde(skip)]
    pub permissions_fail_closed: bool,
    /// FR-073-09 的沙箱鎖定（managed 或 `--settings` 強制不允許未沙箱命令）。鎖定時不提供「不再詢問」中會被移除的選項（SA-355 c-2a）。
    #[serde(skip)]
    pub sandbox_locked: bool,
    /// 觸發 fail-closed 的來源檔案（僅路徑，不含內容）。
    #[serde(skip)]
    pub fail_closed_source: Option<String>,
    #[serde(default)]
    #[serde(rename = "disableAutoMode")]
    pub disable_auto_mode: permission_gate::GateValue,
    /// REQ-175：政策鍵的 per-layer 原始值（由 `from_file` 填入；serde 不處理）。
    #[serde(skip)]
    pub model_policy_raw: PolicyRaw,
    /// D-100：該層原始 JSON 有設定的鍵（由 `from_obj` 填入；managed 逐鍵優先的判斷依據）。
    #[serde(skip)]
    pub layer_keys: layer_merge::LayerKeys,
    /// D-113：endpoint 與金鑰各自的來源（內部欄位，不參與序列化）。
    #[serde(skip)]
    pub model_origins: layer_merge::ModelOrigins,
    /// REQ-175：合併後的有效 policy（由 `merge_and_validate` 填入）。
    #[serde(skip)]
    pub model_policy: ModelPolicy,
    /// 解析後的 `fallbackModel` 鏈（REQ-174）。`None`＝未設／全無效；元素已去重、上限 3、
    /// `"default"` 已依 `model_name()` 展開。不寫回磁碟。
    #[serde(skip)]
    pub fallback_model: Option<Vec<String>>,
    /// 模型名稱 → 送往端點的 ID（REQ-177）；查詢用 [`Settings::wire_model`].
    #[serde(default, rename = "modelOverrides")]
    pub model_overrides: std::collections::BTreeMap<String, String>,
    /// Built-in tools to make available (from `--tools` CLI or settings.tools).
    /// None means the built-in default set (`Agent::new`); `default` alone is normalized to None.
    /// Some(Vec) means exactly those names (unknown names ignored; REQ-016 FR-016-03).
    #[serde(default, deserialize_with = "deserialize_tools")]
    pub tools: Option<Vec<String>>,
    /// SA-017／REQ-050 FR-050-02：啟動時由 CLI 決定、`Agent::new` 登記後移除的內建工具（canonical 名稱）。
    /// 只由 `--restricted`（或其環境變數）設定，設定檔不能寫入。
    #[serde(skip)]
    pub tool_removals: Vec<String>,
    /// Allowed tools list (from `--allowed-tools` CLI).
    /// None means no allowlist restriction (all tools allowed unless denied).
    /// Some(Vec) means only these tools are allowed (after applying denylist).
    #[serde(default, alias = "allowedTools", deserialize_with = "deserialize_tools")]
    pub allowed_tools: Option<Vec<String>>,
    /// Disallowed tools list (from `--disallowed-tools` CLI).
    /// None means no denylist restriction.
    /// Some(Vec) means these tools are disallowed.
    #[serde(default, alias = "disallowedTools", deserialize_with = "deserialize_tools")]
    pub disallowed_tools: Option<Vec<String>>,
    /// Selected output style (REQ-075). `None` means Default. Written to
    /// `.claude/settings.local.json` by `/output-style`.
    #[serde(default, rename = "outputStyle")]
    pub output_style: Option<String>,
    /// 專案預設的主會話代理（`agent` 設定鍵）；`--agent` CLI 旗標優先（FR-035-05、REQ-035）。
    #[serde(default)]
    pub agent: Option<String>,
    #[serde(default, rename = "autoMode")] pub auto_mode: AutoModeSettings,
    #[serde(default, rename = "bashOutputMaxChars")] pub bash_output_max_chars: Option<BashOutputMaxChars>, // SA-314
    #[serde(skip)]
    pub disable_bypass_gate: permission_gate::GateState,
    #[serde(skip)]
    pub disable_auto_gate: permission_gate::GateState,
    #[serde(default)] pub providers: ProvidersSettings, // REQ-221 FR-221-08 `providers.<id>.apiKey`
    /// 因定義無效而停用的供應商：id → 停用原因。停用的 id 仍算已定義，
    /// 選用時報錯並列出原因，不退回 `moda`（FR-323-06）。
    #[serde(skip)] pub providers_disabled: BTreeMap<String, String>,
    /// REQ-252 FR-252-01：IdP OIDC 識別碼（`inferenceIdpOidc`）；僅 managed settings 生效。
    #[serde(default, rename = "inferenceIdpOidc")]
    pub inference_idp_oidc: Option<String>,
    /// REQ-338：顯示、複製、通知偏好設定鍵（頂層鍵；本輪僅讀取與驗證，不新增功能，值不生效）。
    /// 型別錯誤由 `from_file` 鍵級降級處理（退回預設、不 fail-closed）。
    #[serde(default, rename = "autoScrollEnabled")]
    pub auto_scroll_enabled: Option<bool>,
    #[serde(default, rename = "wheelScrollAccelerationEnabled")]
    pub wheel_scroll_acceleration_enabled: Option<bool>,
    #[serde(default, rename = "syntaxHighlightingDisabled")]
    pub syntax_highlighting_disabled: Option<bool>,
    #[serde(default, rename = "maxProseWidth")]
    pub max_prose_width: Option<u64>,
    #[serde(default, rename = "emojiCompletionEnabled")]
    pub emoji_completion_enabled: Option<bool>,
    #[serde(default, rename = "terminalProgressBarEnabled")]
    pub terminal_progress_bar_enabled: Option<bool>,
    #[serde(default, rename = "terminalTitleFromRename")]
    pub terminal_title_from_rename: Option<bool>,
    #[serde(default, rename = "footerLinksRegexes")]
    pub footer_links_regexes: Option<Vec<String>>,
    #[serde(default, rename = "prStatusFooterEnabled")]
    pub pr_status_footer_enabled: Option<bool>,
    #[serde(default, rename = "awaySummaryEnabled")]
    pub away_summary_enabled: Option<bool>,
    #[serde(default, rename = "copyOnSelect")]
    pub copy_on_select: Option<bool>,
    #[serde(default, rename = "copyFullResponse")]
    pub copy_full_response: Option<bool>,
    #[serde(default, rename = "diffTool")]
    pub diff_tool: Option<String>,
    #[serde(default, rename = "externalEditorContext")]
    pub external_editor_context: Option<bool>,
    #[serde(default, rename = "spellcheck")]
    pub spellcheck: Option<serde_json::Value>,
    #[serde(default, rename = "showNotificationPreviews")]
    pub show_notification_previews: Option<bool>,
    #[serde(default, rename = "inputNeededNotifEnabled")]
    pub input_needed_notif_enabled: Option<bool>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            model: ModelSettings::default(),
            permissions: PermissionsSettings::default(),
            keybindings: KeybindingsSettings::default(),
            hooks: HooksSettings::default(), hook_switches: Default::default(), hook_policy: Default::default(), bare: false,
            skill_shell: None, skill_shell_disabled: false,
            skills: SkillsSettings::default(),
            skill_overrides: SkillOverrides::new(),
            skill_listing: SkillListingSettings::default(), http_hooks: HttpHookLimits::default(),
            plugin_redirects: PluginRedirectsSettings::default(),
            context: ContextSettings::default(),
            worktree: WorktreeSettings::default(),
            sandbox: SandboxSettings::default(),
            vim: VimSettings::default(),
            checkpoint: CheckpointSettings::default(),
            statusline: statusline::StatusLineSettings::default(),
            permissions_fail_closed: false,
            sandbox_locked: false,
                fail_closed_source: None,
                disable_auto_mode: permission_gate::GateValue::default(),
                model_policy_raw: PolicyRaw::default(),
                layer_keys: Default::default(),
                model_origins: Default::default(),
                model_policy: ModelPolicy::default(),
                fallback_model: None,
                model_overrides: Default::default(),
                tools: None,
                tool_removals: Vec::new(),
                allowed_tools: None,
                disallowed_tools: None,
                auto_mode: AutoModeSettings::default(),
                output_style: None, bash_output_max_chars: None,
                agent: None,
                disable_bypass_gate: permission_gate::GateState::default(),
                disable_auto_gate: permission_gate::GateState::default(),
                providers: Default::default(),
                providers_disabled: Default::default(),
                inference_idp_oidc: None,
                auto_scroll_enabled: None,
                wheel_scroll_acceleration_enabled: None,
                syntax_highlighting_disabled: None,
                max_prose_width: None,
                emoji_completion_enabled: None,
                terminal_progress_bar_enabled: None,
                terminal_title_from_rename: None,
                footer_links_regexes: None,
                pr_status_footer_enabled: None,
                away_summary_enabled: None,
                copy_on_select: None,
                copy_full_response: None,
                diff_tool: None,
                external_editor_context: None,
                spellcheck: None,
                show_notification_previews: None,
                input_needed_notif_enabled: None,
        }
    }
}
mod default_model; // D-064：Default 模型來源（不再寫死 "moda"）
pub use default_model::resolve_model;
pub use crate::permission_mode::PermissionMode;
pub use crate::permission_prompts::PermissionPrompts;

impl Settings {
    /// Load settings, honoring safe mode.
    /// Safe mode reads the same layers and only drops customizations (see [`safe_mode`]);
    /// managed policy, permission rules and general settings still apply (REQ-051, D-174).
    /// Outside safe mode this is identical to [`Settings::load`].
    pub fn load_with_safe_mode(safe_mode: bool) -> Result<Self> {
        Ok(Self::load_with_report(safe_mode).settings)
    }

    /// Load settings from the standard locations.
    ///
    /// Same resolution as [`Settings::load_with_report`], discarding the
    /// permission-rule report. Prefer `load_with_report` when startup
    /// warnings are needed (the CLI uses it to emit them).
    pub fn load() -> Result<Self> {
        Ok(Self::load_with_report(false).settings)
    }

    /// Load settings and report invalid permission rules (SA-125 / REQ-116).
    /// D-096：非 managed 層逐鍵深合併（低→高）：~/.claude → ~/.ommd → ./.claude/settings.* → ./ommd.*
    /// → ./.claude/settings.local.json → $OMMD_SETTINGS_FILE（見 [`layer_merge`]）；managed 最高。
    /// Invalid rules are dropped from `permissions.allow`/`deny` and reported via [`SettingsReport::issues`] (FR-116-04/05/06).
    pub fn load_with_report(safe_mode: bool) -> SettingsReport {
        Self::load_layers(resolve_managed_settings(), safe_mode, false)
    }

    /// 如 `load_with_report`，但 `bare` 為 true 時非 managed 層的 hooks 全部不執行（FR-021-02）。
    pub fn load_with_report_bare(safe_mode: bool, bare: bool) -> SettingsReport {
        Self::load_layers(resolve_managed_settings(), safe_mode, bare)
    }

    /// 載入流程本體；managed 檔由參數傳入，測試可注入系統檔路徑。
    /// `bare` 為 true 時（`--bare` 或 `OMMD_SIMPLE`/`CLAUDE_CODE_SIMPLE`），非 managed 層的 hooks 全部不執行（FR-021-02）。
    fn load_layers(managed_file: Option<(String, PathBuf)>, safe_mode: bool, bare: bool) -> SettingsReport {
        let mut warnings = Vec::new();
        let (mut sources, mut hook_layers) = (Vec::<SettingsSource>::new(), hook_policy::HookLayers::default());
        let mut fail_closed = false;
        let mut fail_closed_source: Option<String> = None;
        let note_failure = |label: &str, source: &str, warnings: &mut Vec<String>| {
            warnings.push(format!(
                "{label}（fail-closed）：{source}；settings 權限規則可能包含未知的 deny，權限相關呼叫將被拒絕"
            ));
        };
        // 1. Managed settings (read-only layer, managed precedence for rules).
        let mut managed: Option<(String, PathBuf, Settings, FallbackParse)> = None;
        if let Some((layer, path)) = managed_file {
            match layer_merge::read_managed(&path, safe_mode, &mut warnings) {
                Ok(parsed) => {
                    for f in &parsed.failures {
                        warnings.push(format!(
                            "managed settings 區段無法解析（fail-closed: {}）：{}：{}",
                            if parsed.fail_closed { "是" } else { "否" },
                            path.display(),
                            f
                        ));
                    }
                    if parsed.fail_closed {
                        fail_closed = true;
                        fail_closed_source = Some(path.display().to_string());
                    }
                    sources.push(SettingsSource { layer: layer.clone(), path: path.clone() });
                    hook_layers.add(&layer, &path, &parsed.settings);
                    warnings.extend(parsed.notices.iter().map(|n| format!("{}：{}", path.display(), n)));
                    managed = Some((layer, path, parsed.settings, parsed.fallback));
                }
                Err(e) => {
                    fail_closed = true;
                    fail_closed_source = Some(path.display().to_string());
                    note_failure(
                        "managed settings 無法載入",
                        &format!("{}：{e:#}", path.display()),
                        &mut warnings,
                    );
                }
            }
        }

        // 2-5. 非 managed 層逐鍵深合併（D-096）。
        let (mut file_layer, file_fail, file_layers) = layer_merge::load_file_layers(safe_mode, managed.as_ref().map(|m| &m.2), &mut warnings, &mut sources, &mut hook_layers);
        if let Some(src) = file_fail {
            fail_closed = true;
            fail_closed_source.get_or_insert(src);
        }
        let (bypass_gate, auto_gate) = permission_gate::eval_gates(&managed, &file_layers, &mut warnings); // REQ-173：merge 取走各層前評估
        let skill_shell_disabled = hook_layers.skill_shell_disabled(&mut warnings);
        let hook_policy = hook_layers.apply(&mut managed, &mut file_layer, &mut warnings, bare); // D-177：合併前套用
        let rule_sources = crate::path_rules::RuleSources::from_layers(managed.iter().chain(&file_layers).map(|(l, p, s, _)| (l.as_str(), p.as_path(), s))); // SA-322
        let (mut settings, issues, policy_warnings) = merge_and_validate(managed, file_layer); // 彙總 fallback（前）與 policy（後）警告
        settings.permissions.sources = rule_sources;
        (settings.permissions_fail_closed, settings.hook_policy) = (fail_closed, hook_policy);
        settings.skill_shell_disabled = skill_shell_disabled;
        settings.fail_closed_source = fail_closed_source;
        settings.bare = bare;
        permission_gate::apply_gates_to_settings(&mut settings, bypass_gate, auto_gate, &mut warnings);
        // FR-175-07：Default 被 enforce 改道時發一條警告（stderr／warning_lines）。
        if settings.model.name.is_empty() {
            let base = resolve_model().unwrap_or_default();
            if let DefaultResolution::Rerouted { from, to } = settings.model_policy.resolve_default(&base) {
                warnings.push(format!(
                    "enforceAvailableModels：Default 模型 '{}' 不在 availableModels 清單，已改解析為 '{to}'", if from.is_empty() { "(未設定)" } else { from.as_str() } // D-064
                ));
            }
        }
        warnings.extend(policy_warnings);
        warnings.extend(hook_command::field_warnings(&settings.hooks));
        crate::env::supplier::register(&settings); // FR-323-18
        SettingsReport { settings, issues, warnings, sources }
    }
}

impl Settings {
    /// 供應商是否已定義：`moda` 永遠已定義；自訂供應商即便因定義無效而停用，
    /// 仍算已定義（FR-323-06：選用時報錯，不退回 `moda`）。
    pub fn provider_defined(&self, id: &str) -> bool {
        id == DEFAULT_PROVIDER
            || self.providers.contains_key(id)
            || self.providers_disabled.contains_key(id)
    }

    /// 已停用供應商的停用原因（不含金鑰值），供選用時回錯與顯示用。
    pub fn disabled_reason(&self, id: &str) -> Option<&str> {
        self.providers_disabled.get(id).map(String::as_str)
    }
}

pub(crate) use crate::managed_path::resolve_managed_settings;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod bare_tests;
