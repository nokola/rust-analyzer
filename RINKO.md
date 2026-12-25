# rust-analyzer's crates, for Rinko

[Rinko](https://github.com/nokola/storvald/tree/main/crates/rinko) runs a Rust project as you save it, and reads it with [rust-analyzer](https://github.com/rust-lang/rust-analyzer)'s crates. [This fork](https://github.com/nokola/rust-analyzer) of rust-analyzer has three changes that Rinko needs, and publishes the crates that have them. It is not from rust-analyzer's team: please report what is wrong with these crates [here](https://github.com/nokola/storvald/issues).

## What is different

All of it is in `hir-ty`, one commit for each, with a test:

1. **A query uses only solver answers it asked for itself.** Else it isn't made again when an edit changes an answer that another query asked for.
2. **A specialized `impl` has the associated types of the `impl` it specializes.** Without it `iter().flatten()` has no item type.
3. **A constant among the arguments is the generic parameter's value**: `vget_lane_u64(vector, 0)` means `vget_lane_u64::<0>(vector)`.

## Use it

```toml
hir-ty = { package = "rinko-rust-analyzer-hir-ty", version = "=0.373.0" }
base-db = { package = "ra_ap_base_db", version = "=0.0.373" }
```

| Crate | In place of |
|---|---|
| `rinko-rust-analyzer-hir-ty` | `ra_ap_hir_ty` |
| `rinko-rust-analyzer-hir-analysis` | `ra_ap_hir-analysis` |
| `rinko-rust-analyzer-hir-ide` | `ra_ap_hir-ide` |
| `rinko-rust-analyzer-hir` | `ra_ap_hir` |
| `rinko-rust-analyzer-ide-db` | `ra_ap_ide_db` |
| `rinko-rust-analyzer-ide-diagnostics` | `ra_ap_ide_diagnostics` |
| `rinko-rust-analyzer-load-cargo` | `ra_ap_load-cargo` |

- `0.373.0` is made from `ra_ap_*` 0.0.373. Take all seven in one version, and rust-analyzer's own crates for the rest, in exactly the version they are made from.
- The libraries keep their names: the one of `rinko-rust-analyzer-hir-ty` is `ra_ap_hir_ty`.

## Work on the fork

The branch `rinko-0.373` is rust-analyzer's tag for `ra_ap_*` 0.0.373 (`2026-12-21`), then one commit for each change, then those that only publish. Keep it like that: a change can go to rust-analyzer as it is.

Rust-analyzer's other crates come from crates.io on this branch, so a change in `crates/hir-def` does nothing here.

Test a change: `cargo test -p rinko-rust-analyzer-hir-ide`. The tests of `hir-ty` are there.

### Publish the first version

crates.io takes a new crate only from a person. After `cargo login`, and with this branch on GitHub:

```sh
python3 rinko/publish.py
```

It takes about 25 minutes, because crates.io takes 5 new crates at once, then one every 10 minutes. Stopped on the way, it goes on when you run it again.

Then give each crate its trusted publisher, so that the next versions need no token: on its page on crates.io, **Settings**, **Trusted Publishing**, **Add**: this repository, `publish-rinko.yml`, environment `crates-io`.

### Publish a new version

1. Raise the last number: `python3 rinko/names.py 0.373.1`, then `cargo update --workspace`.
2. Push. The workflow `publish-rinko` builds the crates, then waits for a person to press **Review deployments** on the run's page.
3. In Storvald: raise the version in `crates/rinko/Cargo.toml`.

### Take a newer rust-analyzer

`ra_ap_*` 0.0.380, for example. The tag is the one of the commit that `.cargo_vcs_info.json` names in [its package](https://static.crates.io/crates/ra_ap_hir_ty/ra_ap_hir_ty-0.0.380.crate).

```sh
git fetch https://github.com/rust-lang/rust-analyzer --tags
git switch -c rinko-0.380 <the new tag>
git cherry-pick 2026-12-21..rinko-0.373
```

- A clash in one of the three changes: read what rust-analyzer did there. When it has the change by now, `git cherry-pick --skip`.
- A clash in a `Cargo.toml` or in `Cargo.lock`: take rust-analyzer's file (`git checkout --ours <file>`), then run the two commands below again.

```sh
python3 rinko/names.py 0.380.0
cargo update --workspace
cargo test -p rinko-rust-analyzer-hir-ide
```

Then the tests of Rinko that need each change, in Storvald (**Try it in Storvald**): `RINKO_ONLY=edits`, `RINKO_ONLY=everyday` and `RINKO_ONLY=constants_among_arguments`, each with `cargo test -p rinko --test same_as_rustc`. Write the new version here and in **Use it**, push the branch, and make it the default one.

### Try it in Storvald before it is published

Give Storvald's `Cargo.toml` the clone's folder for all seven, and take the lines out again before you commit:

```toml
[patch.crates-io]
rinko-rust-analyzer-hir-ty = { path = "../rust-analyzer/crates/hir-ty" }
rinko-rust-analyzer-hir-analysis = { path = "../rust-analyzer/crates/hir-analysis" }
rinko-rust-analyzer-hir-ide = { path = "../rust-analyzer/crates/hir-ide" }
rinko-rust-analyzer-hir = { path = "../rust-analyzer/crates/hir" }
rinko-rust-analyzer-ide-db = { path = "../rust-analyzer/crates/ide-db" }
rinko-rust-analyzer-ide-diagnostics = { path = "../rust-analyzer/crates/ide-diagnostics" }
rinko-rust-analyzer-load-cargo = { path = "../rust-analyzer/crates/load-cargo" }
```

`cargo tree -p rinko -i rinko-rust-analyzer-hir-ty` then shows the clone's folder. When it doesn't, the two versions are different: a patch counts only for the version that Storvald asks for.
