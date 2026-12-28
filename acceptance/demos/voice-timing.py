#!/usr/bin/env python3
"""Give each line of a demo the time its voice-over needs.

The soundtrack (axx.yaml's packs.demo.soundtrack) says each subtitle at its time, and a line
that takes longer to say than its subtitle shows is cut off by the next. This asks the voice
service to say a demo's cues as the soundtrack does (all together, in order), measures how long
each speaks, to the end of its last word, and writes that, with a breath after it,
into the cue: [voice 6.2s] on a subtitle (it then stays at least that long, and the next line
waits for it), and a longer [card 4.5s] on a card. Only `# demo:` lines change.

    python3 demos/voice-timing.py demos/appd.demo.feature [more files]

Run it after changing a cue's words or the voice (DEMO_VOICE, and DEMO_VOICE_URL for where the voice is, as the soundtrack takes them),
then make the video again (`axx demo`, or `axx demo --recut` for the same run).

    python3 demos/voice-timing.py --heard .axx/demo/calculator [more folders]

listens to a finished video, which has its captions beside it, and has the voice say each line once more with nothing that could cut it. It fails where
less of a line is heard than that, and where one begins late. `mise run video` does this with every video it makes.
"""
import glob
import os
import re
import struct
import sys
import subprocess
import wave
import io
import math

URL = os.environ.get("DEMO_VOICE_URL") or sys.exit("DEMO_VOICE_URL: where the voice service is, http://<host>:<port>/voice")
VOICE = os.environ.get("DEMO_VOICE", "marketing")
# How to say the words a voice gets wrong (as the soundtrack sends it): next to axx.yaml.
SAY = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "say.txt")
PAD = 0.35  # a breath after each line's last word, before the next line may start
SHORT = 0.08  # so much less of a line than the voice needs for it is a word that nobody hears the end of
LATE = 0.6  # a line that begins later than this after its subtitle is no longer with its picture
LOUD = 330  # -40 dBFS: a word's tail is soft, so a line ends where it falls below this for good
CUE = re.compile(r"^(\s*)# demo:(.*)$")
MORE = re.compile(r"^(\s*)#( {7})(.*)$")
DIRECTION = re.compile(r"\[([^\]]*)\]")


SLOT = 30  # each line's room when it is measured: far more than any line takes


def loudness(samples, rate):
    """How loud it is in each 10 ms."""
    win = max(1, rate // 100)
    return [max(abs(x) for x in samples[i:i + win]) for i in range(0, len(samples), win)]


def spoken_ends(texts):
    """How long the voice takes over each of texts, from the start of its subtitle to the end of
    its last word, said as the soundtrack says them: all in one go, in their order.

    The service does not say a line the same on its own as among the others (the opening line
    measured 13.43 s alone, and 13.89 s in the video, where its 13.8 s cut its last word). Said
    together, each in a slot of its own, every line ends exactly where it does in the video.
    """
    def stamp(x):
        return f"{int(x // 3600):02d}:{int(x % 3600 // 60):02d}:{int(x % 60):02d},000"
    srt = "".join(f"{i + 1}\n{stamp(i * SLOT)} --> {stamp(i * SLOT + SLOT - 1)}\n{t}\n\n" for i, t in enumerate(texts)).encode()
    # Through curl, as the soundtrack command fetches it: on macOS a program needs the Local
    # Network permission to reach the LAN, and curl has it where a Python may not.
    form = ["-F", "srt=@-"] + (["-F", f"say=@{SAY}"] if os.path.exists(SAY) else [])
    data = subprocess.run(["curl", "-sSf", "-m", "900", *form, f"{URL}?voice={VOICE}&seconds={len(texts) * SLOT}"],
                          input=srt, capture_output=True, check=True).stdout
    with wave.open(io.BytesIO(data)) as w:
        rate, n, width, ch = w.getframerate(), w.getnframes(), w.getsampwidth(), w.getnchannels()
        frames = w.readframes(n)
    if width != 2:
        raise SystemExit(f"the voice service sent {8 * width}-bit audio; this reads 16-bit")
    loud, win = loudness(struct.unpack(f"<{n * ch}h", frames)[::ch], rate), max(1, rate // 100)
    per = SLOT * rate // win
    ends = []
    for i in range(len(texts)):
        on = [j for j in range(i * per, min(len(loud), (i + 1) * per)) if loud[j] > LOUD]
        ends.append(0.0 if not on else (on[-1] + 1 - i * per) * win / rate)
    return ends


def text_of(lines):
    """A cue's words: its lines, without their directions, on one line (as its subtitle has them)."""
    words = " ".join(DIRECTION.sub("", ln).strip() for ln in lines)
    return re.sub(r"\s+", " ", words).strip()


def cues(src):
    """Each cue of a demo: where it starts and ends in src, its first line's directions, its words."""
    i = 0
    while i < len(src):
        m = CUE.match(src[i])
        if not m:
            i += 1; continue
        more, j = [], i + 1
        while j < len(src) and MORE.match(src[j]) and not CUE.match(src[j]):
            more.append(MORE.match(src[j]).group(3)); j += 1
        yield i, j, m.group(1), m.group(2), text_of([m.group(2)] + more)
        i = j


def as_said(text):
    """The soundtrack gives a line that ends in a letter or a digit a full stop (demos/soundtrack.sh)."""
    return text + "." if re.search(r"[A-Za-z0-9]$", text) else text


def heard(folder):
    """Whether every line of the video in a folder is heard from its beginning to its end."""
    video = sorted(glob.glob(os.path.join(folder, "*.mp4")), key=os.path.getsize)[0]
    captions = sorted(glob.glob(os.path.join(folder, "*.vtt")) + glob.glob(os.path.join(folder, "*.srt")))[0]
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", video, "-ac", "1", "-ar", "16000", "-f", "s16le", "-"], capture_output=True, check=True).stdout
    loud = loudness(struct.unpack(f"<{len(raw) // 2}h", raw), 16000)
    def at(stamp):
        return round(100 * sum(float(x) * 60 ** i for i, x in enumerate(reversed(stamp.replace(",", ".").split(":")))))
    lines = [(at(a), " ".join(words.split())) for a, words in re.findall(r"(\S+) --> [^\n]*\n(.*?)(?:\n\s*\n|\Z)", open(captions).read(), re.S)]
    ends, wrong, least = [start for start, _ in lines[1:]] + [len(loud)], [], 99.0
    for (start, words), end, full in zip(lines, ends, spoken_ends([as_said(words) for _, words in lines])):
        on = [j for j in range(start, min(end, len(loud))) if loud[j] > LOUD]
        took, late = ((on[-1] + 1 - start) / 100, (on[0] - start) / 100) if on else (0.0, 0.0)
        least = min(least, end / 100 - start / 100 - took)
        if full - took > SHORT:
            wrong.append(f"{start / 100:6.2f} s: {took:.2f} s of the {full:.2f} s that this takes are heard: ...{words[-60:]}")
        if late > LATE:
            wrong.append(f"{start / 100:6.2f} s: this begins {late:.2f} s late: {words[:60]}...")
    print(f"{video}: {len(lines)} lines, {least:.2f} s of quiet or more after each" if not wrong else f"{video}: {len(wrong)} of its {len(lines)} lines cannot stay so")
    for one in wrong:
        print(f"  {one}")
    return bool(lines) and not wrong


def retime(path):
    src = open(path).read().split("\n")
    found = list(cues(src))
    ends = iter(spoken_ends([as_said(text) for *_, text in found if text]))
    out, at, changed = [], 0, 0
    for i, j, indent, first, text in found:
        out.extend(src[at:i]); at = j
        dirs = DIRECTION.findall(first)
        if text:
            secs = next(ends)
            need = math.ceil((secs + PAD) * 10 - 1e-9) / 10
            card = next((d for d in dirs if d.split()[0] == "card"), None)
            if card:
                # Its length is the time right after "card"; "at 0.5s" and the rest stay as they are.
                parts = card.split()
                has = float(parts[1][:-1]) if len(parts) > 1 and re.fullmatch(r"\d+(\.\d+)?s", parts[1]) else None
                if has is None or has < need + 0.5:
                    new = " ".join([parts[0], f"{need + 0.5:g}s"] + (parts[2:] if has is not None else parts[1:]))
                    first = first.replace(f"[{card}]", f"[{new}]", 1)
                    changed += 1
            elif secs > 0:
                voice = next((d for d in dirs if d.split()[0] == "voice"), None)
                if voice:
                    first = first.replace(f"[{voice}]", f"[voice {need:g}s]", 1)
                else:
                    first = f" [voice {need:g}s]" + first
                changed += 1
            print(f"{secs:5.2f}s -> {need:4.1f}s  {text[:84]}")
        out.append(f"{indent}# demo:{first}")
        out.extend(src[i + 1:j])
    out.extend(src[at:])
    open(path, "w").write("\n".join(out))
    print(f"{path}: {changed} cues timed")


if __name__ == "__main__":
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    if sys.argv[1] == "--heard":
        sys.exit(0 if sys.argv[2:] and all([heard(folder) for folder in sys.argv[2:]]) else 1)
    for p in sys.argv[1:]:
        retime(p)
