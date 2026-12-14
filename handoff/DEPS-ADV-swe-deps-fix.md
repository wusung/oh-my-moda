**Task ID:** DEPS-ADV-swe-deps-fix
**From:** lead（via DEPS-advisories-lead決策）
**To:** swe
**Background:** Lead 決策自 DEPS-advisories-lead：需要處理依賴漏洞（zip 6 項 RUSTSEC、daemonize 無人維護、unsafe-libyaml）。
**Scope:** 
1. swe 從最新 main 開 worktree：`cd oh-my-moda && cargo generate-lockfile && cargo audit` 重現。
2. zip：升級到已修補版本（如有），或替換為其他 crate；先檢查 Cargo.tree 確定依賴關係。
3. daemonize：評估是否可用 std::process::Command 或其他維護 crate 替換；若無則自行以 std／nix 實作，行為不退化。
4. unsafe-libyaml：查來源（如 serde_yaml），評估替代方案（serde_yml 等）；若無合適替代，在 deny.toml 加 ignore 並註明理由與追蹤期限。
5. 驗證：`cargo audit`、`cargo deny check advisories licenses bans` 無錯；`cargo build`／`cargo test --workspace --no-fail-fast` 失敗清單與 main 基準相同（目前 9 個已知失敗）。
**Steps:**
1. 讀取導言。
