#!/usr/bin/env bash
# 驗收腳本 SA-313（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-250-cc-all-tools.md 的 FR-250-01-01～03、AC-250-01-01～02；REQ-294-tool-output-limits.md 的 FR-294-06、AC-294-08）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 做法：127.0.0.1 stub 扮演模型，呼叫 read 工具；工具結果由 ommd 實際產生，腳本只解析 tool_result。
#       續讀案例：stub 讀取第一頁後，依第一頁最後一行的行號＋1 以 offset 續讀，檢查第二頁起頭。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
export HOME="$SB/SA-313-home"; mkdir -p "$HOME"
HERE=$(cd "$(dirname "$0")" && pwd)
python3 -I - "$SB" "$BIN" "$HERE" SA-313 <<'PY'
import sys
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾

def content_of(res):
    """tool_result 內文：read 回 JSON {"content": "..."}；取 content 欄位，失敗則原文。"""
    t = text_of(res.get("content")) if res else ""
    try:
        j = json.loads(t)
        if isinstance(j, dict) and "content" in j:
            return j["content"]
    except Exception:
        pass
    return t

def info(i, msg):
    print("INFO %s %s" % (i, one(msg, 400)), flush=True)

def page_lines(txt):
    return [(int(m.group(1)), m.group(2)) for m in re.finditer(r"(?m)^\s*(\d+)\t(.*)$", txt)]

# ---- AC-250-01-01：offset=5, limit=10 → 第 5～14 行，每行標示實際行號
Case_ = Case("250-1", script([("read", {"path": "f.txt", "offset": 5, "limit": 10})]))
put(Case_.proj + "/f.txt", "".join("L%d\n" % i for i in range(1, 31)))
Case_.run("--permission-mode", "bypassPermissions", "-p", "hi")
res = Case_.results[0] if Case_.results else {}
pl = page_lines(content_of(res))
nums = [n for n, _ in pl]
texts_ok = all(t == "L%d" % n for n, t in pl)
check("AC-250-01-01", nums == list(range(5, 15)) and texts_ok and not res.get("is_error"),
      "read offset=5 limit=10：回傳行號=%s；內文與行號一致=%s；is_error=%s" % (nums, texts_ok, res.get("is_error")))

# ---- AC-250-01-02：不存在的檔案 → 明確錯誤，不崩潰
c2 = Case("250-2", script([("read", {"path": "no-such-file-SA313.txt"})]))
c2.run("--permission-mode", "bypassPermissions", "-p", "hi")
r2 = c2.results[0] if c2.results else {}
err_txt = text_of(r2.get("content"))
check("AC-250-01-02", bool(r2) and bool(r2.get("is_error")) and c2.rc == 0 and "panic" not in (c2.err + c2.out).lower() and err_txt.strip() != "",
      "不存在的檔案：is_error=%s；訊息=%s；rc=%s；未 panic=%s" % (r2.get("is_error"), one(err_txt, 160), c2.rc, "panic" not in (c2.err + c2.out).lower()))

# ---- AC-294-08a：200 KB、超過 25,000 tokens 的文字檔 → 第一頁含 PARTIAL view；依提示的 offset 續讀可取得下一頁
N = 2000                                        # 2000 行 × 100 字元 ≈ 200 KB
big = "".join("%06d %s\n" % (i, "x" * 92) for i in range(1, N + 1))
assert len(big.encode()) >= 200_000

def two_step(path, with_limit=True):
    """第一回合整檔讀取；第二回合依第一頁的提示續讀（offset＋limit，照提示原文）。with_limit=False 只給 offset（診斷用）。"""
    def f(r):
        n = len([1 for m in r["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"])
        if n == 0:
            return {"tool": "read", "input": {"path": path}}
        if n == 1:
            raw = text_of(r["results"][0].get("content"))
            pl = page_lines(content_of(r["results"][0]))
            last = pl[-1][0] if pl else 0
            hint = re.search(r"offset=(\d+)\s+limit=(\d+)", raw)
            inp = {"path": path, "offset": int(hint.group(1)) if hint else last + 1}
            if with_limit and hint:
                inp["limit"] = int(hint.group(2))
            return {"tool": "read", "input": inp}
        return {"text": "STUB-DONE"}
    return f

c3 = Case("294-8a", two_step("big.txt"))
put(c3.proj + "/big.txt", big)
c3.run("--permission-mode", "bypassPermissions", "-p", "hi")
first = c3.results[0] if len(c3.results) > 0 else {}
second = c3.results[1] if len(c3.results) > 1 else {}
first_txt = text_of(first.get("content"))
p1 = page_lines(content_of(first))
p2 = page_lines(content_of(second))
partial = "PARTIAL view" in first_txt
info("AC-294-08a-詳情", "模型請求數=%d；tool_result 數=%d；第二筆（照提示 offset＋limit）=%s" % (len(c3.reqs), len(c3.results), one(text_of(second.get("content")) if second else "", 200)))
c3b = Case("294-8a-off", two_step("big.txt", with_limit=False))
put(c3b.proj + "/big.txt", big)
c3b.run("--permission-mode", "bypassPermissions", "-p", "hi")
info("AC-294-08a-診斷", "只給 offset、未給 limit 續讀：第二筆=%s（FR-294-06 指定範圍後仍超過 token 上限 → 報錯）" % one(text_of(c3b.results[1].get("content")) if len(c3b.results) > 1 else "", 200))
cont_ok = bool(p1) and bool(p2) and p2[0][0] == p1[-1][0] + 1 and p2[0][1].startswith("%06d " % (p1[-1][0] + 1))
check("AC-294-08a", partial and cont_ok and p1[0][0] == 1 and (len(p1) < N) and not first.get("is_error"),
      "200 KB 文字檔不指定範圍：第一頁含 PARTIAL view=%s；第一頁行數=%d（1～%d）；依提示 offset=%s 續讀，第二頁起頭=%s（應為接續行）；is_error=%s"
      % (partial, len(p1), p1[-1][0] if p1 else 0, p1[-1][0] + 1 if p1 else None, p2[0][0] if p2 else None, first.get("is_error")))

# ---- AC-294-08b：300 KB 檔案不指定範圍 → 報錯，提示 offset／limit／Grep
N2 = 3000
big3 = "".join("%06d %s\n" % (i, "y" * 92) for i in range(1, N2 + 1))
c4 = Case("294-8b", script([("read", {"path": "huge.txt"})]))
put(c4.proj + "/huge.txt", big3)
c4.run("--permission-mode", "bypassPermissions", "-p", "hi")
r4 = c4.results[0] if c4.results else {}
t4 = text_of(r4.get("content"))
check("AC-294-08b", bool(r4.get("is_error")) and any(k in t4 for k in ("offset", "limit", "Grep")),
      "300 KB 檔案不指定範圍：is_error=%s；訊息=%s" % (r4.get("is_error"), one(t4, 200)))
finish()
PY
