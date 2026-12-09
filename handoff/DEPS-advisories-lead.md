**Task ID:** DEPS-ADV（依賴漏洞：zip 6 項 RUSTSEC、daemonize 無人維護）
**From:** coordinator（使用者 2026-12-08：「5個問題都優先修」）
**To:** lead（wD:pT）：最高優先，技術做法由 lead 裁決，派 swe
**Background:**
- CI deps job（.github/workflows/ci.yml，`cargo audit`、`cargo deny check advisories`，設定 oh-my-moda/deny.toml）本機實測：
  - zip：RUSTSEC-2026-0367、-0368、-0369、-0429、-0545、-0548（6 個漏洞）
  - daemonize：RUSTSEC-2025-0069（unmaintained）
  - cargo audit 另有 unsafe-libyaml 警告
- advisories 目前在 CI 不阻擋；修完後 coordinator 會改為阻擋。

**Steps:**
1. swe 從最新 main 開 worktree：`cd oh-my-moda && cargo generate-lockfile && cargo audit` 重現（Cargo.lock 被 .gitignore 排除）。
2. zip：升級到已修補版本（或替換）；找出是直接依賴還是間接依賴（`cargo tree -i zip`），間接時升級上層 crate。
3. daemonize：找出用途（`cargo tree -i daemonize`、rg 呼叫點），改用維護中的替代方案或自行以 std／nix 實作；行為不得退化（daemon 化相關測試要過）。
4. unsafe-libyaml：查來源（serde_yaml?），評估改用維護中的替代（如 serde_yml 有自身問題，須查證）；若無合適替代，在 deny.toml 以 ignore 並註明理由與追蹤期限，交 lead 裁決。
5. 驗證：`cargo audit`、`cargo deny check advisories licenses bans` 無錯；`cargo build`／`cargo test --workspace --no-fail-fast` 失敗清單與 main 基準相同（目前 9 個已知失敗）。
6. 走正常合併單 → 批次流程；Reply 附 cargo audit 前後輸出與 commit。

## Reply
**決策：** 依照 Steps 處理，已派出 swe 執行依賴漏洞修復：handoff/DEPS-ADV-swe-deps-fix.md
