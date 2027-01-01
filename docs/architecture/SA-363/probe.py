#!/usr/bin/env -S python3 -I
"""SA-363 OQ-1：moda 端點是否接受圖片。經 scripts/py/moda_env.py 執行，金鑰只讀環境變數、不輸出。

用法：probe.py list              列出模型與能力欄位（不送圖片）
      probe.py run <model>...    每個模型最多 5 次請求
圖片由本腳本產生（64x64 純色 PNG）。結果寫到本目錄 result-<model>.json。
"""
import base64
import json
import os
import struct
import sys
import time
import urllib.error
import urllib.request
import zlib
from pathlib import Path

BASE = "http://127.0.0.1:4000"
TOKEN = os.environ.get("OMMD_AUTH_TOKEN", "")
HERE = Path(__file__).resolve().parent
ASK = "What is the color of the image? Answer with one English word."
OPENER = urllib.request.build_opener(urllib.request.ProxyHandler({}))  # 金鑰只送本機


def png(rgb, size=64):
    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

    raw = b"".join(b"\x00" + bytes(rgb) * size for _ in range(size))
    head = struct.pack(">IIBBBBB", size, size, 8, 2, 0, 0, 0)
    return base64.b64encode(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", head) + chunk(b"IDAT", zlib.compress(raw)) + chunk(b"IEND", b"")).decode()


RED, BLUE = png((255, 0, 0)), png((0, 0, 255))


def scrub(text):
    return text.replace(TOKEN, "***") if TOKEN else text


def call(path, body=None):
    headers = {"Authorization": f"Bearer {TOKEN}", "Content-Type": "application/json", "anthropic-version": "2023-06-01"}
    data = None if body is None else json.dumps(body).encode()
    try:
        with OPENER.open(urllib.request.Request(BASE + path, data=data, headers=headers), timeout=90) as res:
            return res.status, scrub(res.read(2_000_000).decode("utf-8", "replace"))
    except urllib.error.HTTPError as err:
        return err.code, scrub(err.read(4000).decode("utf-8", "replace"))
    except (urllib.error.URLError, TimeoutError, OSError) as err:
        return 0, scrub(f"{type(err).__name__}: {err}")[:500]


def source(data):
    return {"type": "image", "source": {"type": "base64", "media_type": "image/png", "data": data}}


def messages_user(model, data):
    content = [{"type": "text", "text": ASK}] + ([source(data)] if data else [])
    return "/v1/messages", {"model": model, "max_tokens": 600, "messages": [{"role": "user", "content": content}]}


def messages_tool_result(model, data):
    tool = {"name": "read", "description": "Read a file", "input_schema": {"type": "object", "properties": {"path": {"type": "string"}}}}
    msgs = [
        {"role": "user", "content": "Call read on a.png, then tell me the color of the image with one English word."},
        {"role": "assistant", "content": [{"type": "tool_use", "id": "toolu_probe1", "name": "read", "input": {"path": "a.png"}}]},
        {"role": "user", "content": [{"type": "tool_result", "tool_use_id": "toolu_probe1", "content": [{"type": "text", "text": "image a.png"}, source(data)]}]},
    ]
    return "/v1/messages", {"model": model, "max_tokens": 600, "tools": [tool], "messages": msgs}


def chat_user(model, data):
    content = [{"type": "text", "text": ASK}, {"type": "image_url", "image_url": {"url": f"data:image/png;base64,{data}"}}]
    return "/v1/chat/completions", {"model": model, "max_tokens": 600, "messages": [{"role": "user", "content": content}]}


CASES = [
    ("messages_user_red", "red", lambda m: messages_user(m, RED)),
    ("messages_user_blue", "blue", lambda m: messages_user(m, BLUE)),
    ("messages_tool_result_blue", "blue", lambda m: messages_tool_result(m, BLUE)),
    ("chat_user_red", "red", lambda m: chat_user(m, RED)),
    ("messages_no_image", None, lambda m: messages_user(m, None)),
]


def answer(raw):
    try:
        obj = json.loads(raw)
    except ValueError:
        return ""
    if "choices" in obj:
        return (obj["choices"][0].get("message") or {}).get("content") or ""
    return " ".join(b.get("text", "") for b in obj.get("content") or [] if b.get("type") == "text")


def run(model):
    rows = []
    for name, expected, build in CASES:
        path, body = build(model)
        status, raw = call(path, body)
        text = answer(raw).strip()
        rows.append({"case": name, "path": path, "status": status, "expected": expected, "answer": text[-200:],
                     "correct": bool(expected) and status == 200 and expected in text.lower(),
                     "error": None if status == 200 else raw[:600]})
        print(f"{model}\t{name}\tHTTP {status}\tcorrect={rows[-1]['correct']}\t{text[-60:]!r}")
        if status != 200:
            print("    " + raw[:300].replace("\n", " "))
    out = HERE / f"result-{model.replace('/', '_')}.json"
    out.write_text(json.dumps({"model": model, "requests": len(rows), "rows": rows}, ensure_ascii=False, indent=1) + "\n")


def retry(model):
    """lead 2027-01-01 准許的追加 2 次：先帶圖、再不帶圖。"""
    rows = []
    for name, data in (("retry_messages_user_red", RED), ("retry_messages_no_image", None)):
        path, body = messages_user(model, data)
        status, raw = call(path, body)
        rows.append({"case": name, "status": status, "at": time.strftime("%FT%TZ", time.gmtime()),
                     "answer": answer(raw).strip()[-200:], "error": None if status == 200 else raw[:600]})
        print(f"{model}\t{name}\t{rows[-1]['at']}\tHTTP {status}\t{rows[-1]['answer'][-60:]!r}\t{(rows[-1]['error'] or '')[:200]}")
    out = HERE / f"retry-{model.replace('/', '_')}.json"
    out.write_text(json.dumps({"model": model, "rows": rows}, ensure_ascii=False, indent=1) + "\n")


def listing():
    for path in ("/v1/models", "/model/info"):
        status, raw = call(path)
        print(f"== {path} HTTP {status}")
        try:
            data = json.loads(raw).get("data", [])
        except ValueError:
            print(raw[:300])
            continue
        rows = []
        for item in data:
            info = item.get("model_info") or {}
            keep = {k: v for k, v in info.items() if "vision" in k or "modal" in k or k in ("mode", "max_input_tokens")}
            rows.append({"id": item.get("id") or item.get("model_name"), "keys": sorted(item), "capability": keep})
            print(rows[-1]["id"], rows[-1]["keys"] if path == "/v1/models" else keep)
        (HERE / f"models{path.replace('/', '_')}.json").write_text(json.dumps({"status": status, "rows": rows}, indent=1) + "\n")


if __name__ == "__main__":
    if not TOKEN:
        sys.exit("沒有 OMMD_AUTH_TOKEN；請經 moda_env.py 執行")
    if sys.argv[1:2] == ["list"]:
        listing()
    elif sys.argv[1:2] == ["retry"]:
        retry(sys.argv[2])
    else:
        for name in sys.argv[2:]:
            run(name)
