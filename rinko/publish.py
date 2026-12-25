"""Publishes the crates of this fork from your PC, with your own token of
`cargo login`. Needed for their first version: crates.io takes that only from a
person. The workflow `publish-rinko` does the later ones.

    python3 rinko/publish.py --dry-run
    python3 rinko/publish.py

`--dry-run` builds every package as crates.io would get it, and sends nothing.

A crate whose version is there is left out, so after a stop you can run it again.
crates.io takes 5 new crates at once, then one every 10 minutes: this waits for
that by itself.
"""

import datetime
import email.utils
import re
import subprocess
import sys
import time

from new_crates import ours, published

FORK = "https://github.com/nokola/rust-analyzer"


def stop_unless_pushed():
    """Each package names the commit it is made from: people must find that."""
    commit = subprocess.run(["git", "rev-parse", "HEAD"], check=True, capture_output=True, text=True).stdout.strip()
    branches = subprocess.run(["git", "ls-remote", "--heads", FORK], check=True, capture_output=True, text=True).stdout
    if commit not in branches:
        sys.exit(f"The commit {commit[:10]} is not on GitHub. Push it first: RINKO.md, **Publish the first version**.")


def upload(name):
    """Runs `cargo publish` and shows what it says. Gives the time when crates.io
    takes the next one, if that is why it refused, or else None."""
    # Without a build, because `--dry-run` is there for that.
    cargo = subprocess.Popen(["cargo", "publish", "--no-verify", "--locked", "-p", name], stderr=subprocess.PIPE, encoding="utf-8", errors="replace")
    said = ""
    for line in cargo.stderr:
        print(line, end="", file=sys.stderr, flush=True)
        said += line
    if cargo.wait() == 0:
        return None
    if again := re.search(r"try again after (.+? GMT)", said):
        return email.utils.parsedate_to_datetime(again[1])
    sys.exit(f"`{name}` is not published. When that is mended, run this again: it goes on from here.")


def wait_until(moment):
    # A little more, for a clock that is ahead of that of crates.io.
    moment += datetime.timedelta(seconds=10)
    print(f"crates.io takes the next crate at {moment.astimezone():%H:%M}. Waiting until then. You can also stop this and run it again later.", flush=True)
    while (left := (moment - datetime.datetime.now(datetime.timezone.utc)).total_seconds()) > 0:
        # In short steps, because a PC that sleeps stops a long one.
        time.sleep(min(left, 30))


def wait_for_index(name, version):
    """The next crate needs this one from there."""
    for _ in range(60):
        if version in published(name):
            return
        time.sleep(5)
    sys.exit(f"crates.io has taken `{name}`, but doesn't list it yet. Run this again in some minutes.")


def main():
    if sys.argv[1:] not in ([], ["--dry-run"]):
        sys.exit(__doc__)
    crates = ours()
    missing = [name for name, version in crates.items() if version not in published(name)]
    if not missing:
        print(f"All {len(crates)} are on crates.io.")
        return
    if sys.argv[1:]:
        sys.exit(subprocess.run(["cargo", "publish", "--dry-run", "--locked", *(part for name in missing for part in ("-p", name))]).returncode)
    stop_unless_pushed()
    for number, name in enumerate(missing, 1):
        print(f"{number} of {len(missing)}: {name} {crates[name]}", flush=True)
        while moment := upload(name):
            wait_until(moment)
        wait_for_index(name, crates[name])
    print("All are on crates.io.")


if __name__ == "__main__":
    main()
