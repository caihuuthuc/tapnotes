"""Reads and taps the TapNotes screen on the emulator, by text.

python phone.py show                  text on screen, one item per line
python phone.py tap "Nhạc lý" "Quãng"  tap in order, then show
                                      A text further down a list is scrolled to
python phone.py shot out.png          screenshot
python phone.py walk out.png "Nhạc lý" + "Quãng" +
                                      tap in order, a screenshot at every "+", all on one sheet
python phone.py walk out.png "Thực hành" "Thị tấu" "Khúc hoan ca" "Chạy" +1 +3.5
                                      for a screen that moves: "+3.5" is 3.5 seconds after the last tap. Prints when it
                                      was taken, as one takes a moment, and whether the app was playing sound
python phone.py up                    emulator started, app built, installed and opened; ends once the app stays on screen
python phone.py up path/to/app.apk    install and open an APK already built for the emulator
python phone.py icon out.png          show the installed icon in Android App info and capture it
python phone.py pass ear 3            level 3 played from 19 points to its pass, by guessing;
                                      also "intervals", "keys", "chords" and "reading". Overwrites its progress
python phone.py start                 how long the longest lesson takes from ▶ to its count-in, three times; fails over 500 ms.
                                      Puts the progress on the emulator back at the end
python phone.py readme [home ear]     the Android pictures of README.md taken again, all ten or those named, by the end
                                      of docs/images/android-*.png; all take about four minutes.
                                      Puts the progress on the emulator back at the end
python phone.py save progress.xml     the progress on the emulator copied to a file
python phone.py restore progress.xml  the progress put back from that file

--font 2 and --size 740x360 (dp, lying down) before show, tap, shot or walk: the app opened again with
that text size or screen, for this one command:
python phone.py --font 2 --size 740x360 walk out.png "Nhạc lý" +
"""
import argparse
import contextlib
import io
import json
import os
import re
import statistics
import subprocess
import sys
import time
import typing
from html import escape, unescape
from xml.etree import ElementTree

SDK = os.path.expandvars(r"%LOCALAPPDATA%\Android\Sdk")
ADB = SDK + r"\platform-tools\adb.exe"
ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), *[".."] * 3))
APP = "io.tapnotes.app"
# Where the levels of each exercise are, by the name its progress is stored under.
WAYS = {"ear": ["Thực hành", "Luyện tai"], "intervals": ["Nhạc lý", "Quãng"], "keys": ["Nhạc lý", "Gam và giọng"], "chords": ["Nhạc lý", "Hợp âm"], "reading": ["Thực hành", "Đọc nốt"]}
DUMP = "/sdcard/tapnotes-ui.xml"


def adb(*args):
    return subprocess.run([ADB, "-e", *args], capture_output=True, check=True).stdout


class Node(typing.NamedTuple):
    text: str
    app: str
    box: tuple  # x1, y1, x2, y2 of the part that the list around it shows
    scrolls: bool

    def seen(self):
        """Whether enough of it shows to be tapped; a list keeps a sliver of the next row at its edge."""
        x1, y1, x2, y2 = self.box
        return x2 - x1 >= 20 and y2 - y1 >= 20


def dump():
    """Every node on screen."""
    for _ in range(8):
        # The dump fails while the screen animates; without rm, cat would return the previous one.
        xml = adb("shell", f"rm -f {DUMP}; uiautomator dump {DUMP} >/dev/null 2>&1; cat {DUMP} 2>/dev/null; true").decode("utf8")
        if "<node" in xml:
            break
    else:
        sys.exit("cannot read the screen")
    found = []

    def add(node, frame):
        x1, y1, x2, y2 = map(int, re.findall(r"-?\d+", node.get("bounds")))
        if frame:
            x1, y1, x2, y2 = max(x1, frame[0]), max(y1, frame[1]), min(x2, frame[2]), min(y2, frame[3])
        box, scrolls = (x1, y1, x2, y2), node.get("scrollable") == "true"
        found.append(Node(node.get("text") or node.get("content-desc") or "", node.get("package"), box, scrolls))
        for child in node:
            add(child, box if scrolls else frame)

    for node in ElementTree.fromstring(xml):
        add(node, None)
    return found


def nodes():
    """(text, x, y) of everything on screen that has text; x, y is its centre."""
    return [(n.text, (n.box[0] + n.box[2]) // 2, (n.box[1] + n.box[3]) // 2) for n in dump() if n.text]


def find(text, screen):
    seen = [n for n in screen if n.text and n.seen()]
    return next((n for n in seen if n.text == text), None) or next((n for n in seen if text in n.text), None)


def scroll_to(text, screen):
    """Scrolls every list on screen to its ends until the text shows."""
    for x1, y1, x2, y2 in [n.box for n in screen if n.scrolls and n.seen()]:
        x, y, dx, dy = (x1 + x2) // 2, (y1 + y2) // 2, (x2 - x1) * 2 // 5, (y2 - y1) * 2 // 5
        moved = False
        # Back to the start first, which is one swipe where a list was just opened.
        for sx, sy in [(0, -dy), (0, dy), (-dx, 0), (dx, 0)]:
            if sx and moved:
                break  # it goes up and down, so not sideways
            for _ in range(30):
                adb("shell", "input", "swipe", *map(str, (x + sx, y + sy, x - sx, y - sy, 400)))
                before, screen = screen, dump()
                if hit := find(text, screen):
                    return hit
                if screen == before:
                    break
                moved = moved or bool(sy)
    sys.exit(f"{text!r} is not on screen, nor further along a list: {[n.text for n in screen if n.text]}")


def tap(text):
    """Returns when it tapped."""
    screen = dump()
    x1, y1, x2, y2 = (find(text, screen) or scroll_to(text, screen)).box
    at = time.monotonic()
    adb("shell", "input", "tap", str((x1 + x2) // 2), str((y1 + y2) // 2))
    time.sleep(0.5)
    return at


def screenshot():
    return adb("exec-out", "screencap", "-p")


def playing():
    """Whether the app has sound playing."""
    uid = re.search(r"uid:(\d+)", adb("shell", "pm", "list", "packages", "-U", APP).decode("utf8"))[1]
    players = adb("shell", "dumpsys", "audio").decode("utf8", "replace").splitlines()
    return any(f"u/pid:{uid}/" in line and "state:started" in line for line in players)


def walk(path, steps):
    from PIL import Image

    shots, tapped = [], time.monotonic()
    for step in steps:
        if re.fullmatch(r"\+\d+(\.\d+)?", step):
            time.sleep(max(0, tapped + float(step) - time.monotonic()))
            taken = time.monotonic() - tapped
            shots.append(Image.open(io.BytesIO(screenshot())).convert("RGB"))
            print(f"{step}: taken at {taken:.1f} s, {'sound' if playing() else 'no sound'}", flush=True)
        elif step == "+":
            nodes()  # waits until the screen is idle, so that it shows what the tap opened
            shots.append(Image.open(io.BytesIO(screenshot())).convert("RGB"))
        else:
            tapped = tap(step)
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


@contextlib.contextmanager
def screen_as(font, size):
    """The app opened with this text size and screen size in dp; both are reset at the end."""
    if not font and not size:
        yield
        return
    try:
        if font:
            adb("shell", "settings", "put", "system", "font_scale", font)
        if size:
            long, short = sorted((int(n) for n in size.split("x")), reverse=True)
            adb("shell", "wm", "size", f"{short * 3}x{long * 3}")
            adb("shell", "wm", "density", "480")
        open_app()
        yield
    finally:
        adb("shell", "settings", "put", "system", "font_scale", "1.0")
        adb("shell", "wm", "size", "reset")
        adb("shell", "wm", "density", "reset")


def wake():
    adb("shell", "input", "keyevent", "KEYCODE_WAKEUP")
    adb("shell", "wm", "dismiss-keyguard")


def icon(path):
    wake()
    adb("shell", "am", "start", "-W", "-a", "android.settings.APPLICATION_DETAILS_SETTINGS", "-d", f"package:{APP}")
    for _ in range(8):
        if any(n.app == "com.android.settings" and n.text == "TapNotes" and n.seen() for n in dump()):
            with open(path, "wb") as out:
                out.write(screenshot())
            return
        time.sleep(0.5)
    sys.exit("TapNotes did not appear in Android App info")


def up(apk=None):
    if b"emulator-" not in subprocess.run([ADB, "devices"], capture_output=True).stdout:
        # Without its own console and output it does not hold this script.
        subprocess.Popen(
            [SDK + r"\emulator\emulator.exe", "-avd", "tapnotes_test", "-no-window", "-no-snapshot-save", "-no-boot-anim"],
            stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
            creationflags=subprocess.DETACHED_PROCESS | subprocess.CREATE_NEW_PROCESS_GROUP,
        )
    if apk is None:
        subprocess.run(["powershell", "-ExecutionPolicy", "Bypass", "-File", "scripts/build-android.ps1", "-Emulator"], cwd=ROOT, check=True)
    for _ in range(90):
        booted = subprocess.run([ADB, "-e", "shell", "getprop", "sys.boot_completed"], capture_output=True).stdout
        if booted.strip() == b"1":
            break
        time.sleep(2)
    else:
        sys.exit("the emulator did not start")
    # Otherwise "Pixel Launcher isn't responding" may cover the app.
    adb("shell", "settings", "put", "global", "hide_error_dialogs", "1")
    if apk is None:
        env = {"JAVA_HOME": r"C:\Program Files\Android\Android Studio\jbr", "ANDROID_HOME": SDK, **os.environ}
        subprocess.run([ROOT + r"\android\gradlew.bat", "-p", "android", "-q", "installDebug"], cwd=ROOT, env=env, check=True)
    else:
        subprocess.run([ADB, "-e", "install", "-r", apk], check=True)
    wake()
    open_app()
    # A phone that has just started may still put its launcher over the app.
    steady = 0
    for _ in range(30):
        if any(n.app == APP for n in dump()):
            steady += 1
            if steady == 4:
                return
            time.sleep(2)
        else:
            steady = 0
            open_app()
    sys.exit("the app does not stay on screen")


PREFS = "shared_prefs/tapnotes.xml"


def read_prefs():
    adb("shell", "am", "force-stop", APP)
    return adb("shell", "run-as", APP, "cat", PREFS).decode("utf8")


def write_prefs(xml):
    adb("shell", "am", "force-stop", APP)
    subprocess.run([ADB, "-e", "shell", f"run-as {APP} sh -c 'cat > {PREFS}'"], input=xml.encode("utf8"), check=True)
    adb("shell", "sync")  # else it is lost when the emulator is shut down right after


def prefs_xml(prefs):
    entries = "".join(f'<string name="tapnotes.{key}">{escape(value)}</string>' for key, value in prefs.items())
    return f"<?xml version='1.0' encoding='utf-8' standalone='yes' ?><map>{entries}</map>"


def almost(key, level):
    """Stores 19 points for the level."""
    xml = read_prefs()
    entry = re.search(rf'(<string name="tapnotes\.{key}">)(.*?)(</string>)', xml, re.S)
    stored = json.loads(unescape(entry[2]))
    stored["levels"][level].update(points=19, answers=19, ms=19000.0)
    xml = xml[: entry.start(2)] + escape(json.dumps(stored)) + xml[entry.end(2) :]
    write_prefs(xml)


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


def course(level, *levels):
    """Stored progress: (stars, points) of each level, every page seen."""
    done = [{"points": p, "stars": s, "answers": p, "ms": 3000.0 * p} for s, p in levels]
    return json.dumps({"level": level, "levels": done, "seen": [True] * len(levels)})


NEW = (0, 0)
README_PREFS = {
    "lesson": "Nhịp 6/8, 4 ô",
    "pages": json.dumps(["Nhịp 6/8, 4 ô"], ensure_ascii=False),
    "bpm": "60",
    # The lessons that come before the reading level below.
    "progress": json.dumps({name: [0, 0, 70] for name in ["Nốt đen, tay phải", "Nốt trắng và nốt tròn, tay phải", "Dấu lặng đen, tay trái", "Móc đơn, tay trái"]}, ensure_ascii=False),
    "reading": course(2, (3, 0), (2, 0), (0, 6), *[NEW] * 5),
    "intervals": course(3, (3, 0), (3, 0), (2, 0), (0, 8), *[NEW] * 3),
    "keys": course(5, (3, 0), (3, 0), (2, 0), (2, 0), (1, 0), (0, 4), NEW),
    "chords": course(3, (3, 0), (2, 0), (1, 0), (0, 11), *[NEW] * 3),
    "ear": course(8, *[(3, 0)] * 3, *[(2, 0)] * 3, (1, 0), (2, 0), (0, 5), NEW),
}


def miss():
    """Answers until one answer is wrong."""
    for _ in range(20):
        screen = [n[0] for n in nodes()]
        if any("Chưa đúng" in text for text in screen):
            return
        asked = max((i for i, text in enumerate(screen) if text.endswith("?") and text != "?"), default=None)
        if asked is None:
            time.sleep(1)  # a right answer is still on screen
        else:
            tap(screen[asked + 1])
    sys.exit("no wrong answer in 20 tries")


def play_lesson(save):
    """Taps the 6/8 lesson roughly on the beat, for a result with notes of every colour."""
    eighth = 1 / 3
    right, left = [0, 1, 2, 3, 4, 5, 6, 9, 10, 11, 12, 13, 14, 15, 18], range(0, 24, 3)
    lead = 2.05  # from the tap that starts it to the first note
    for tries in range(5):
        open_app()
        tap("Thực hành")
        tap("Luyện nhịp")
        x, y = next(n[1:] for n in nodes() if n[0] == "▶")
        taps = [(lead + n * eighth, 1900) for n in right] + [(lead + n * eighth, 400) for n in left]
        # Each tap waits for its own moment in the background.
        script = f"input tap {x} {y} & " + " ".join(f"(sleep {at:.3f}; input tap {to} 700) &" for at, to in taps) + " wait"
        running = subprocess.Popen([ADB, "-e", "shell", script])
        if tries == 0:
            time.sleep(5)
            save("rhythm")
        running.wait()
        time.sleep(4)
        screen = [n[0] for n in nodes()]
        score = next((int(m[1]) for m in (re.search(r"(\d+)%", text) for text in screen) if m), 0)
        if score >= 50:
            break
        off = [int(n.replace("−", "-")) for text in screen for n in re.findall(r"[+−]\d+", text)]
        lead -= statistics.median(off) / 1000 if off else 0.1
    save("rhythm-result")


def start():
    """Times the start of 32 bars at 40 BPM, the longest a lesson can be."""
    def note(step, octave, dur):
        return {"single": {"dur": dur, "elem": {"note": {"step": step, "octave": octave, "alter": 0}}}}

    lesson = {
        "name": "Dài nhất", "beats": 4, "bars": 32, "tempo": 40,
        "left": [note("C", 3, "quarter")] * 128, "right": [note("E", 4, "eighth")] * 256,
    }
    file = json.dumps({"format": "tapnotes", "version": 1, "lesson": lesson}, ensure_ascii=False)
    before = read_prefs()
    try:
        write_prefs(prefs_xml({**README_PREFS, "lessons": json.dumps([file], ensure_ascii=False), "lesson": lesson["name"], "bpm": "40"}))
        open_app()
        tap("Thực hành")
        tap("Luyện nhịp")
        times = []
        for _ in range(3):
            adb("logcat", "-c")
            tap("▶")
            for _ in range(40):
                log = adb("logcat", "-d", "-v", "raw", "-s", "TapNotes:I").decode("utf8")
                found = re.search(r"count-in after (\d+) ms", log)
                if found:
                    break
                time.sleep(0.5)
            else:
                sys.exit("no count-in after 20 s")
            called = re.search(r"(.+): session\.start took (\d+) ms", log)
            if called[1] != lesson["name"]:
                sys.exit(f"the app started {called[1]}, not the lesson of 32 bars")
            times.append(int(found[1]))
            print(f"session.start took {called[2]} ms, count-in after {found[1]} ms", flush=True)
            adb("shell", "input", "keyevent", "4")  # Back ends the run
            time.sleep(1)
    finally:
        write_prefs(before)
    if max(times) > 500:
        sys.exit("too slow: over 500 ms")


PICTURES = ["home", "reading", "levels", "scales", "intervals", "chords", "ear", "rhythm", "rhythm-result", "sheet"]


def readme(wanted):
    from PIL import Image

    unknown = [name for name in wanted if name not in PICTURES]
    if unknown:
        sys.exit(f"no picture {', '.join(unknown)}; there are {', '.join(PICTURES)}")
    wanted = wanted or PICTURES
    shots = {}

    def save(name):
        shots[name] = Image.open(io.BytesIO(screenshot())).convert("RGB")
        print(name, flush=True)

    def level(key, number):
        open_app()
        for text in [*WAYS[key], str(number)]:
            tap(text)
        nodes()  # waits until the screen is idle

    before = read_prefs()
    # The same status bar every time.
    demo = lambda *command: adb("shell", "am", "broadcast", "-a", "com.android.systemui.demo", "-e", "command", *command)
    adb("shell", "settings", "put", "global", "sysui_demo_allowed", "1")
    demo("clock", "-e", "hhmm", "0900")
    demo("battery", "-e", "level", "100", "-e", "plugged", "false")
    demo("notifications", "-e", "visible", "false")
    try:
        write_prefs(prefs_xml(README_PREFS))
        if "home" in wanted:
            open_app()
            nodes()
            save("home")
        if "reading" in wanted:
            level("reading", 3)
            save("reading")
        if "levels" in wanted:
            open_app()
            tap("Nhạc lý")
            tap("Hợp âm")
            nodes()
            save("levels")
        if "scales" in wanted:
            level("keys", 6)
            tap("?")
            nodes()
            save("scales")
        for key, number in [("intervals", 4), ("chords", 4), ("ear", 9)]:
            if key in wanted:
                level(key, number)
                miss()
                save(key)
        if "sheet" in wanted:
            open_app()
            for text in ["Thực hành", "Thị tấu", "Khúc hoan ca"]:
                tap(text)
            nodes()
            save("sheet")
        if "rhythm" in wanted or "rhythm-result" in wanted:
            play_lesson(save)
    finally:
        demo("exit")
        write_prefs(before)
    # Only now, so that a run that fails halfway changes no picture.
    for name in wanted:
        shot = shots[name]
        shot.resize((1200, 1200 * shot.height // shot.width), Image.LANCZOS).save(f"{ROOT}/docs/images/android-{name}.png", optimize=True)


def main(command):
    match command:
        case ["shot", path]:
            with open(path, "wb") as f:
                f.write(screenshot())
        case ["walk", path, *steps]:
            walk(path, steps)
        case ["tap", *texts] if texts:
            for text in texts:
                tap(text)
            print(*(n[0] for n in nodes()), sep="\n")
        case ["up", *apks] if len(apks) <= 1:
            up(apks[0] if apks else None)
            print(*(n[0] for n in nodes()), sep="\n")
        case ["icon", path]:
            icon(path)
        case ["pass", key, level] if key in WAYS:
            play(key, int(level))
            print(*(n[0] for n in nodes()), sep="\n")
        case ["start"]:
            start()
        case ["readme", *names]:
            readme(names)
        case ["save", path]:
            # Read first, so that a failure leaves an earlier file as it was.
            xml = read_prefs()
            with open(path, "w", encoding="utf8", newline="") as f:
                f.write(xml)
        case ["restore", path]:
            with open(path, encoding="utf8", newline="") as f:
                write_prefs(f.read())
        case ["show"]:
            print(*(n[0] for n in nodes()), sep="\n")
        case _:
            sys.exit(__doc__)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf8")
    options = argparse.ArgumentParser(usage=__doc__, add_help=False)
    options.add_argument("--font")
    options.add_argument("--size")
    options.add_argument("command", nargs=argparse.REMAINDER)
    args = options.parse_args()
    with screen_as(args.font, args.size):
        main(args.command)
