#!/usr/bin/env -S python3 -I
"""ommd 與 Claude Code 平常工作的耗時記錄與比較（使用者 2026-12-27：「邊記錄平常工作的使用時間，這樣才能有效看到結果」）。

不在 agent 內加任何東西，只讀既有紀錄，每張 swe 任務（worktree 名 <ID>-swe-<n>）一筆：
  Claude Code  ~/.claude/projects/*/<session>.jsonl 的時間戳：相鄰兩個事件的間隔，後者是模型回覆 → 模型；後者是工具結果 → 工具；後者是新提示 → 閒置（不計）。
  ommd         ~/.moda/sessions/<id>.messages.jsonl 的 usage.api_duration_ms 合計 → 模型；patrol.log `[ommd-report] <pane> → working` 到下一筆非 working
               的時間（限該 session 期間）→ 工作時間；工具＝工作－模型（含 ommd 自身開銷）。訊息檔沒有時間戳，只能這樣算。
  工作時間＝模型＋工具，不含閒置；重開、換版、退回修正的多個 session 加總在同一任務。
  PR           gh pr list 的 head 分支對應 PR 編號、狀態。

用法：work_time.py collect [--root R] [--every 秒] [--all]   更新 ~/.local/state/oh-my-moda/work-time.jsonl（同任務同 agent 覆寫；預設只看 2 天內動過的 session）
      work_time.py report [--days N] [--list]                 比較表；--list 逐任務列出
  只比同一個模型：同一任務換過模型者記為 mixed，不列入。每邊不到 MIN_N 張時註明樣本不足。
輸出最後一行：`WORK-TIME OK <筆數>`｜`WORK-TIME SKIP <原因>`；exit 0。推進器每 15 分鐘背景執行 collect（ommd 的模型名稱只能從執行中的命令列取得，每小時一次會漏掉 25 分鐘的短任務）。
"""
import argparse
import json
import os
import re
import statistics
import subprocess
import sys
import time
from datetime import datetime
from pathlib import Path

HOME = Path(os.environ.get("HOME", "/nonexistent"))
STORE = HOME / ".local/state/oh-my-moda/work-time.jsonl"
BRANCH_RE = re.compile(r"-wt/([A-Za-z0-9._-]+-swe-\d+)(?:/|$)")
MIN_N = 5
RECENT = 2 * 86400


def rows(path):
    with open(path, encoding="utf-8", errors="replace") as f:
        for line in f:
            try:
                d = json.loads(line)
            except ValueError:
                continue   # 寫到一半的最後一行
            if isinstance(d, dict):
                yield d


def epoch(ts):
    """ISO 字串 → epoch；數字（goal 事件）→ 直接回傳；無法解析 → None。"""
    if isinstance(ts, (int, float)):
        return float(ts)
    if isinstance(ts, str):
        try:
            return datetime.fromisoformat(ts.replace("Z", "+00:00")).timestamp()
        except ValueError:
            return None
    return None


def claude_session(path):
    """→ dict（branch、start、end、model_s、tool_s、calls、tools、out、models）｜None。"""
    prev, r = None, dict(branch="", start=0, end=0, model_s=0.0, tool_s=0.0, calls=0, tools=0, out=0, models=set(), ts_method="legacy")
    seen = set()
    for d in rows(path):
        if d.get("type") not in ("assistant", "user") or d.get("isSidechain") or not d.get("timestamp"):
            continue
        t, msg = epoch(d["timestamp"]), d.get("message") or {}
        m = BRANCH_RE.search(d.get("cwd") or "")
        r["branch"] = r["branch"] or (m.group(1) if m else "")
        r["start"] = r["start"] or t
        gap = max(0.0, t - prev) if prev else 0.0
        if d["type"] == "assistant":
            if msg.get("model") != "<synthetic>":
                r["models"].add(msg.get("model"))
                r["model_s"] += gap
                if msg.get("id") not in seen:   # 一次回覆拆成多行（thinking／text／tool_use），用量重複
                    seen.add(msg.get("id"))
                    r["calls"] += 1
                    r["out"] += (msg.get("usage") or {}).get("output_tokens") or 0
        else:
            body = msg.get("content")
            n = sum(1 for x in body if isinstance(x, dict) and x.get("type") == "tool_result") if isinstance(body, list) else 0
            r["tools"] += n
            r["tool_s"] += gap if n else 0.0
        prev = r["end"] = t
    return r if r["branch"] and r["calls"] else None


def working_spans(log):
    """patrol.log 的 ommd-report → [(起, 迄)]；最後仍在 working → 迄＝現在。"""
    spans, start = [], None
    try:
        text = Path(log).read_text(encoding="utf-8", errors="replace")
    except OSError:
        return spans
    for m in re.finditer(r"(?m)^(\S+ \S+) \[ommd-report\] \S+ → (\w+)", text):
        t = time.mktime(time.strptime(m.group(1), "%Y-%m-%d %H:%M:%S"))
        if m.group(2) == "working":
            start = start or t
        elif start:
            spans.append((start, t))
            start = None
    return spans + ([(start, time.time())] if start else [])


def overlap(spans, a, b):
    return sum(max(0.0, min(e, b) - max(s, a)) for s, e in spans)


def ommd_model(sid):
    """執行中的 ommd 命令列 --model；沒在執行 → ""（保留先前記到的值）。"""
    for p in Path("/proc").glob("[0-9]*/cmdline"):
        try:
            argv = p.read_bytes().decode(errors="replace").split("\0")
        except OSError:
            continue
        if sid in argv and "--model" in argv:
            return argv[argv.index("--model") + 1]
    return ""


def ommd_sessions(sessions, log, since):
    metas = []
    for p in sessions.glob("*.json"):
        if p.stat().st_mtime < since:
            continue
        try:
            d = json.loads(p.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            continue
        m = BRANCH_RE.search((d.get("cwd") or "") + "/") if isinstance(d, dict) else None
        if m and d.get("task") and d.get("name") == d["task"]:   # swe-ommd 分頁以 --name/--task 啟動；cargo test 在同一 worktree 起的 ommd 有 task 無 name
            metas.append((d.get("created_unix") or 0, d.get("last_used_unix") or 0, p, m.group(1)))
    metas.sort()
    spans, out = working_spans(log), []
    for i, (a, used, p, branch) in enumerate(metas):
        end = metas[i + 1][0] if i + 1 < len(metas) else time.time()
        r = dict(branch=branch, start=a, end=used, model_s=0.0, tool_s=0.0, calls=0, tools=0, out=0, models={ommd_model(p.stem)} - {""})
        msgs = p.with_name(p.stem + ".messages.jsonl")
        if not msgs.is_file():
            out.append(r)
            continue
        rows_list = list(rows(msgs))
        has_ts = any(isinstance(d, dict) and "timestamp" in d for d in rows_list)
        if not has_ts:
            # 舊算法：api_duration_ms ＋ patrol.log overlap（舊紀錄無 timestamp）
            for d in rows_list:
                u = d.get("usage") or {}
                if d.get("type") == "assistant":
                    r["calls"] += 1
                    r["model_s"] += (u.get("api_duration_ms") or 0) / 1000
                    r["out"] += u.get("output_tokens") or 0
                r["tools"] += d.get("type") == "tool_result"
            r["tool_s"] = max(0.0, overlap(spans, a, end) - r["model_s"])
            r["ts_method"] = "legacy"
        else:
            # 新算法：用 messages.jsonl 的 timestamp 相鄰間隔計算（D-334）
            prev, seen = None, set()
            for d in rows_list:
                if not isinstance(d, dict):
                    continue
                t = epoch(d.get("timestamp"))
                if t is None:
                    continue  # goal 事件（數字 timestamp）等無法解析的行，不參與間隔
                typ = d.get("type")
                gap = max(0.0, t - prev) if prev else 0.0
                if typ == "assistant":
                    msg = d.get("message") or {}
                    u = d.get("usage") or {}
                    model = msg.get("model") or ""
                    if model != "<synthetic>":
                        r["models"].add(model)
                        r["model_s"] += gap
                    if msg.get("id") not in seen:   # 一次回覆拆成多行（thinking／text／tool_use），用量重複
                        seen.add(msg.get("id"))
                        r["calls"] += 1
                        r["out"] += u.get("output_tokens") or 0
                elif typ == "tool_result":
                    r["tools"] += 1
                    r["tool_s"] += gap
                # user / injected / request_usage / compact_*：只更新 prev，不計入耗時
                prev = t
            r["tool_s"] = max(0.0, r["tool_s"])
            r["ts_method"] = "timestamp"
        if r["calls"]:
            out.append(r)
    return out


def prs():
    try:
        p = subprocess.run(["gh", "pr", "list", "--state", "all", "--limit", "400", "--json", "number,state,headRefName", "-R", "wusung/oh-my-moda"],
                           capture_output=True, text=True, timeout=60)
        return {x["headRefName"]: (x["number"], x["state"]) for x in reversed(json.loads(p.stdout))}   # 同分支多張取最新
    except (OSError, ValueError, subprocess.TimeoutExpired):
        return {}


def load():
    return {(d["agent"], d["task"]): d for d in rows(STORE)} if STORE.is_file() else {}


def merge(agent, sess):
    """同任務的多個 session 加總。"""
    out = {}
    for r in sess:
        o = out.setdefault(r["branch"], dict(agent=agent, task=r["branch"], start=r["start"], end=r["end"], sessions=0,
                                             model_s=0.0, tool_s=0.0, calls=0, tools=0, out=0, models=set(), ts_methods=set()))
        o["start"], o["end"] = min(o["start"], r["start"]), max(o["end"], r["end"])
        o["sessions"] += 1
        o["models"] |= r["models"]
        o["ts_methods"].add(r.get("ts_method", "legacy"))
        for k in ("model_s", "tool_s", "calls", "tools", "out"):
            o[k] += r[k]
    # 同一任務若混用兩種算法，ts_method 標示為 mixed
    for o in out.values():
        methods = o.pop("ts_methods")
        o["ts_method"] = "mixed" if len(methods) > 1 else next(iter(methods), "legacy")
    return out


def collect(a):
    if a.every and STORE.is_file() and time.time() - STORE.stat().st_mtime < a.every:
        return "SKIP 未到間隔"
    since = 0 if a.all else time.time() - RECENT
    files = [p for p in (HOME / ".claude/projects").glob("*-wt-*-swe-*/*.jsonl")]
    fresh = {p.parent for p in files if p.stat().st_mtime >= since}   # 任務有新動靜 → 該任務的 session 全部重算，加總才完整
    found = merge("claude", filter(None, (claude_session(p) for p in files if p.parent in fresh)))
    ommd = merge("ommd", ommd_sessions(HOME / ".moda/sessions", Path(a.root) / "docs/coordination/patrol.log", since))
    old, pr = load(), prs()
    for agent, group in (("claude", found), ("ommd", ommd)):
        for task, o in group.items():
            was = old.get((agent, task), {})
            models = o.pop("models") or ({was["model"]} if was.get("model") else set())
            o["model"] = "mixed" if len(models) > 1 else next(iter(models), "")
            old[(agent, task)] = {**o, "model_s": round(o["model_s"]), "tool_s": round(o["tool_s"])}
    for (_, task), o in old.items():
        o["pr"], o["pr_state"] = pr.get(task, (o.get("pr"), o.get("pr_state", "")))
    STORE.parent.mkdir(parents=True, exist_ok=True)
    tmp = STORE.with_suffix(".tmp")
    tmp.write_text("".join(json.dumps(o, ensure_ascii=False) + "\n" for o in sorted(old.values(), key=lambda x: x["start"])), encoding="utf-8")
    tmp.replace(STORE)
    return f"OK {len(old)}"


def med(xs):
    return statistics.median(xs) if xs else 0.0


def report(a):
    data = [o for o in load().values() if o["start"] >= time.time() - a.days * 86400]
    models = sorted({o["model"] for o in data if o["agent"] == "ommd" and o["model"] not in ("", "mixed")})
    print("| 算法 | 模型 | agent | 任務數 | 已開 PR | 已合併 | 工作時間中位數（分） | 模型（分） | 工具與其他（分） | 每次模型呼叫（秒） | 每次工具（秒） |")
    print("|---|---|---|---|---|---|---|---|---|---|---|")
    for model in models:
        for method in ("timestamp", "legacy"):
            for agent in ("ommd", "claude"):
                g = [o for o in data if o["agent"] == agent and o["model"] == model and o.get("ts_method") == method]
                if not g:
                    continue
                done = [o for o in g if o.get("pr")]
                calls, tools = sum(o["calls"] for o in done), sum(o["tools"] for o in done)
                t = [med([o["model_s"] + o["tool_s"] for o in done]), med([o["model_s"] for o in done]), med([o["tool_s"] for o in done])]
                cells = [f"{x / 60:.0f}" for x in t] if done else ["—"] * 3
                cells += [f"{sum(o['model_s'] for o in done) / calls:.1f}" if calls else "—", f"{sum(o['tool_s'] for o in done) / tools:.1f}" if tools else "—"]
                few = "（樣本不足）" if len(done) < MIN_N else ""
                print(f"| {method} | {model} | {agent} | {len(g)}{few} | {len(done)} | {sum(o.get('pr_state') == 'MERGED' for o in done)} | " + " | ".join(cells) + " |")
    if a.list:
        for o in sorted(data, key=lambda x: x["start"]):
            print(f"{o['agent']}\t{o['task']}\t{o['model']}\t{o.get('ts_method','legacy')}\t模型 {o['model_s'] / 60:.0f} 分\t工具與其他 {o['tool_s'] / 60:.0f} 分\t呼叫 {o['calls']}\t工具 {o['tools']}\tPR {o.get('pr') or '—'} {o.get('pr_state') or ''}")
    return f"OK {len(data)}"


def main(argv=None):
    ap = argparse.ArgumentParser(description="ommd 與 Claude Code 平常工作的耗時")
    sub = ap.add_subparsers(dest="cmd", required=True)
    c = sub.add_parser("collect")
    c.add_argument("--root", default="/home/ubuntu/Workspace/oh-my-moda")
    c.add_argument("--every", type=int, default=0)
    c.add_argument("--all", action="store_true")
    r = sub.add_parser("report")
    r.add_argument("--days", type=int, default=30)
    r.add_argument("--list", action="store_true")
    a = ap.parse_args(argv)
    print("WORK-TIME " + (collect(a) if a.cmd == "collect" else report(a)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
