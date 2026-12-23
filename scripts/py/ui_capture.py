#!/usr/bin/env -S python3 -I
"""終端 UI 黑箱擷取（使用者 2026-12-10：對標 Claude Code 的行為以黑箱觀察取得，不反編譯；後端只用 herdr）。

用法：ui_capture.py --cmd '<指令>' --scenario <情境.json> [--widths 80,120] [--height 40] [--out <目錄>] [--label <名稱>] [--ansi] [--keep-dir]
  每個寬度：建立背景專用 herdr workspace（--no-focus、cwd＝全新空白暫存目錄、label ui-capture-<pid>），
  `pane run` 以 `sh -c 'stty cols <寬> rows <高> && exec <指令>'` 啟動（背景 pane 不隨版面調整 pty，故以 stty 固定），
  依情境送鍵／等畫面／擷取（`pane read --source visible`）；結束一律 `workspace close`。不切換使用者的焦點。
  不放在 wD（避免推進器的 tab 配置檢查與角色 pane 受影響）。
  同一份情境可分別擷取 Claude Code（--cmd claude --label claude-code）與 ommd（--cmd ommd --label ommd），
  再 diff 兩邊的 <out>/<label>/<情境>/<寬度>/<快照>.txt。

情境檔（JSON 陣列，依序執行）：
  {"wait": "<regex>", "timeout": 20}    等畫面出現（herdr pane wait-output；逾時 → 該寬度失敗，留 _timeout 快照）
  {"when": "<regex>", "key": "enter"}   畫面有出現才執行同一步的動作（例：首次進目錄的信任對話框）
  {"text": "<字串>"}                     送出文字（herdr pane send-text），不自動按 Enter
  {"key": "shift+tab"}                   herdr 邏輯鍵名：enter、esc、tab、shift+tab、ctrl+c、ctrl+u、up、down…
  {"sleep": 1.5}                         等待秒數
  {"snap": "<名稱>", "settle": 0.5}      擷取目前畫面（先等 settle 秒讓畫面穩定）
限制（見 reference/scripts.md）：
  - 只擷取畫面上看得到的內容；不讀取被測程式的設定、憑證、提示詞或任何內部資料。不使用外洩或反編譯的原始碼。
  - 遮蔽：email、家目錄、暫存 cwd、主機名、使用者名、UUID；品牌字樣（Claude Code／Claude／Anthropic）換成 <brand>。
    參考檔只供規格與比對，不得直接當 ommd 的輸出文字。
  - 預設情境只操作 UI、不送出提示，不產生模型呼叫。
輸出：每張快照一行 `SNAP <路徑>`、每個寬度一行 `WIDTH <寬>`；
  最後一行 `UI-CAPTURE OK <快照數>`（exit 0）| `UI-CAPTURE FAIL <原因>`（exit 1）| `UI-CAPTURE ERROR <原因>`（exit 2：不在 herdr、情境檔錯）。
"""
import argparse
import json
import os
import re
import shlex
import shutil
import socket
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEFAULT_OUT = ROOT / "docs" / "reference" / "ui"
STEP_KEYS = {"wait", "when", "text", "key", "sleep", "snap"}
BRAND = re.compile(r"Claude Code|Anthropic|Claude")
EMAIL = re.compile(r"[\w.+-]+@[\w-]+(?:\.[\w-]+)+")
UUID = re.compile(r"\b[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}\b", re.I)
HEADER = "# ui_capture 黑箱擷取（只含畫面可見內容；已遮蔽 email／路徑／主機／使用者／UUID／品牌）。參考用，不得直接當 ommd 輸出文字。\n"


class ScenarioError(Exception):
    pass


def load_scenario(path):
    try:
        steps = json.loads(Path(path).read_text(encoding="utf-8"))
    except (OSError, ValueError) as e:
        raise ScenarioError(f"無法讀取情境檔 {path}：{e}")
    if not isinstance(steps, list) or not steps:
        raise ScenarioError("情境檔須為非空 JSON 陣列")
    for i, s in enumerate(steps, 1):
        if not isinstance(s, dict) or not (set(s) & STEP_KEYS):
            raise ScenarioError(f"第 {i} 步缺少動作（{sorted(STEP_KEYS)}）：{s!r}")
        for k in ("wait", "when"):
            if k in s:
                try:
                    re.compile(s[k])
                except re.error as e:
                    raise ScenarioError(f"第 {i} 步 {k} 不是合法 regex：{e}")
        if "snap" in s and not re.fullmatch(r"[A-Za-z0-9._-]{1,60}", str(s["snap"])):
            raise ScenarioError(f"第 {i} 步 snap 名稱只能用英數 ._-：{s['snap']!r}")
    return steps


def redact(text, home=None, tmpdir=None, host=None, user=None):
    home = home or str(Path.home())
    host = socket.gethostname() if host is None else host
    user = (os.environ.get("USER") or Path(home).name) if user is None else user
    if tmpdir:
        text = text.replace(tmpdir, "<cwd>")
    text = text.replace(home, "~")
    text = EMAIL.sub("<email>", text)
    text = UUID.sub("<uuid>", text)
    for word, tag in ((host, "<host>"), (user, "<user>")):
        if word:
            text = re.sub(rf"(?<![\w-]){re.escape(word)}(?![\w-])", tag, text)
    return BRAND.sub("<brand>", text)


def launch_line(width, height, cmd):
    """背景 workspace 的 pane 不會隨版面調整 pty 大小（2026-12-10 實測：未聚焦時 stty size 恆為畫面全寬），
    所以在子 shell 內以 stty 設定欄列後 exec 被測指令；與 pane 所在 shell（fish 等）無關。
    OMMD_TRUST_WORKSPACE=1 只加在這一次啟動（D-114：cwd 是本腳本建立的空白暫存目錄，免信任對話框；其他程式忽略此變數）。"""
    return "env OMMD_TRUST_WORKSPACE=1 sh -c " + shlex.quote(f"stty cols {int(width)} rows {int(height)} && exec {cmd}")


def _herdr(*args, json_out=True, check=True):
    r = subprocess.run(["herdr", *args], capture_output=True, text=True)
    if check and r.returncode != 0:
        raise RuntimeError(f"herdr {' '.join(args[:2])} 失敗：{(r.stderr or r.stdout).strip()[:300]}")
    if json_out:
        return json.loads(r.stdout)
    return r


class Herdr:
    """herdr 後端。run 可注入（測試用假後端）。"""

    def __init__(self, width, height, cwd, cmd, run=_herdr):
        self.run = run
        ws = self.run("workspace", "create", "--cwd", cwd, "--label", f"ui-capture-{os.getpid()}", "--no-focus")
        self.ws = ws["result"]["workspace"]["workspace_id"]
        self.pane = ws["result"]["root_pane"]["pane_id"]
        self.width = width
        try:
            self.run("pane", "run", self.pane, launch_line(width, height, cmd), json_out=False)
        except Exception:
            self.close()
            raise

    def screen(self, ansi=False):
        return self.run("pane", "read", self.pane, "--source", "visible", "--format", "ansi" if ansi else "text", json_out=False, check=False).stdout

    def text(self, s):
        self.run("pane", "send-text", self.pane, s, json_out=False)

    def key(self, k):
        self.run("pane", "send-keys", self.pane, k, json_out=False)

    def wait(self, pattern, timeout):
        r = self.run("pane", "wait-output", self.pane, "--regex", pattern, "--source", "visible", "--timeout", str(int(timeout * 1000)), json_out=False, check=False)
        return r.returncode == 0

    def close(self):
        self.run("workspace", "close", self.ws, json_out=False, check=False)


def write_snap(out_dir, name, text, tmpdir, ansi_text=None):
    out_dir.mkdir(parents=True, exist_ok=True)
    p = out_dir / f"{name}.txt"
    body = "\n".join(line.rstrip() for line in redact(text, tmpdir=tmpdir).splitlines()).rstrip("\n")
    p.write_text(HEADER + body + "\n", encoding="utf-8")
    if ansi_text is not None:
        (out_dir / f"{name}.ansi").write_text(redact(ansi_text, tmpdir=tmpdir), encoding="utf-8")
    print(f"SNAP {p}")
    return p


def run_steps(term, steps, out_dir, tmpdir, ansi=False, sleep=time.sleep):
    """依情境操作 term；回傳 (快照數, 失敗原因或 None)。"""
    n = 0
    for i, s in enumerate(steps, 1):
        if "when" in s and not re.search(s["when"], term.screen()):
            continue
        if "wait" in s and not term.wait(s["wait"], float(s.get("timeout", 20))):
            write_snap(out_dir, f"_timeout-step{i}", term.screen(), tmpdir)
            return n, f"第 {i} 步等不到 /{s['wait']}/"
        if "text" in s:
            term.text(str(s["text"]))
        if "key" in s:
            term.key(str(s["key"]))
        if "sleep" in s:
            sleep(float(s["sleep"]))
        if "snap" in s:
            sleep(float(s.get("settle", 0.5)))
            write_snap(out_dir, s["snap"], term.screen(), tmpdir, term.screen(ansi=True) if ansi else None)
            n += 1
    return n, None


def main(argv=None, backend=Herdr):
    ap = argparse.ArgumentParser()
    ap.add_argument("--cmd", required=True)
    ap.add_argument("--scenario", required=True)
    ap.add_argument("--widths", default="80,120")
    ap.add_argument("--height", type=int, default=40)
    ap.add_argument("--out", default=str(DEFAULT_OUT))
    ap.add_argument("--label", default="")
    ap.add_argument("--ansi", action="store_true")
    ap.add_argument("--keep-dir", action="store_true")
    a = ap.parse_args(argv)
    if backend is Herdr and (os.environ.get("HERDR_ENV") != "1" or not shutil.which("herdr")):
        print("UI-CAPTURE ERROR 不在 herdr 管理的 pane 內（HERDR_ENV≠1）或找不到 herdr")
        return 2
    try:
        steps = load_scenario(a.scenario)
        widths = [int(w) for w in a.widths.split(",") if w.strip()]
    except (ScenarioError, ValueError) as e:
        print(f"UI-CAPTURE ERROR {e}")
        return 2
    label = a.label or re.sub(r"[^A-Za-z0-9._-]", "_", a.cmd.split()[0].rsplit("/", 1)[-1])
    base = Path(a.out) / label / Path(a.scenario).stem
    total, fails = 0, []
    for w in widths:
        tmpdir = tempfile.mkdtemp(prefix="ui-capture-")
        try:
            term = backend(w, a.height, tmpdir, a.cmd)
        except (RuntimeError, ValueError, KeyError, StopIteration) as e:
            fails.append(f"寬度 {w} 無法建立 herdr workspace：{e}")
            shutil.rmtree(tmpdir, ignore_errors=True)
            continue
        try:
            print(f"WIDTH {w}")
            n, why = run_steps(term, steps, base / str(term.width), tmpdir, a.ansi)
            total += n
            if why:
                fails.append(f"寬度 {w}：{why}")
        finally:
            term.close()
            if not a.keep_dir:
                shutil.rmtree(tmpdir, ignore_errors=True)
    if fails:
        print(f"UI-CAPTURE FAIL {'；'.join(fails)}")
        return 1
    print(f"UI-CAPTURE OK {total}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
