//! D-096：非 managed 設定層逐鍵深合併（對標 Claude Code）。
//!
//! 層級低→高：user（`~/.claude` → `~/.ommd`）→ project（`./.claude/settings.*` → `./ommd.*`）
//! → local（`./.claude/settings.local.json`）→ CLI（`OMMD_SETTINGS_FILE`／`--settings`）。
//! 每層先各自分段解析（壞欄位只丟該欄並警告），再深合併：物件遞迴、純量高層覆蓋、
//! 陣列串接去重（`fallbackModel` 例外：整體取代，REQ-174 FR-174-04）。
//! managed 層不在此合併，由 `merge_and_validate` 依既有規則處理。
use super::broken_files::{read_layer_file, LayerFile};
use super::hook_policy::HookLayers;
use super::sandbox::SandboxTrusted;
use super::{FallbackParse, ParsedSettings, PermissionsSettings, Settings, SettingsSource};
use super::provider::layers::{apply_custom, keep_default, overlay_custom, strip_project};
use crate::credentials::{config_key, DEFAULT_PROVIDER};
use crate::permission_gate::GateValue;
use anyhow::{Context, Result};
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

mod disallowed;
mod model_origins;
mod model_string;
pub mod project_allow;
mod project_auto_mode;
mod project_mode_guard;
mod project_plans_dir;
mod sandbox;
mod sections;
pub(crate) use disallowed::merge_disallowed;
pub use model_origins::ModelOrigins;
pub(crate) use model_origins::Origin;

/// 只有 managed 層時的結果（SA-340）：與 [`overlay_managed`] 的信任清單規則相同，但不需要 file 層。
pub(super) fn managed_only(managed: &Settings) -> Settings {
    let mut out = managed.clone();
    out.sandbox.trusted = sandbox::managed_trusted(&managed.sandbox, &managed.layer_keys);
    sandbox::collect_network_rules(&mut out.sandbox.trusted, &managed.permissions, true);
    out
}

/// 合併後的非 managed 層：(最高已載入層的 layer 標籤, 路徑, settings, fallback)。
pub(crate) type FileLayer = (String, PathBuf, Settings, FallbackParse);

/// 頂層鍵中整體取代、不串接的陣列鍵。
const REPLACE_KEYS: &[&str] = &["fallbackModel"];

/// 深合併 `over` 進 `base`：物件遞迴、陣列串接去重（保留低層順序）、其餘高層覆蓋。
pub(crate) fn deep_merge(base: &mut Value, over: Value) {
    match (base, over) {
        (Value::Object(b), Value::Object(o)) => {
            for (k, v) in o {
                match b.get_mut(&k) {
                    Some(slot) => deep_merge(slot, v),
                    None => {
                        b.insert(k, v);
                    }
                }
            }
        }
        (Value::Array(b), Value::Array(o)) => {
            for v in o {
                if !b.contains(&v) {
                    b.push(v);
                }
            }
        }
        (slot, v) => *slot = v,
    }
}

/// 頂層合併：`REPLACE_KEYS` 整體取代，其餘走 [`deep_merge`]。
pub(crate) fn merge_layer(base: &mut Map<String, Value>, over: Map<String, Value>) {
    for (k, v) in over {
        // apiKeyHelper 與其他純量鍵相同：高層覆蓋低層，值與來源來自同一層（不再「第一個非 null 者勝」）。
        // project / local 層的 apiKeyHelper 已在 merge_candidates 讀取該層前移除（FR-181-07 / OQ-4），不得執行。
        match base.get_mut(&k) {
            Some(slot) if !REPLACE_KEYS.contains(&k.as_str()) => deep_merge(slot, v),
            _ => {
                base.insert(k, v);
            }
        }
    }
}

/// 單一設定層的原始 JSON 中「有設定」的鍵（只存鍵名，不存值）：頂層鍵與 `permissions.<子鍵>`。
/// 解析失敗的欄位、`null` 與空物件不算有設定。
#[derive(Debug, Clone, Default)]
pub struct LayerKeys(HashSet<String>);

impl LayerKeys {
    /// `obj` 須已經 `normalize_default_mode` 正規化（`defaultMode` → `mode`）。
    pub(super) fn collect(obj: &Map<String, Value>, failures: &[String]) -> Self {
        let mut obj = obj.clone();
        strip_failed(&mut obj, failures);
        let is_set = |v: &Value| !v.is_null() && v.as_object().is_none_or(|m| !m.is_empty());
        let mut keys: HashSet<String> =
            obj.iter().filter(|(_, v)| is_set(v)).map(|(k, _)| k.clone()).collect();
        if let Some(Value::Object(perms)) = obj.get("permissions") {
            keys.extend(perms.iter().filter(|(_, v)| is_set(v)).map(|(k, _)| format!("permissions.{k}")));
        }
        // SA-317：sandbox.<鍵> 與 sandbox.<內層>.<鍵>；須在 normalize_keys 之後收集（蛇形已轉為 camelCase）。
        if let Some(Value::Object(sb)) = obj.get("sandbox") {
            for (k, v) in sb.iter().filter(|(_, v)| is_set(v)) {
                keys.insert(format!("sandbox.{k}"));
                if let Value::Object(inner) = v {
                    keys.extend(inner.iter().filter(|(_, v)| is_set(v)).map(|(k2, _)| format!("sandbox.{k}.{k2}")));
                }
            }
        }
        // D-241：skills.<子鍵>、context.<子鍵>、checkpoint.<子鍵>（鍵名照各 struct 的 serde 名稱；null 不算有設定）。
        for section in ["skills", "context", "checkpoint"] {
            if let Some(Value::Object(sec)) = obj.get(section) {
                for (k, v) in sec.iter().filter(|(_, v)| is_set(v)) {
                    keys.insert(format!("{section}.{k}"));
                }
            }
        }
        Self(keys)
    }

    fn has(&self, key: &str) -> bool {
        self.0.contains(key)
    }
}

/// 以 file 層為底、managed 層逐鍵優先，回傳合併結果（D-100）。
/// 「managed 有沒有設定」看原始鍵是否存在（[`LayerKeys`]），故明確設成預設值也以 managed 為準。
/// 其餘區段整段覆蓋；與預設值不同者（含 `sandbox: {}` 這類 serde 預設與 `Default` 不同的區段）照舊覆蓋。
/// 逐鍵合併的有 `sandbox`（[`sandbox::overlay`]，SA-317，FR-073-09）與 `skills`、`context`、`checkpoint`（[`sections::overlay`]，D-241）。
/// tools 3 組、pluginRedirects、policy 四鍵、fallbackModel、inferenceIdpOidc 由 `merge_and_validate` 單獨合併。
pub(super) fn overlay_managed(file: &Settings, managed: &Settings) -> Settings {
    let mut base = file.clone();
    let def = Settings::default();
    macro_rules! overlay {
        ($($field:ident: $key:literal),+ $(,)?) => {$(
            if managed.layer_keys.has($key) || managed.$field != def.$field {
                base.$field = managed.$field.clone();
            }
        )+};
    }
    overlay! {
        agent: "agent",
        bash_output_max_chars: "bashOutputMaxChars",
        keybindings: "keybindings",
        model_overrides: "modelOverrides",
        output_style: "outputStyle",
        statusline: "statusLine",
        vim: "vim",
        worktree: "worktree",
    }
    // apiKeyHelper：managed 層優先；project / local 的值不得覆蓋 user / managed（FR-181-07）。
    if managed.layer_keys.has("apiKeyHelper") || managed.api_key_helper.is_some() {
        base.api_key_helper = managed.api_key_helper.clone();
        base.api_key_helper_source = managed.api_key_helper_source.clone();
        base.model_origins.api_key_helper = managed.model_origins.api_key_helper.clone();
    }
    // providers：依 id 逐筆取代（FR-323-03/04），不整段取代。managed 有設定時，
    // 其各 id 覆蓋同 id 的 file 層值；file 層獨有的 id 保留。providers_disabled 同樣依 id 合併。
    if managed.layer_keys.has("providers")
        || managed.providers != def.providers
        || !managed.providers_disabled.is_empty()
    {
        overlay_custom(&mut base, managed);
    }
    // D-241：skills、context、checkpoint 逐鍵合併，保留下層其他鍵（見 sections::overlay）。
    sections::overlay(&mut base, managed);
    sandbox::overlay(&mut base.sandbox, &managed.sandbox, &managed.layer_keys); // SA-317：逐鍵，不整段取代
    sandbox::collect_network_rules(&mut base.sandbox.trusted, &managed.permissions, true); // SA-336
    overlay_gate(&mut base.disable_auto_mode, &managed.disable_auto_mode);
    base.auto_mode.append(&managed.auto_mode); // D-192：串接，不取代
    if managed.providers.contains_key("moda") {
        base.model_origins.provider_key = managed.model_origins.provider_key.clone();
    }
    base.hooks = super::hook_policy::merge(&base.hooks, &managed.hooks); // D-177
    overlay_model(&mut base, managed);
    overlay_permissions(&mut base.permissions, managed);
    base.skill_overrides.extend(managed.skill_overrides.clone());
    base.skill_listing.overlay(&managed.skill_listing);
    base.http_hooks.overlay(&managed.http_hooks);
    base
}

/// 裸字串只覆蓋名稱；物件的空字串欄位視為未設，取 file 層。
/// 例外：managed 給了金鑰（`model.api_key` 或 `providers.moda.apiKey`，同 `config_key` 的兩個來源）時，
/// endpoint 只看 managed（未給＝空字串，走既有預設）。
/// 專案設定檔可由 repo 內容控制，沿用其 endpoint 會把組織金鑰送往任意端點。
fn overlay_model(settings_base: &mut Settings, settings: &Settings) {
    let (base, origins) = (&mut settings_base.model, &mut settings_base.model_origins);
    let managed = &settings.model;
    if managed.from_bare_string || !managed.name.is_empty() {
        base.name = managed.name.clone();
        base.from_bare_string = managed.from_bare_string;
    }
    if !managed.endpoint.is_empty() || config_key(settings, DEFAULT_PROVIDER).is_some() {
        base.endpoint = managed.endpoint.clone();
        origins.endpoint = settings.model_origins.endpoint.clone();
    }
    if !managed.api_key.is_empty() {
        base.api_key = managed.api_key.clone();
        origins.api_key = settings.model_origins.api_key.clone();
    }
}

/// 純量逐鍵以 managed 為準；allow／deny／ask 串接，managed 在前。
fn overlay_permissions(base: &mut PermissionsSettings, managed: &Settings) {
    let (m, keys) = (&managed.permissions, &managed.layer_keys);
    if keys.has("permissions.mode") {
        base.mode = m.mode;
    }
    if keys.has("permissions.prompts") {
        base.prompts = m.prompts;
    }
    if keys.has("permissions.denyInsteadOfPrompting") {
        base.deny_instead_of_prompting = m.deny_instead_of_prompting;
    }
    if keys.has("permissions.plansDirectory") || keys.has("permissions.plans_directory") {
        base.plans_directory = m.plans_directory.clone();
    }
    if keys.has("permissions.block_writes_outside_working_directories") {
        base.block_writes_outside_working_directories = m.block_writes_outside_working_directories;
    }
    overlay_gate(&mut base.disable_bypass_permissions_mode, &m.disable_bypass_permissions_mode);
    overlay_gate(&mut base.disable_auto_mode, &m.disable_auto_mode);
    base.allow = [m.allow.as_slice(), &base.allow].concat();
    base.deny = [m.deny.as_slice(), &base.deny].concat();
    base.ask = [m.ask.as_slice(), &base.ask].concat();
}

/// 閘門 any-true-wins（REQ-173）：managed 的 `false` 不解除 file 層已啟用的閘門。
fn overlay_gate(base: &mut GateValue, managed: &GateValue) {
    if matches!(managed, GateValue::On | GateValue::Ambiguous(_)) {
        *base = managed.clone();
    }
}

/// `Option<T>` 欄位的 managed/file 優先合併：managed 層若存在則取其值（`None`＝該層明確未設），
/// 否則取 file 層，兩者皆無則 `None`。行為與 `merge_and_validate` 對 tools 三組的舊 `if let`
/// 鏈完全相同，僅壓縮為單一表達式以不成長 settings.rs 與 merge_and_validate 的行數。
pub(crate) fn opt_managed_or_file<T: Clone>(
    managed: &Option<(String, PathBuf, Settings, FallbackParse)>,
    file_layer: &Option<(String, PathBuf, Settings, FallbackParse)>,
    get: impl Fn(&Settings) -> Option<T>,
) -> Option<T> {
    managed
        .as_ref()
        .and_then(|(_, _, m, _)| get(m))
        .or_else(|| file_layer.as_ref().and_then(|(_, _, f, _)| get(f)))
}

/// 解析必須是 JSON 物件的區段（`permissions`、`sandbox`）；未設定回傳預設值，失敗記入 `failures`。
/// serde 的 derive 也接受陣列（依欄位順序填值），須先擋下：否則陣列會繞過以鍵名檢查的守衛，
/// 並在合併時取代低層的整個物件，連同其 `deny` 規則（D-117）。
pub(super) fn object_section<T: Default + DeserializeOwned>(
    obj: &Map<String, Value>,
    key: &str,
    failures: &mut Vec<String>,
) -> T {
    let reason = match obj.get(key) {
        None => return T::default(),
        Some(v) if !v.is_object() => "必須是 JSON 物件".to_string(),
        Some(v) => match serde_json::from_value(v.clone()) {
            Ok(section) => return section,
            Err(e) => super::sanitize_parse_error(&e.to_string()),
        },
    };
    failures.push(format!("{key}：{reason}"));
    T::default()
}

/// 依分段解析失敗清單（`"key：原因"` 或 `"key.sub：原因"`）移除該層的壞欄位，
/// 避免壞值在合併時覆蓋低層的正確值。
pub(crate) fn strip_failed(obj: &mut Map<String, Value>, failures: &[String]) {
    for f in failures {
        let key = f.split('：').next().unwrap_or_default();
        remove_path(obj, &key.split('.').collect::<Vec<_>>());
    }
}

fn remove_path(obj: &mut Map<String, Value>, parts: &[&str]) {
    match parts {
        [] => {}
        [last] => {
            obj.remove(*last);
        }
        [head, rest @ ..] => {
            if let Some(Value::Object(m)) = obj.get_mut(*head) {
                remove_path(m, rest);
            }
        }
    }
}

/// 讀取 JSON／YAML 設定檔為頂層物件；不存在、語法錯誤或頂層非物件 → `Err`。
pub(crate) fn read_obj(path: &Path) -> Result<Map<String, Value>> {
    if !crate::link_registry::exists(path) {
        anyhow::bail!("File does not exist: {}", path.display());
    }
    let content = crate::link_registry::read_to_string(path)
        .with_context(|| format!("Failed to read settings file: {}", path.display()))?;
    let is_yaml = matches!(path.extension().and_then(|s| s.to_str()), Some("yaml") | Some("yml"));
    let value: Value = if is_yaml {
        let y: serde_yaml::Value = serde_yaml::from_str(&content)
            .with_context(|| format!("Failed to parse YAML settings file: {}", path.display()))?;
        serde_json::to_value(&y)
            .with_context(|| format!("Failed to convert YAML settings file: {}", path.display()))?
    } else {
        serde_json::from_str(&content)
            .with_context(|| format!("Failed to parse JSON settings file: {}", path.display()))?
    };
    match value {
        Value::Object(m) => Ok(m),
        _ => anyhow::bail!("settings 檔頂層必須是 JSON 物件：{}", path.display()),
    }
}

/// 設定檔頂層 `tools` 鍵（REQ-016 OQ-5，PM 裁決 2026-12-20）：保留一版，每層出現時印一行棄用警告。
/// 改用 `--tools` 或 `permissions.deny`；下一個 minor 移除。
fn tools_key_warning(layer: &str, path: &Path, obj: &Map<String, Value>) -> Vec<String> {
    if !obj.contains_key("tools") {
        return Vec::new();
    }
    vec![format!(
        "settings 的 tools 鍵已棄用（{layer} 層），請改用 --tools 或 permissions.deny；下一個 minor 版本移除：{}",
        path.display()
    )]
}

/// 讀取並分段解析 managed 設定檔；`model` 物件可省略欄位，缺的補空字串（＝未設）。
/// 棄用鍵名的警告寫入 `warnings`；hook 的警告由 `HookLayers::apply` 產生。
/// 只放寬 managed：file 層若也可省略，專案檔只寫 endpoint 就會與使用者層的 api_key 深合併，造成金鑰外送。
pub(super) fn read_managed(path: &Path, safe_mode: bool, warnings: &mut Vec<String>) -> Result<ParsedSettings> {
    const FIELDS: [&str; 3] = ["name", "endpoint", "api_key"];
    let mut obj = read_obj(path)?;
    if safe_mode {
        super::safe_mode::strip_disabled("managed", &mut obj);
    }
    warnings.extend(super::sandbox::legacy_key_warnings(path, &obj));
    warnings.extend(crate::permission_mode::settings_deprecation(path, &obj)); // SA-307
    warnings.extend(tools_key_warning("managed", path, &obj)); // REQ-016 OQ-5
    if let Some(Value::Object(model)) = obj.get_mut("model")
        && FIELDS.iter().any(|k| model.contains_key(*k))
    {
        for k in FIELDS {
            model.entry(k).or_insert_with(|| Value::String(String::new()));
        }
    }
    let origin = Origin { layer: "managed".to_string(), path: path.to_path_buf(), project: false };
    let mut parsed = super::hook_policy::parse_managed(obj.clone(), path); // D-177
    strip_failed(&mut obj, &parsed.failures);
    parsed.settings.model_origins.record(&obj, &origin);
    Ok(parsed)
}

/// 載入並深合併所有非 managed 層。回傳 (合併層, fail-closed 來源, 各層原始設定)。
/// 層級低→高：user → project → local → custom（`OMMD_SETTINGS_FILE`／`--settings`）；
/// `custom` 層已含於 `candidate_settings_paths`，經 `merge_paths` 低→高反轉後合併，
/// 故壓在檔案層頂端（managed 層不在此合併，由 `merge_and_validate` 依現行規則處理）。
/// 各層原始設定（第三個回傳值）供閘門 any-true-wins 逐層評估：
/// 較高層的 `false` 不得解除較低層已設下的 `disable`。
/// 整檔無法解析的層：標記 fail-closed、略過該層，其餘層照常合併（權限呼叫因 fail-closed 一律拒絕）。
pub(super) fn load_file_layers(
    safe_mode: bool,
    managed: Option<&Settings>,
    warnings: &mut Vec<String>,
    sources: &mut Vec<SettingsSource>,
    hook_layers: &mut HookLayers,
) -> (Option<FileLayer>, Option<String>, Vec<FileLayer>) {
    let project_allow = crate::trust::project_allow_applies();
    let cwd = std::env::current_dir().unwrap_or_default();
    let candidates = super::local_main::with_main_local(super::candidate_settings_paths(), &cwd); // SA-355 B2a
    let (layer, fail, file_layers) = merge_candidates(candidates, managed, safe_mode, project_allow, warnings, sources, hook_layers);
    (layer, fail, file_layers)
}

/// 一般模式、資料夾確切受信任、沒有 managed 時的 [`merge_candidates`]，並套用 hook 政策。
#[cfg(test)]
pub(super) fn merge_paths(
    candidates: Vec<(String, PathBuf)>,
    warnings: &mut Vec<String>,
    sources: &mut Vec<SettingsSource>,
) -> (Option<FileLayer>, Option<String>, Vec<FileLayer>) {
    let mut hook_layers = HookLayers::default();
    let (mut layer, fail, file_layers) = merge_candidates(candidates, None, false, true, warnings, sources, &mut hook_layers);
    hook_layers.apply(&mut None, &mut layer, warnings, false);
    (layer, fail, file_layers)
}

/// 正規化單一候選層的原始物件：檢查守衛、去除失敗欄位、safe_mode、project 允許、sandbox、autoMode 等。
/// project / local 層的 apiKeyHelper 在此移除並印警告（FR-181-07 / OQ-4），不得執行。
fn normalize_candidate_obj(
    mut obj: Map<String, Value>,
    layer: &str,
    path: &Path,
    guard: &project_mode_guard::ProjectModeGuard,
    warnings: &mut Vec<String>,
    safe_mode: bool,
    project_allow: bool,
    sandbox_locked: bool,
    strict_allowlist: bool,
    managed_domains_only: bool,
    admin_disallows_unsandboxed: bool,
) -> Map<String, Value> {
    warnings.extend(guard.strip(&layer, &path, &mut obj)); // D-117
    project_auto_mode::strip(&guard, &layer, &path, &mut obj); // D-191
    warnings.extend(project_plans_dir::strip(&guard, &layer, &path, &mut obj)); // D-378
    if safe_mode {
        super::safe_mode::strip_disabled(&layer, &mut obj); // D-174
    }
    if !project_allow && guard.is_project_file(&layer, &path) {
        project_allow::strip(&mut obj); // D-114；說明由 CLI 啟動時印一次
    }
    warnings.extend(
        super::sandbox::legacy_key_warnings(&path, &obj)
            .into_iter()
            .chain(crate::permission_mode::settings_deprecation(&path, &obj)),
    ); // D-142、SA-307
    warnings.extend(tools_key_warning(&layer, &path, &obj)); // REQ-016 OQ-5
    let obj = super::sandbox::normalize_keys(crate::permission_mode::normalize_default_mode(obj));
    let mut obj = super::worktree::normalize_keys(obj); // D-152
    sandbox::strip_project_sandbox(&mut obj, guard.is_project_file(&layer, &path), sandbox_locked, (strict_allowlist, managed_domains_only));
    sandbox::strip_project_unsandboxed(&mut obj, guard.is_project_file(&layer, &path), admin_disallows_unsandboxed);
    if guard.is_project_file(&layer, &path) {
        warnings.extend(strip_project(&mut obj, &path));
        // FR-181-07 / OQ-4：project / local 層的 apiKeyHelper 一律不執行，在 record 與合併之前移除並記警告，
        // 避免其命令殘留並被最高層的 null 記為來源後誤執行。
        if obj.remove("apiKeyHelper").is_some() {
            warnings.push(format!(
                "{}: apiKeyHelper：project/local 層不得設定，已忽略（FR-181-07 / OQ-4）",
                path.display()
            ));
        }
    }
    obj
}

/// 依候選清單（高→低，同 `candidate_settings_paths`）載入並深合併；不存在的路徑略過。
/// `safe_mode` 時先移除各層的自訂項目，其餘流程相同；`project_allow` 為 false 時不採用專案層的 allow。
fn merge_candidates(
    candidates: Vec<(String, PathBuf)>,
    managed: Option<&Settings>,
    safe_mode: bool,
    project_allow: bool,
    warnings: &mut Vec<String>,
    sources: &mut Vec<SettingsSource>,
    hook_layers: &mut HookLayers,
) -> (Option<FileLayer>, Option<String>, Vec<FileLayer>) {
    let mut pending: Vec<(Map<String, Value>, Origin)> = Vec::new(); // 低→高，尚未合併
    let mut top: Option<(String, PathBuf)> = None;
    let mut fail_src: Option<String> = None;
    let mut auto_mode = super::AutoModeSettings::default();
    let mut origins = ModelOrigins::for_current_dir();
    let mut file_layers: Vec<FileLayer> = Vec::new(); // 低→高順序
    let guard = project_mode_guard::ProjectModeGuard::new(&candidates);
    let sandbox_locked = sandbox::lock_active(managed, &candidates); // FR-073-09：鎖定時專案層放寬無效
    let (strict_allowlist, managed_domains_only) = sandbox::allowlist_flags(managed, &candidates); // SA-336
    let admin_disallows_unsandboxed = sandbox::admin_disallows_unsandboxed(&candidates); // user/custom 寫 false → 專案層放寬不生效
    let mut trusted = SandboxTrusted { strict_allowlist, managed_domains_only, ..SandboxTrusted::default() }; // SA-340：可信任來源的重新開放清單
    // candidate_settings_paths 為高→低（其他模組依此取第一個命中層）；合併需低→高。
    for (layer, path) in candidates.into_iter().rev() {
        let file = match read_layer_file(&layer, &path) {
            LayerFile::Object(obj) if super::local_main::is_main_local(&layer, &path, &std::env::current_dir().unwrap_or_default()) => LayerFile::Object(super::local_main::reduce(obj)),
            file => file,
        };
        if matches!(file, LayerFile::Absent) {
            continue;
        }
        if super::is_user_claude_settings(&path) {
            crate::env::warn_claude_settings_once();
        }
        let mut obj = match file {
            LayerFile::Absent => continue,
            LayerFile::Object(obj) => normalize_candidate_obj(
                obj,
                &layer,
                &path,
                &guard,
                warnings,
                safe_mode,
                project_allow,
                sandbox_locked,
                strict_allowlist,
                managed_domains_only,
                admin_disallows_unsandboxed,
            ),
            LayerFile::Broken(e) => {
                fail_src = Some(path.display().to_string());
                warnings.push(format!(
                    "settings 檔無法解析（fail-closed）：{}：{e:#}；settings 權限規則可能包含未知的 deny，權限相關呼叫將被拒絕",
                    path.display()
                ));
                continue;
            }
        };
        let parsed = Settings::from_obj(obj.clone(), &path);
        push_parse_warnings(&path, &parsed, warnings);
        hook_layers.add(&layer, &path, &parsed.settings); // D-177
        if parsed.fail_closed {
            fail_src = parsed.settings.fail_closed_source.clone();
        }
        super::hook_on_failure::drop_invalid(&mut obj); crate::permission_mode::invalid_value::reset(&mut obj); // 失敗已由 from_obj 回報
        strip_failed(&mut obj, &parsed.failures);
        keep_default(&mut obj); // providers 只剩 moda，自訂供應商不經過跨層深合併
        let is_project = guard.is_project_file(&layer, &path);
        sandbox::collect_layer(&mut trusted, is_project, sandbox_locked, &obj, &parsed.settings.permissions); // 解析失敗已先移除
        super::http_hook::drop_null_limits(&mut obj); // D-203
        super::model_overrides::drop_invalid(&mut obj); // SA-177：無效條目不覆蓋低層的值
        obj.remove("autoMode"); // D-192：不經 deep_merge，避免去重
        auto_mode.append(&parsed.settings.auto_mode);
        pending.push((obj, Origin { layer: layer.clone(), path: origins.workspace.join(&path), project: is_project }));
        sources.push(SettingsSource { layer: layer.clone(), path: path.clone() });
        file_layers.push((layer.clone(), path.clone(), parsed.settings, parsed.fallback));
        top = Some((layer, path));
    }
    super::provider::repo_model::strip_models(&mut pending, &file_layers, managed, warnings); // FR-323-09
    let (merged, bare_model) = merge_pending(pending, &mut origins);
    let layer = top.map(|(layer, path)| {
        let mut parsed = Settings::from_obj(merged, &path);
        bare_model.restore(&mut parsed.settings.model);
        parsed.settings.model_origins = origins;
        parsed.settings.auto_mode = auto_mode;
        apply_custom(&mut parsed.settings, &file_layers); // 各層自訂供應商依 id 整筆取代（高層覆蓋低層）
        parsed.settings.sandbox.trusted = trusted;
        parsed.settings.sandbox_locked = sandbox_locked; // 專案層的 preset 已於合併前移除，與 merged 值一致；鎖定狀態見 FR-073-09
        (layer, path, parsed.settings, parsed.fallback)
    });
    (layer, fail_src, file_layers)
}

/// 由低至高合併各層，並記錄模型相關設定的來源。
fn merge_pending(pending: Vec<(Map<String, Value>, Origin)>, origins: &mut ModelOrigins) -> (Map<String, Value>, model_string::BareModel) {
    let mut merged = Map::new();
    let mut bare_model = model_string::BareModel::default(); // D-146
    for (mut obj, origin) in pending {
        bare_model.prepare(&merged, &mut obj);
        origins.record(&obj, &origin);
        merge_layer(&mut merged, obj);
        origins.retain_present(&merged);
    }
    (merged, bare_model)
}

/// 警告裡顯示的設定檔路徑：補成完整路徑（SA-127），不解析符號連結；只用於顯示。
pub(super) fn shown_path(path: &Path) -> String {
    std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf()).display().to_string()
}

/// 顯示單一設定檔的解析失敗與 providers 警告；每則一次。
/// notices 前面加檔案路徑，方便看出是哪個檔案。
fn push_parse_warnings(path: &Path, parsed: &ParsedSettings, warnings: &mut Vec<String>) {
    for f in &parsed.failures {
        warnings.push(format!(
            "settings 區段無法解析（fail-closed: {}）：{}：{}",
            if parsed.fail_closed { "是" } else { "否" },
            shown_path(path),
            f
        ));
    }
    for n in &parsed.notices {
        warnings.push(format!("{}：{}", shown_path(path), n));
    }
}

#[cfg(test)]
mod invalid_mode_tests;
#[cfg(test)]
mod managed_tests;
#[cfg(test)]
mod provider_tests;
#[cfg(test)]
mod tests;
