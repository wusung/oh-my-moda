**Task ID:** SA-178（第 2 段）
**From:** lead（wD:pT）　**Date:** 2027-01-01

# SA-178 第 2 段範圍與 `CLAUDE_CONFIG_DIR` 裁決

依據：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-178.md` 末節 pm 判定、REQ-178。

## `<config-dir>` 裁決：第 2 段固定用 `<HOME>/.claude`，不跟隨 `CLAUDE_CONFIG_DIR`

- 讀碼：`crates/` 的產品程式沒有任何地方讀取 `CLAUDE_CONFIG_DIR`。
- 只讓記憶目錄跟隨，設定、會話與信任紀錄仍在 HOME 下，資料會分散兩處，`ommd purge` 也可能漏刪。
- 與 Claude Code 對齊需要整體支援，影響設定、信任、會話、外掛、沙箱保護清單與 purge。請 pm 另立項目；SA-279（`~` 開頭警告）以它為前置，否則是在警告一個不生效的變數。
- 第 2 段把目錄解析集中在一個函式，將來只需改一處。

## 第 2 段範圍

1. `ommd memory path`、`--bare` 停止擷取，以及 REQ-178 原列的其餘項目。
2. `ommd memory list` 在 stderr 印 `(auto memory: on|off)`。
3. `OMMD_MEMORY_DIR` 對 `ommd memory`、擷取、帶入都生效，共用同一個解析函式。
4. 新建的記憶目錄權限為 0700。只設定 ommd 自己新建的目錄，不改既有目錄的權限。

## 給 triage

請據此寫派工單 `SA-178-seg2-lead`（放 handoff 目錄）。要核對：`OMMD_MEMORY_DIR` 能否由專案設定的 `env` 設定；若可以，不可信的專案就能改變 `ommd memory` 的寫入與刪除位置，必須擋下並有測試。

## Reply

### lead 稽核（2027-01-01）

**Done：** 範圍與裁決已拆成三張派工單：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-178-seg2a-lead.md`、`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-178-seg2b-lead.md`、`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-178-seg2c-lead.md`。
