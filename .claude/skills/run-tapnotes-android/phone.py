"""Reads and taps the TapNotes screen on the emulator, by text.

python phone.py show                  text on screen, one item per line
python phone.py tap "Nhạc lý" "Quãng"  tap in order, then show
python phone.py shot out.png          screenshot
python phone.py walk out.png "Nhạc lý" + "Quãng" +
                                      tap in order, a screenshot at every "+", all on one sheet
python phone.py up                    emulator started, app built, installed and opened
python phone.py pass ear 3            level 3 played from 19 points to its pass, by guessing;
                                      also "intervals", "keys", "chords" and "reading". Overwrites its progress
"""
import io
import json
import os
import re
import subprocess
import sys
import time
from html import escape, unescape

SDK = os.path.expandvars(r"%LOCALAPPDATA%\Android\Sdk")
ADB = SDK + r"\platform-tools\adb.exe"
ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), *[".."] * 3))
APP = "io.tapnotes.app"
# Where the levels of each exercise are, by the name its progress is stored under.
WAYS = {"ear": ["Luyện tai"], "intervals": ["Nhạc lý", "Quãng"], "keys": ["Nhạc lý", "Gam và giọng"], "chords": ["Nhạc lý", "Hợp âm"], "reading": ["Đọc nốt"]}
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


def screenshot():
    return adb("exec-out", "screencap", "-p")


def walk(path, steps):
    from PIL import Image

    shots = []
    for step in steps:
        if step == "+":
            nodes()  # waits until the screen is idle, so that it shows what the tap opened
            shots.append(Image.open(io.BytesIO(screenshot())).convert("RGB"))
        else:
            tap(step)
    if not shots:
        sys.exit('no "+": nothing to save')
    # Two in a row, each 1000 wide.
    w, h = 1000, 1000 * shots[0].height // shots[0].width
    sheet = Image.new("RGB", (2 * w + 10, (len(shots) + 1) // 2 * (h + 10)), "red")
    for i, shot in enumerate(shots):
        sheet.paste(shot.resize((w, h)), (i % 2 * (w + 10), i // 2 * (h + 10)))
    sheet.save(path)


def open_app():
    adb("shell", "am", "force-stop", APP)
    adb("shell", "am", "start", "-W", "-n", f"{APP}/.MainActivity")
    time.sleep(1)


def up():
    if b"emulator-" not in subprocess.run([ADB, "devices"], capture_output=True).stdout:
        # Without its own console and output it does not hold this script.
        subprocess.Popen(
            [SDK + r"\emulator\emulator.exe", "-avd", "tapnotes_test", "-no-window", "-no-snapshot-save", "-no-boot-anim"],
            stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
            creationflags=subprocess.DETACHED_PROCESS | subprocess.CREATE_NEW_PROCESS_GROUP,
        )
    subprocess.run(["powershell", "-ExecutionPolicy", "Bypass", "-File", "scripts/build-android.ps1", "-Emulator"], cwd=ROOT, check=True)
    for _ in range(90):
        booted = subprocess.run([ADB, "-e", "shell", "getprop", "sys.boot_completed"], capture_output=True).stdout
        if booted.strip() == b"1":
            break
        time.sleep(2)
    else:
        sys.exit("the emulator did not start")
    env = {"JAVA_HOME": r"C:\Program Files\Android\Android Studio\jbr", "ANDROID_HOME": SDK, **os.environ}
    subprocess.run([ROOT + r"\android\gradlew.bat", "-p", "android", "-q", "installDebug"], cwd=ROOT, env=env, check=True)
    open_app()


def almost(key, level):
    """Stores 19 points for the level."""
    path = "shared_prefs/tapnotes.xml"
    adb("shell", "am", "force-stop", APP)
    xml = adb("shell", "run-as", APP, "cat", path).decode("utf8")
    entry = re.search(rf'(<string name="tapnotes\.{key}">)(.*?)(</string>)', xml, re.S)
    stored = json.loads(unescape(entry[2]))
    stored["levels"][level].update(points=19, answers=19, ms=19000.0)
    xml = xml[: entry.start(2)] + escape(json.dumps(stored)) + xml[entry.end(2) :]
    subprocess.run([ADB, "-e", "shell", f"run-as {APP} sh -c 'cat > {path}'"], input=xml.encode("utf8"), check=True)


def play(key, level):
    """Guesses one question from 19 points, again and again until the guess is right."""
    def go():
        open_app()
        for text in [*WAYS[key], str(level)]:
            tap(text)
        if any(n[0] == "Bắt đầu" for n in nodes()):
            tap("Bắt đầu")

    go()  # stores the level, if nothing was
    for tries in range(1, 60):
        almost(key, level - 1)
        go()
        screen = [n[0] for n in nodes()]
        # The answers come after the question; "?" alone is the button for the page.
        asked = max(i for i, text in enumerate(screen) if text.endswith("?") and text != "?")
        tap(screen[asked + 1 + tries % (len(screen) - asked - 1)])
        for _ in range(4):
            if any(n[0].startswith("Qua cấp") for n in nodes()):
                print(f"passed at guess {tries}")
                return
            if any("Chưa đúng" in n[0] for n in nodes()):
                break
    sys.exit("not passed")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf8")
    match sys.argv[1:]:
        case ["shot", path]:
            with open(path, "wb") as f:
                f.write(screenshot())
        case ["walk", path, *steps]:
            walk(path, steps)
        case ["tap", *texts] if texts:
            for text in texts:
                tap(text)
            print(*(n[0] for n in nodes()), sep="\n")
        case ["up"]:
            up()
            print(*(n[0] for n in nodes()), sep="\n")
        case ["pass", key, level] if key in WAYS:
            play(key, int(level))
            print(*(n[0] for n in nodes()), sep="\n")
        case ["show"]:
            print(*(n[0] for n in nodes()), sep="\n")
        case _:
            sys.exit(__doc__)
