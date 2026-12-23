"""Reads and taps the TapNotes screen on the emulator, by text.

python phone.py show                  text on screen, one item per line
python phone.py tap "Nhạc lý" "Quãng"  tap in order, then show
python phone.py shot out.png          screenshot
"""
import os
import re
import subprocess
import sys
import time
from html import unescape

ADB = os.path.expandvars(r"%LOCALAPPDATA%\Android\Sdk\platform-tools\adb.exe")
DUMP = "/sdcard/tapnotes-ui.xml"


def adb(*args):
    return subprocess.run([ADB, "-e", *args], capture_output=True, check=True).stdout


def nodes():
    """(text, x, y) of everything on screen that has text; x, y is its centre."""
    for _ in range(8):
        # The dump fails while the screen animates; without rm, cat would return the previous one.
        xml = adb("shell", f"rm -f {DUMP}; uiautomator dump {DUMP} >/dev/null 2>&1; cat {DUMP} 2>/dev/null; true").decode("utf8")
        if "<node" in xml:
            break
    else:
        sys.exit("cannot read the screen")
    found = []
    for node in re.findall(r"<node [^>]*>", xml):
        attr = dict(re.findall(r'([\w-]+)="([^"]*)"', node))
        text = unescape(attr.get("text") or attr.get("content-desc") or "")
        if text:
            x1, y1, x2, y2 = map(int, re.findall(r"\d+", attr["bounds"]))
            found.append((text, (x1 + x2) // 2, (y1 + y2) // 2))
    return found


def tap(text):
    screen = nodes()
    hits = [n for n in screen if n[0] == text] or [n for n in screen if text in n[0]]
    if not hits:
        sys.exit(f"{text!r} is not on screen: {[n[0] for n in screen]}")
    adb("shell", "input", "tap", str(hits[0][1]), str(hits[0][2]))
    time.sleep(0.5)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf8")
    match sys.argv[1:]:
        case ["shot", path]:
            with open(path, "wb") as f:
                f.write(adb("exec-out", "screencap", "-p"))
        case ["tap", *texts] if texts:
            for text in texts:
                tap(text)
            print(*(n[0] for n in nodes()), sep="\n")
        case ["show"]:
            print(*(n[0] for n in nodes()), sep="\n")
        case _:
            sys.exit(__doc__)
