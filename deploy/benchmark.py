"""Linux PTY benchmark. Run beside play and the release binary as a regular user."""
import fcntl
import os
from pathlib import Path
import pty
import select
import signal
import statistics
import struct
import tempfile
import termios
import time

CLOCK = time.monotonic
FRAME = b"\033[?2026h"


def read_for(fd, seconds, marker=None, rate=None):
    start = CLOCK()
    deadline = start + seconds
    data = bytearray()
    while CLOCK() < deadline:
        if not select.select([fd], [], [], max(0, deadline - CLOCK()))[0]:
            break
        data.extend(os.read(fd, 4096))
        if marker and marker in data:
            return CLOCK() - start
        if rate:
            time.sleep(max(0, start + len(data) / rate - CLOCK()))
    if marker:
        raise TimeoutError(marker)
    return data


def run(launcher, cols, rows, mode, rate=None):
    pid, fd = pty.fork()
    if not pid:
        fcntl.ioctl(1, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, 0, 0))
        os.environ.update(TERM="xterm-256color", TMPDIR=str(launcher.parent),
                          SSH_CONNECTION="benchmark")
        os.execv(launcher, [str(launcher)])
    try:
        read_for(fd, 3, b"Felipe")
        read_for(fd, .3)
        if mode == "hangup":
            os.write(fd, b"d\rp")
            read_for(fd, 1, b"PAUSED")
            # Let the pause frame drain so the game is blocked on input.
            read_for(fd, .16)
            os.close(fd)
            fd = None
            time.sleep(.45)
            if not os.waitpid(pid, os.WNOHANG)[0]:
                raise RuntimeError("launcher stuck after PTY hangup")
            try:
                os.killpg(pid, 0)
            except ProcessLookupError:
                pass
            else:
                raise RuntimeError("game survived the launcher")
            print("clean hangup")
            return
        if mode != "title":
            os.write(fd, b"d\rd")  # daily seed, skip lesson, start swimming
        read_for(fd, .25)
        data = bytearray()
        start = CLOCK()
        for key in b"dsawds":
            if mode != "title":
                os.write(fd, bytes([key]))
            data.extend(read_for(fd, .45, rate=rate))
        elapsed = CLOCK() - start
        print(f"{mode} {cols}x{rows}: {len(data)/elapsed/1000:.1f} kB/s, "
              f"{data.count(FRAME)/elapsed:.1f} fps")
        if mode == "swim" and not rate:
            times = []
            for n in range(20):
                read_for(fd, .13 + n * .003)
                os.write(fd, b"p")
                times.append(read_for(fd, 1, b"PAUSED") * 1000)
                read_for(fd, .03)
                os.write(fd, b"\r")
            print(f"pause median {statistics.median(times):.1f} ms, max {max(times):.1f} ms")
    finally:
        if fd is not None:
            os.close(fd)
        try:
            os.killpg(pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        try:
            os.waitpid(pid, 0)
        except ChildProcessError:
            pass


if __name__ == "__main__":
    if os.getuid() == 0:
        raise SystemExit("Use an unprivileged account")
    with tempfile.TemporaryDirectory() as tmp:
        launcher = Path(tmp) / "play"
        # Keep synthetic traffic out of production analytics.
        source = Path("play").read_text().replace("logger -t", "true -t")
        launcher.write_text(source.replace("/usr/local/bin/silkwake", "./silkwake"))
        launcher.chmod(0o700)
        for size in [(120, 36), (196, 68)]:
            run(launcher, *size, "swim")
            run(launcher, *size, "title")
        run(launcher, 120, 36, "limited", rate=625000)
        run(launcher, 120, 36, "hangup")
