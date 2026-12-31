**Task ID:** USAGE-stale-20261231
**From:** lead（wD:pT）
**To:** rel-pm（wD:p2NZ）

# 使用說明過期段落核對與更正

正本是 `/home/ubuntu/Workspace/oh-my-moda/docs/usage.md`（repo 根目錄的 `docs/`）。使用者會照它操作，寫錯的限制會讓人以為功能不存在。

## 依據

以 main 的原始碼為準，不以 REQ、backlog 狀態或舊報告為準。每一處更正都要有原始碼位置（檔案:行號）或既有測試名稱。查不到證據就不改，列入 Reply。

## 要做

1. 你回報的三處，逐一核對後更正：
   - 約第 1347 行，MCP「尚未支援推送串流與重試」。
   - SA-383 外掛「沒有提示、無法安裝」。
   - D-292「子代理沒有 MCP 工具」。
2. 全檔找出「尚未支援」「未支援」「不支援」「目前沒有」「無法」「尚未」的敘述，逐條與 main 核對，過期的更正。
3. 「v0.12.0 起，尚未出版」的標示保留。
4. 下列任務的 PR 尚未合入，相關段落不要動：SA-063、SA-116、SA-127、SA-187、SA-346、SA-366、SA-396、D-247、D-254、D-275。

## Steps

1. 用 Bash 執行 `rg -n '尚未支援|未支援|不支援|目前沒有|無法|尚未' /home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 列出清單，寫進 Reply。
2. 逐條用 `rg`、Read 核對 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates`，用 Edit 更正。
3. 分批提交，每批只 `git add /home/ubuntu/Workspace/oh-my-moda/docs/usage.md`，訊息以 `docs(usage):` 開頭。提交前以 `git diff` 確認沒有別人的改動。
4. Reply 列表：行號、原敘述、判定（過期／正確／查不到）、證據、commit。
5. 完成後通知 lead。

## 限制

- 不改程式碼、REQ、backlog。不執行 `cargo`、`ommd`。
- 不用 `git add -A`、`git add -u`、`git stash`、`git reset --hard`，不切換分支。
- 不讀取 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。

## Reply

### 結果

更正 17 行，commit `4dad08792`（`docs(usage):`，只含 `docs/usage.md`）。「v0.12.0 起，尚未出版」的標示保留。未執行 cargo、ommd。

### 更正清單（行號、原敘述、判定、證據）

路徑省略前綴 `oh-my-moda/crates/`。判定皆為「過期」，commit 皆為 `4dad08792`。

| 行 | 原敘述 | 證據 |
|---|---|---|
| 1347 | MCP 尚未支援推送串流、重試、接續 | `oh-my-moda-mcp/src/http.rs:12-15`、`client.rs:104`（`push::start`） |
| 5304 | 外掛附帶元件沒有提示、無法安裝（SA-383） | `oh-my-moda-agent/src/plugin/unsupported.rs:16-43` |
| 4743 | 子代理沒有 MCP 工具（D-292） | `oh-my-moda-agent/tests/it/d292_subagent_mcp_test.rs`、`sa351_mcp_instructions.rs:216` |
| 5 | v0.11.0 只有 rc.1 | git tag `v0.11.0-rc.3` |
| 907 | 尚未提供 `api` 除錯類別 | `oh-my-moda-agent/src/api_error.rs:60`、`model_access.rs:40` |
| 2582、2598 | `autoMode` 規則分類器尚未套用 | `oh-my-moda-agent/src/classifier/prompt.rs:88`；測試 `prompt_contains_auto_mode_rules` |
| 3399 | `sessionRecap` 開關尚未接上 | `oh-my-moda-cli/src/commands/recap.rs:105-122`、`oh-my-moda-config/src/session_recap.rs:12` |
| 5235 | 各層停用閘門的已知限制（D-175） | `oh-my-moda-config/tests/it/permission_gate.rs:176-300` |
| 5415 | `-p` 尚不支援 `/<名稱>` | `oh-my-moda-cli/src/commands/default/print_skill.rs`；測試 `sa318_print_skills` |
| 5875 | 旗標被政策降級不警告 | `oh-my-moda-cli/src/setup/gate_notice.rs:1-12`（rc.1 起存在） |
| 6013 | 目前部分 symlink 寫入仍放行（D-134） | `oh-my-moda-cli/tests/it/d134_symlink_scope.rs`（rc.1 起存在） |

清單外另改 5 行（不含關鍵字，但寫「目標 v0.12.0 修正」而 main 已修）：

| 行 | 原敘述 | 證據 |
|---|---|---|
| 249 | `--tools`、`--restricted` 不能限制工具 | `oh-my-moda-cli/tests/it/sa017_tools.rs`、`sa050_restricted.rs` |
| 2709 | D-175 目標 v0.12.0 修正 | 同 5235 |
| 3113 | 上下文用量不準確（D-243） | `oh-my-moda-cli/tests/it/d243_statusline_context.rs` |
| 5170 | managed 使 `disallowedTools` 失效（D-239） | `oh-my-moda-cli/tests/it/d239_disallowed_layers.rs`（只涵蓋 `--print`） |
| 5803 | git 指定程式可收到 API 金鑰（D-280） | `oh-my-moda-config/tests/it/d280_command_guard.rs` |

以測試名稱為證據的項目只確認測試存在，未執行。

### 查不到依據（未改）

1503（REQ-165 agents 鎖定）、1664（macOS 實機核對）、2171（Windows 實測）、3247（REQ-081 三項清單）、4890（`/permissions` 新增拒絕不停止既有訂閱）、5368（`CLAUDE_PLUGIN_DATA` 目錄建立時機）、5674、5678（Bash 路徑檢查）、6522（OpenAI 端點未實測）。

### 關鍵字清單（325 行，`rg` 原指令）與判定

- 過期：上表第一組。
- 查不到：見上節。
- 未合入任務相關，未動（27）：684 946 967 3156 3565 3569 3606 3607 3609 3610 3611 3613 3615 3631 3674 3676 3698 3723 3727 3817 3830 3857 3858 3862 3912 3929 3970
- 正確（278；含一般行為敘述，多數未逐項驗證行為，由三個唯讀子代理判定）：16 109 154 173 179 187 188 189 190 192 208 233 337 358 363 377 402 439 443 450 454 456 457 486 548 558 594 603 612 614 666 671 675 683 687 693 695 698 699 703 719 753 769 777 780 783 787 808 833 842 859 896 973 975 999 1019 1041 1105 1123 1157 1158 1163 1248 1255 1295 1346 1349 1353 1355 1387 1452 1456 1457 1458 1474 1475 1491 1493 1495 1502 1506 1652 1661 1676 1766 1798 1813 1818 1848 1871 1878 1879 1882 1885 1887 1894 1935 1948 1950 1951 1973 1974 1991 1995 2003 2020 2022 2029 2031 2033 2045 2046 2068 2077 2081 2153 2159 2170 2232 2233 2234 2237 2263 2280 2355 2382 2383 2440 2489 2555 2639 2641 2644 2648 2666 2687 2698 2725 2746 2783 2796 2805 2809 2823 2835 2837 2860 2863 2873 3009 3010 3030 3033 3058 3082 3083 3087 3088 3093 3114 3115 3123 3197 3203 3207 3226 3243 3298 3305 3349 3356 3366 3389 3391 3617 3626 3670 3772 4028 4045 4048 4063 4128 4134 4244 4245 4260 4271 4296 4345 4366 4382 4402 4530 4555 4557 4607 4614 4623 4723 4727 4745 4776 4801 4802 4805 4807 4825 4826 4828 4862 4868 4888 4940 4952 4964 5045 5059 5078 5096 5112 5180 5204 5212 5213 5237 5240 5250 5296 5351 5375 5493 5497 5604 5605 5615 5651 5689 5691 5699 5731 5736 5758 5824 5874 5879 5881 5893 5922 5944 5977 6014 6076 6094 6108 6110 6125 6131 6155 6200 6251 6258 6260 6270 6276 6311 6313 6326 6358 6379 6435 6500 6501 6518 6573 6630 6638 6675

**完成：** 2026-12-31 rel-pm
