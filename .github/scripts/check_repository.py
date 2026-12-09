"""Check staged paths and environment templates without printing their contents."""

import re
import subprocess
import sys
from pathlib import PurePosixPath


def git(*args):
    return subprocess.check_output(["git", *args])


def check():
    for raw in git("ls-files", "-z").split(b"\0"):
        if not raw:
            continue
        path = PurePosixPath(raw.decode("utf-8", "surrogateescape"))
        name = path.name.lower()
        if path.name == ".env.example":
            data = git("show", f":{path}")
            for number, line in enumerate(data.splitlines(), 1):
                line = line.strip()
                if line and not line.startswith(b"#") and not re.fullmatch(
                    rb"[A-Za-z_][A-Za-z0-9_]*=", line
                ):
                    yield f"{path!s} line {number} must use NAME= with no value"
        elif (
            name in {".env", ".envrc"}
            or name.startswith(".env.")
            or name.endswith((".pem", ".key", ".p12", ".pfx"))
            or path.parts[0].lower() == ".bodima-local"
        ):
            yield f"Remove local or private file from Git: {str(path)!r}"


if __name__ == "__main__":
    problems = list(check())
    for message in problems:
        print(message, file=sys.stderr)
    sys.exit(bool(problems))
