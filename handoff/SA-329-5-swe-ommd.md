# SA-329-5（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-329 第五步：引用內容的總量上限（REQ-301 FR-301-13）。接續 SA-329-4-swe-ommd 的 e09a91b61。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-5-swe-ommd`（分支 `SA-329-5-swe-ommd`，已建好）。

## 需求
- 附上後估計超過模型的上下文上限時，不送請求，回傳 `Prompt is too long` 與已讀的合計大小。
- 這則訊息不寫入會話，之後仍可正常對話。
- 讀取時累計大小，超過上限就停止。
- 模型沒有回報上限時不限制合計。
- 不做：互動模式保留輸入文字、記憶檔。

## 規則
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 用 Write 建立新檔時，內容直接換行，不要把換行寫成兩個字元；寫完用 `wc -l` 確認不是 1 行。
- 雙引號前面不要加任何字元；本單的程式碼沒有跳脫字元。
- 指令或 Edit 沒有效果時，先逐字核對自己抄的內容與本單是否相同，不要假設本單寫錯。
- 同一個檔案有多處修改時，依編號逐一用 Edit 完成，不要合併，也不要整檔重寫；新內容要抄到最後一行。
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 8 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-5-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/tests/sa329_total_limit.rs`
```
//! SA-329（REQ-301 FR-301-13）：引用的檔案超過模型的上下文上限時，不送請求，也不寫入會話。
use futures::Stream;
use oh_my_moda_agent::Agent;
use oh_my_moda_agent::history::{HistoryEntry, HistoryRecorder, read_history};
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use serde_json::Value;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

/// 上下文上限 100,000 tokens；記下收到的請求。
struct Small(Arc<Mutex<Vec<String>>>);

#[async_trait::async_trait]
impl Model for Small {
    async fn generate(&self, prompt: &str, _tools: Option<Vec<Value>>) -> Result<Generation, anyhow::Error> {
        self.0.lock().unwrap().push(prompt.to_string());
        Ok(Generation { thinking: Vec::new(), usage: None, text: "ok".into(), tool_calls: Vec::new() })
    }

    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> anyhow::Result<Pin<Box<dyn Stream<Item = anyhow::Result<GenerationChunk>> + Send>>> {
        anyhow::bail!("this test does not stream")
    }

    async fn context_window(&self) -> Option<u32> {
        Some(100_000)
    }
}

#[tokio::test]
async fn too_many_files_are_refused_before_anything_is_recorded() {
    let dir = tempfile::tempdir().unwrap();
    // SAFETY: 本測試檔只有一個測試，沒有其他執行緒讀寫環境變數。
    unsafe {
        std::env::set_var("HOME", dir.path());
        std::env::set_var("OMMD_MEMORY_DIR", dir.path().join("memory"));
    }
    // 每個檔案約 15,000 tokens，單獨都在 Read 的上限之內。
    let mut mentions = Vec::new();
    for n in 0..10 {
        let file = dir.path().join(format!("f{n}"));
        std::fs::write(&file, "word ".repeat(12_000)).unwrap();
        mentions.push(format!("@{}", file.display()));
    }
    let path = dir.path().join("s.messages.jsonl");
    let sent = Arc::new(Mutex::new(Vec::new()));
    let mut agent = Agent::new(Arc::new(Small(sent.clone())), Arc::new(Default::default()));
    agent.history_recorder = Some(HistoryRecorder::open(path.clone(), Vec::new()));

    let error = agent.run_messages(vec![mentions.join(" ")], None).await.unwrap_err();
    assert!(error.to_string().starts_with("Prompt is too long"), "{error}");
    assert!(sent.lock().unwrap().is_empty());

    agent.run_messages(vec![mentions[0].clone()], None).await.unwrap();
    assert_eq!(sent.lock().unwrap().len(), 1);
    let entries = read_history(&path).unwrap();
    assert!(matches!(&entries[0], HistoryEntry::User { text } if *text == mentions[0]), "{:?}", entries[0]);
    assert!(matches!(&entries[1], HistoryEntry::Injected { text } if text.contains("word word")));
}
```

## 步驟 2：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-5-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/mentions/collect.rs`（7 處，用 Edit）

1. 舊：
```
use super::{Places, find};
```
新：
```
use super::{Places, find};
use crate::history::tokens_for_chars;
```

2. 舊：
```
#[derive(Debug)]
pub struct Collected {
```
新：
```
/// 大小上限，單位是 token。
pub struct Limits {
    /// 單一檔案。
    pub file: u64,
    /// 附上內容的合計。
    pub total: u64,
}

#[derive(Debug)]
pub struct Collected {
```

3. 舊：
```
    pub total: usize,
}
```
新：
```
    pub total: usize,
    /// `attached` 的估計大小。
    pub tokens: u64,
}
```

4. 舊：
```
pub fn collect(text: &str, places: &Places, access: &Access, max_tokens: u64) -> Collected {
```
新：
```
/// 合計超過上限時立刻停止讀取並回傳錯誤，不會先讀完全部檔案。
pub fn collect(text: &str, places: &Places, access: &Access, limits: &Limits) -> anyhow::Result<Collected> {
```

5. 舊：
```
skipped: Vec::new(), total: found.total };
```
新：
```
skipped: Vec::new(), total: found.total, tokens: 0 };
```

6. 舊：
```
        match attach(&mention, max_tokens, &|path| access.visible(path)) {
            Ok(text) => out.attached.push(text),
```
新：
```
        match attach(&mention, limits.file, &|path| access.visible(path)) {
            Ok(text) => {
                out.tokens += tokens_for_chars(text.chars().count() as u64);
                out.attached.push(text);
                if out.tokens > limits.total {
                    let kb = out.attached.iter().map(String::len).sum::<usize>() / 1024;
                    anyhow::bail!("Prompt is too long: the first {} files referenced with @ already add {kb} KB", out.attached.len());
                }
            }
```

7. 舊：
```
    }
    out
}
```
新：
```
    }
    Ok(out)
}
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-5-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/mentions/collect/tests.rs`（2 處，用 Edit）

1. 舊：
```
use super::{BLOCKED, Collected, collect};
```
新：
```
use super::{BLOCKED, Collected, Limits, collect};
```

2. 舊：
```
    collect(text, &places, &Access::new(permissions, &places, None), 1000)
}
```
新：
```
    collect(text, &places, &Access::new(permissions, &places, None), &Limits { file: 1000, total: 1000 }).unwrap()
}

#[test]
fn stops_when_the_total_is_exceeded() {
    let dir = project();
    let permissions = PermissionsSettings::default();
    let places = Places { cwd: dir.path(), home: None };
    let access = Access::new(&permissions, &places, None);
    let error = collect("@a.txt @sec.txt", &places, &access, &Limits { file: 1000, total: 1 }).unwrap_err().to_string();
    assert!(error.starts_with("Prompt is too long: the first 1 files"), "{error}");
}
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-5-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_/mention_files.rs`（5 處，用 Edit）

1. 舊：
```
use crate::history::HistoryEntry;
```
新：
```
use crate::history::tokens_for_chars;
```

2. 舊：
```
use crate::mentions::collect::collect;
```
新：
```
use crate::mentions::collect::{Limits, collect};
```

3. 舊：
```
    /// 附上的內容寫入會話紀錄，恢復後不重新讀檔。原訊息已由呼叫端加入，不修改。
    pub(super) fn attach_mentions(&self, messages: &mut Vec<Generation>, texts: &[String]) {
        if !self.expand_mentions || !texts.iter().any(|text| text.contains('@')) {
            return;
        }
```
新：
```
    /// 讀取 `texts` 引用的檔案，回傳要附上的文字。`messages` 是已有的對話；加上後超過模型的上下文上限時
    /// 回傳錯誤。在訊息寫入會話之前呼叫，失敗的訊息才不會留在會話中。
    pub(super) async fn read_mentions(&self, messages: &[Generation], texts: &[String]) -> anyhow::Result<Vec<String>> {
        if !self.expand_mentions || !texts.iter().any(|text| text.contains('@')) {
            return Ok(Vec::new());
        }
        let window = self.model.context_window().await;
        let said = messages.iter().map(|message| &message.text).chain(texts);
        let used = tokens_for_chars(said.map(|text| text.chars().count() as u64).sum());
        let mut room = window.map_or(u64::MAX, |window| u64::from(window).saturating_sub(used));
        let mut attached = Vec::new();
```

4. 舊：
```
            let found = collect(text, &places, &access, max_tokens);
            for text in found.attached {
                let entry = HistoryEntry::Injected { text };
                messages.push(entry.to_generation());
                self.record_history(entry);
            }
```
新：
```
            let found = collect(text, &places, &access, &Limits { file: max_tokens, total: room })?;
            room -= found.tokens;
            attached.extend(found.attached);
```

5. 舊：
```
of {} @ references were processed", found.total);
            }
        }
    }
```
新：
```
of {} @ references were processed", found.total);
            }
        }
        Ok(attached)
    }
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-5-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_/user_messages.rs`（2 處，用 Edit）

1. 舊：
```
    /// 回合開始：先放 `earlier_prompts`，最後是 `prompt`。
    pub(super) fn start_user_turn(&mut self, messages: &mut Vec<Generation>, prompt: String) {
```
新：
```
    /// 回合開始：先放 `earlier_prompts`，再放 `prompt`，最後是引用的檔案內容（寫入會話，恢復後不重新讀檔）。
    pub(super) async fn start_user_turn(&mut self, messages: &mut Vec<Generation>, prompt: String) -> anyhow::Result<()> {
```

2. 舊：
```
        for text in &texts {
            self.push_user_message(messages, text.clone());
        }
        self.attach_mentions(messages, &texts);
```
新：
```
        let attached = self.read_mentions(messages, &texts).await?;
        for text in texts {
            self.push_user_message(messages, text);
        }
        for text in attached {
            let entry = HistoryEntry::Injected { text };
            messages.push(entry.to_generation());
            self.record_history(entry);
        }
        Ok(())
```

## 步驟 6：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-5-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs`（1 處，用 Edit）

1. 舊：
```
        self.start_user_turn(&mut messages, prompt);
```
新：
```
        self.start_user_turn(&mut messages, prompt).await?;
```

## 步驟 7：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-5-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_/streaming.rs`（1 處，用 Edit）

1. 舊：
```
        self.start_user_turn(&mut messages, prompt.clone());
```
新：
```
        self.start_user_turn(&mut messages, prompt.clone()).await?;
```

## 步驟 8：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 's#(檔案不附，訊息照常送出。)#$1附上後超過模型的上下文上限時，訊息不送出，並顯示 `Prompt is too long`。#' /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-5-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-5-swe-ommd diff --stat docs/usage.md`，應為 1 行修改。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 9：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-5-swe-ommd status --short`（應為 7 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-5-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-5-swe-ommd commit -m 'SA-329: 限制 @路徑 附上內容的總量（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-5-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-5-swe-ommd show --stat HEAD`（應為 8 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-329-5-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

8e7e6ba1bf0d7e4ddc2bd3ff3204ede8b64f7d70
第4項原始輸出：
===STATUS===
===SHOW STAT===
commit 8e7e6ba1bf0d7e4ddc2bd3ff3204ede8b64f7d70
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 18:22:42 2026 +0800

    SA-329: 限制 @路徑 附上內容的總量（試跑）

 docs/usage.md                                      |  2 +-
 oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs    |  2 +-
 .../oh-my-moda-agent/src/loop_/mention_files.rs    | 26 +++++----
 .../crates/oh-my-moda-agent/src/loop_/streaming.rs |  2 +-
 .../oh-my-moda-agent/src/loop_/user_messages.rs    | 16 ++++--
 .../oh-my-moda-agent/src/mentions/collect.rs       | 29 ++++++++--
 .../oh-my-moda-agent/src/mentions/collect/tests.rs | 14 ++++-
 .../crates/oh-my-moda-agent/tests/sa329_total_limit.rs | 62 ++++++++++++++++++++++
 8 files changed, 127 insertions(+), 26 deletions(-)

未跑測試
