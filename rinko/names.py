"""Gives the crates that this fork publishes their names and versions, in the
`Cargo.toml` files, and rust-analyzer's license texts, which each package needs.

    python3 rinko/names.py 0.373.0

`0.373.0` is made from rust-analyzer's `ra_ap_*` 0.0.373. Its last number counts
the versions of the fork on that one.

The other crates of rust-analyzer come from crates.io then, because the fork does
not publish them: only those that name one of ours stay the ones in this
repository. Run twice, it changes nothing.
"""

import pathlib
import re
import shutil
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent
REPOSITORY = "https://github.com/nokola/rust-analyzer"
PUBLISHED = ["mbe", "hir-expand", "test-fixture", "hir-def", "hir-ty", "hir-analysis", "hir-ide", "hir", "ide-db", "ide-diagnostics", "load-cargo"]
# rust-analyzer publishes these as `ra_ap_base_db`, and all others with the name
# they have here: `ra_ap_hir-ide` (.github/workflows/autopublish.yaml there).
WITH_UNDERSCORES = ["base-db", "hir-def", "hir-expand", "hir-ty", "ide-assists", "ide-completion", "ide-db", "ide-diagnostics", "ide-ssr", "proc-macro-api", "proc-macro-srv", "project-model", "test-fixture", "test-utils"]


def original_name(crate):
    return "ra_ap_" + (crate.replace("-", "_") if crate in WITH_UNDERSCORES else crate)


def change(place, edit):
    text = place.read_text(encoding="utf-8")
    now = edit(text)
    if now != text:
        place.write_text(now, encoding="utf-8", newline="\n")


def uses(crate):
    """The crates that this one names, for its tests too."""
    manifest = tomllib.loads((ROOT / "crates" / crate / "Cargo.toml").read_text(encoding="utf-8"))
    return set().union(*(manifest.get(table, {}) for table in ("dependencies", "dev-dependencies", "build-dependencies")))


def crates_that_need_ours(crates):
    found = set(PUBLISHED)
    while more := {crate for crate in crates - found if uses(crate) & found}:
        found |= more
    return found


def name_published(text, crate, version):
    """Its `Cargo.toml`."""
    package, rest = re.split(r"(?=\n\[)", text, maxsplit=1)
    if "\nrepository" not in package:
        package += "repository.workspace = true\n"
    about = re.search(r'^description = "(.*?)\.*(?: Of a fork for Rinko, not from rust-analyzer\'s team\.)?"$', package, re.MULTILINE)[1]
    for name, value in {
        "name": f'"rinko-rust-analyzer-{crate}"',
        "version": f'"{version}"',
        "repository": f'"{REPOSITORY}"\nreadme = "../../RINKO.md"',
        "description": f'"{about}. Of a fork for Rinko, not from rust-analyzer\'s team."',
    }.items():
        package = re.sub(rf"^{name}(\.workspace)? = .*\n(readme = .*\n)?", f"{name} = {value}\n", package, flags=re.MULTILINE)
    # The library is called as the original one: code written for that takes ours.
    library = f'name = "{original_name(crate).replace("-", "_")}"\n'
    if "\n[lib]\n" not in rest:
        rest = f"\n[lib]\n{library}{rest}"
    elif library not in rest:
        rest = rest.replace("\n[lib]\n", f"\n[lib]\n{library}", 1)
    return package + rest


def name_all(text, version, needs_ours):
    """The `Cargo.toml` of the repository."""
    upstream = f"0.0.{version.split('.')[1]}"

    def line(found):
        crate, features = found["crate"], found["features"] or ""
        if crate in PUBLISHED:
            return f'{crate} = {{ package = "rinko-rust-analyzer-{crate}", path = "./crates/{crate}", version = "={version}"{features} }}'
        if crate in needs_ours:
            return f'{crate} = {{ path = "./crates/{crate}", version = "0.0.0"{features} }}'
        return f'{crate} = {{ package = "{original_name(crate)}", version = "={upstream}"{features} }}'

    local = r'^(?P<crate>[\w-]+) = \{ (?:package = "(?:ra_ap_|rinko-rust-analyzer-)[\w-]+", )?(?:path = "\./crates/[\w-]+", )?version = "=?0\.\d+\.\d+"(?P<features>, features = \[[^\]]*\])? \}$'
    start = text.index("# local crates\n")
    end = text.index("\n\n", start)
    return text[:start] + re.sub(local, line, text[start:end], flags=re.MULTILINE) + text[end:]


def main():
    if len(sys.argv) != 2 or not re.fullmatch(r"0\.\d+\.\d+", sys.argv[1]):
        sys.exit(__doc__)
    version = sys.argv[1]
    crates = {place.parent.name for place in (ROOT / "crates").glob("*/Cargo.toml")}
    needs_ours = crates_that_need_ours(crates)
    # crates.io would refuse ours: it does not have the one in this repository.
    missing = sorted((needs_ours - set(PUBLISHED)) & set().union(*map(uses, PUBLISHED)))
    if missing:
        sys.exit(f"Put {', '.join(missing)} into PUBLISHED: a crate in it needs that, and that needs one of ours.")
    change(ROOT / "Cargo.toml", lambda text: name_all(text, version, needs_ours))
    for crate in PUBLISHED:
        change(ROOT / "crates" / crate / "Cargo.toml", lambda text: name_published(text, crate, version))
        for text in ("LICENSE-APACHE", "LICENSE-MIT"):
            shutil.copyfile(ROOT / text, ROOT / "crates" / crate / text)


main()
