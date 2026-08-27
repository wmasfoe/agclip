from __future__ import annotations

import json
import subprocess
import sys
from typing import Any
from kitty.boss import Boss
from kittens.tui.handler import result_handler

AGCLIP_BINARY = r"__AGCLIP_BINARY__"


def main(args: list[str]) -> str:
    return ""


@result_handler(no_ui=True)
def handle_result(args: list[str], answer: str, target_window_id: int, boss: Boss) -> None:
    window = boss.window_id_map.get(target_window_id)
    if window is None:
        return

    child = getattr(window, "child", None)
    foreground_cmdline = getattr(child, "foreground_cmdline", None) or []
    if isinstance(foreground_cmdline, list):
        fg_process = " ".join(str(p) for p in foreground_cmdline)
    else:
        fg_process = str(foreground_cmdline or "")

    ssh_kitten = getattr(window, "ssh_kitten_cmdline", lambda: "")() or ""
    if ssh_kitten:
        fg_process = ssh_kitten if not fg_process else f"{fg_process} {ssh_kitten}"

    cwd = str(getattr(child, "foreground_cwd", "") or "")

    cmd = [AGCLIP_BINARY, "hook", "kitty"]
    if fg_process:
        cmd.append(f"--foreground-process={fg_process}")
    if cwd:
        cmd.append(f"--cwd={cwd}")

    try:
        proc = subprocess.run(cmd, capture_output=True, text=True, check=False)
        if proc.returncode == 0 and proc.stdout.strip():
            response = json.loads(proc.stdout)
            action = response.get("action")
            if action == "inject_text" and response.get("text"):
                boss.call_remote_control(
                    window,
                    ("send-text", f"--match=id:{window.id}", "--bracketed-paste=auto", response["text"]),
                )
                return
    except Exception:
        pass

    # Fallback to native paste
    boss.call_remote_control(
        window,
        ("action", f"--match=id:{window.id}", "paste_from_clipboard"),
    )
