#!/usr/bin/env -S python3 -I
"""審查分頁狀態檔 .review-started 的讀寫（純標準庫；pr_lib、review_slots、review_start、review_next 共用）。

格式（2026-12-24 多分頁）：每行一個審查分頁，`<n> <head 40 位> <pane|-> <epoch> <對象>`（對象＝批次 ID 或 pr/<slug>）。
  - 舊格式（單一分頁，一行）就是合法的多分頁格式，讀取不需遷移；寫入一律整檔重寫（tmp＋os.replace，讀者永遠看到完整檔）。
  - pane 為 - ＝預留中（建立 tab 前），STARTING_MAX 秒內視為佔位，之後視為失效。
鎖：.review-started.lock（flock，LOCK_EX）；所有「讀—判斷—寫」都在鎖內做（review_slots.py）。
fail closed：檔案存在但讀不到、或某行格式不符 → StateError；呼叫者不得在此狀態下開新分頁。檔案不存在 → 沒有分頁（空狀態）。
上限：REVIEW_CAP（預設 3，最小 0）；同一 PR 同一 head 只能有一筆。
"""
import fcntl
import os
import re
import time
from collections import namedtuple
from contextlib import contextmanager

CAP_DEFAULT = 3
STARTING_MAX = 300          # pane 為 - 的預留紀錄超過此秒數視為失效（同舊 review_running 的 300 秒）
LOCK_WAIT = 10              # 取鎖最多等秒數；逾時 → StateError（fail closed）
HEAD_RE = re.compile(r"[0-9a-f]{40}")

Rec = namedtuple("Rec", "n head pane epoch who")   # 索引相容舊 read_rec 的 list 用法：rec[0]=n、rec[1]=head、rec[2]=pane、rec[3]=epoch、rec[4]=who


class StateError(Exception):
    """分頁狀態讀不到或格式不符（fail closed：不開新分頁）。"""


def cap():
    v = (os.environ.get("REVIEW_CAP") or "").strip()
    if not v:
        return CAP_DEFAULT
    try:
        return max(0, int(v))
    except ValueError:
        return CAP_DEFAULT


def parse(text):
    recs = []
    for ln in text.splitlines():
        if not ln.strip():
            continue
        f = ln.split()
        if len(f) < 4 or not f[0].isdigit() or not HEAD_RE.fullmatch(f[1]) or not f[3].isdigit():
            raise StateError(f"格式不符：{ln[:80]}")
        recs.append(Rec(f[0], f[1], f[2], int(f[3]), " ".join(f[4:])))
    return recs


def read(path):
    """→ [Rec]；檔案不存在 → []；讀不到或格式不符 → StateError。"""
    try:
        text = path.read_text(encoding="utf-8")
    except FileNotFoundError:
        return []
    except (OSError, UnicodeDecodeError) as e:
        raise StateError(f"讀取失敗：{e}") from e
    return parse(text)


def write(path, recs):
    tmp = path.with_name(path.name + ".tmp")
    body = "".join(" ".join([r.n, r.head, r.pane, str(r.epoch), r.who]).rstrip() + "\n" for r in recs)
    tmp.write_text(body, encoding="utf-8")
    os.replace(tmp, path)


@contextmanager
def locked(lock_path):
    """取 .review-started.lock（flock）；等不到 LOCK_WAIT 秒 → StateError。"""
    lock_path.parent.mkdir(parents=True, exist_ok=True)
    with open(lock_path, "a") as f:
        deadline = time.time() + LOCK_WAIT
        while True:
            try:
                fcntl.flock(f, fcntl.LOCK_EX | fcntl.LOCK_NB)
                break
            except OSError:
                if time.time() >= deadline:
                    raise StateError("取不到 .review-started.lock")
                time.sleep(0.05)
        try:
            yield
        finally:
            fcntl.flock(f, fcntl.LOCK_UN)


def alive(r, panes, now):
    """panes：herdr 的 pane_id 集合；None＝herdr 查不到 → 一律視為佔用（fail closed）。"""
    if r.pane == "-":
        return now - r.epoch < STARTING_MAX
    return panes is None or r.pane in panes


def running(recs, panes, now):
    return [r for r in recs if alive(r, panes, now)]
