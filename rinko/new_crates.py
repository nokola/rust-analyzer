"""Prints the crates of this fork whose version is not on crates.io yet, as
`cargo publish` takes them: `-p rinko-rust-analyzer-hir-ty`. Nothing: all are
there.

    python3 rinko/new_crates.py

Stops when crates.io has no version of one at all: only a person can publish the
first one, with `rinko/publish.py`.
"""

import json
import subprocess
import sys
import urllib.error
import urllib.request


def ours():
    """The crates that this fork publishes, `{name: version}`, each one after
    those it needs."""
    about = subprocess.run(["cargo", "metadata", "--no-deps", "--format-version", "1"], check=True, capture_output=True).stdout
    crates = {crate["name"]: crate for crate in json.loads(about)["packages"] if crate["name"].startswith("rinko-rust-analyzer-")}
    ordered = {}

    def add(name):
        if name in crates and name not in ordered:
            for needed in crates[name]["dependencies"]:
                add(needed["name"])
            ordered[name] = crates[name]["version"]

    for name in sorted(crates):
        add(name)
    return ordered


def published(name):
    """The versions that are on crates.io. Those marked as not to use are there
    too: no version is ever free again."""
    try:
        with urllib.request.urlopen(f"https://index.crates.io/{name[:2]}/{name[2:4]}/{name}", timeout=30) as answer:
            return [json.loads(line)["vers"] for line in answer.read().splitlines()]
    except urllib.error.HTTPError as why:
        if why.code != 404:
            raise
        return []


def main():
    new = []
    for name, version in ours().items():
        versions = published(name)
        if not versions:
            sys.exit(f"::error::`{name}` is not on crates.io yet. Publish the first version yourself: python3 rinko/publish.py")
        if version not in versions:
            new.append(f"-p {name}")
    print(" ".join(new))


if __name__ == "__main__":
    main()
