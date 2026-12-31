//! 不得送往遠端 MCP 伺服器的憑證類變數（FR-299-05）。
//!
//! 名稱不分大小寫。`env::SENSITIVE_ENV_VARS` 的每一項都必須在此（由測試保證）。
//! CC 沒有公開清單；名稱來自 REQ-299 的實測。

/// 一行一筆，依字母序。
const NAMES: &[&str] = &[
    "ACTIONS_ID_TOKEN_REQUEST_TOKEN",
    "ACTIONS_ID_TOKEN_REQUEST_URL",
    "ACTIONS_RUNTIME_TOKEN",
    "ALL_PROXY",
    "ANTHROPIC_API_KEY",
    "ANTHROPIC_AUTH_TOKEN",
    "ANTHROPIC_AWS_API_KEY",
    "ANTHROPIC_CUSTOM_HEADERS",
    "ANTHROPIC_FOUNDRY_API_KEY",
    "ANTHROPIC_FOUNDRY_AUTH_TOKEN",
    "ANTHROPIC_IDENTITY_TOKEN",
    "ANTHROPIC_IDENTITY_TOKEN_FILE",
    "AWS_BEARER_TOKEN_BEDROCK",
    "AWS_CONTAINER_AUTHORIZATION_TOKEN",
    "AWS_CONTAINER_CREDENTIALS_FULL_URI",
    "AWS_SECRET_ACCESS_KEY",
    "AWS_SESSION_TOKEN",
    "AWS_WEB_IDENTITY_TOKEN_FILE",
    "AZURE_CLIENT_CERTIFICATE_PASSWORD",
    "AZURE_CLIENT_CERTIFICATE_PATH",
    "AZURE_CLIENT_SECRET",
    "AZURE_FEDERATED_TOKEN_FILE",
    "AZURE_PASSWORD",
    "CARGO_REGISTRY_TOKEN",
    "CLAUDE_CODE_API_KEY_FILE_DESCRIPTOR",
    "CLAUDE_CODE_CLIENT_CERT",
    "CLAUDE_CODE_CLIENT_KEY",
    "CLAUDE_CODE_CLIENT_KEY_PASSPHRASE",
    "CLAUDE_CODE_MESSAGING_TOKEN",
    "CLAUDE_CODE_OAUTH_REFRESH_TOKEN",
    "CLAUDE_CODE_OAUTH_SCOPES",
    "CLAUDE_CODE_OAUTH_TOKEN",
    "CLAUDE_CODE_OAUTH_TOKEN_FILE_DESCRIPTOR",
    "CLAUDE_CODE_WEBSOCKET_AUTH_FILE_DESCRIPTOR",
    "CLAUDE_TRUSTED_DEVICE_TOKEN",
    "CLOUDSDK_AUTH_ACCESS_TOKEN",
    "COMPOSER_AUTH",
    "DEFAULT_WORKFLOW_TOKEN",
    "GEM_HOST_API_KEY",
    "GIT_CONFIG_PARAMETERS",
    "GOOGLE_APPLICATION_CREDENTIALS",
    "GOOGLE_OAUTH_ACCESS_TOKEN",
    "HTTPS_PROXY",
    "HTTP_PROXY",
    "INPUT_ANTHROPIC_API_KEY",
    "MCP_CLIENT_SECRET",
    "MODA_API_KEY",
    "NODE_AUTH_TOKEN",
    "NPM_TOKEN",
    "OMD_API_KEY",
    "OMD_AUTH_TOKEN",
    "OMD_REMOTE_KEY",
    "OMD_REMOTE_KEYS",
    "OMMD_API_KEY",
    "OMMD_AUTH_TOKEN",
    "OMMD_CUSTOM_HEADERS",
    "OMMD_REMOTE_KEY",
    "OMMD_REMOTE_KEYS",
    "OMMD_TRUST_WORKSPACE", // 不是憑證；在 `SENSITIVE_ENV_VARS` 內
    "OVERRIDE_GITHUB_TOKEN",
    "PIP_EXTRA_INDEX_URL",
    "PIP_INDEX_URL",
    "PYPI_TOKEN",
    "SSH_SIGNING_KEY",
    "TWINE_PASSWORD",
    "TWINE_USERNAME",
    "UV_DEFAULT_INDEX",
    "UV_EXTRA_INDEX_URL",
    "UV_INDEX_URL",
    "UV_PUBLISH_PASSWORD",
    "UV_PUBLISH_TOKEN",
    "VAULT_TOKEN",
];

/// 含可變部分的名稱：(前綴, 後綴)。一行一筆，依字母序。
const PATTERNS: &[(&str, &str)] = &[
    ("CARGO_REGISTRIES_", "_TOKEN"),
    ("OTEL_", ""),
    ("POETRY_HTTP_BASIC_", "_PASSWORD"),
    ("POETRY_PYPI_TOKEN_", ""),
];

/// 照常展開的端點；值內含帳號密碼時才視為憑證。
const ENDPOINTS: &[&str] = &[
    "ANTHROPIC_BASE_URL",
    "MODA_ENDPOINT",
    "OMMD_BASE_URL",
];

pub(super) fn is_credential(name: &str) -> bool {
    let name = name.to_ascii_uppercase();
    let matches = |(prefix, suffix): &(&str, &str)| name.strip_prefix(prefix).is_some_and(|rest| rest.ends_with(suffix));
    crate::env::supplier::is_supplier_key(&name) || NAMES.contains(&name.as_str()) || PATTERNS.iter().any(matches)
}

pub(super) fn is_endpoint(name: &str) -> bool {
    ENDPOINTS.iter().any(|e| e.eq_ignore_ascii_case(name))
}

#[cfg(test)]
mod tests;
