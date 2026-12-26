# rust-analyzer's crates, for Rinko

[Rinko](https://github.com/nokola/storvald/tree/main/crates/rinko) runs a Rust project as you save it, and reads it with [rust-analyzer](https://github.com/rust-lang/rust-analyzer)'s crates. [This fork](https://github.com/nokola/rust-analyzer) of rust-analyzer has the changes that Rinko needs, and publishes the crates that have them. It is not from rust-analyzer's team: please report what is wrong with these crates [here](https://github.com/nokola/storvald/issues).

## What is different

One commit for each, with a test. Those about names, modules and macros are in `hir-def` (8, 9, 19, 22 and 25 to 30), one is in `mbe` (10), three are in `hir-expand` (11, 16 and 17), one is in `hir-analysis` (21), and the others are in `hir-ty`:

1. **A query uses only solver answers it asked for itself.** Else it isn't made again when an edit changes an answer that another query asked for.
2. **A specialized `impl` has the associated types of the `impl` it specializes.** Without it `iter().flatten()` has no item type.
3. **A constant among the arguments is the generic parameter's value**: `vget_lane_u64(vector, 0)` means `vget_lane_u64::<0>(vector)`.
4. **The bounds of a struct count where its literal is written.** `Flat { iter }` has a parameter `E` that only `where I: Iterator<Item = E>` tells.
5. **A stable method comes before an unstable one of the same name.** Without it `intersperse()` of `itertools` clashes with the one in `Iterator` that nobody can use yet.
6. **A type that can't be is not expected of an argument.** Without it `let one: Pin<&mut dyn Debug> = pin!(5)` wants a helper type of `pin!` to hold a bare `dyn Debug`.
7. **An `impl` for `&mut Local` or `Box<Local>` is found inside of a function**, not only one for `Local`.
8. **A `cfg` that is off leaves an element out of a macro's list too**: `vec![#[cfg(unix)] 1, 2]` has one element on Windows.
9. **Of two `macro_rules!` with one name, the last before the call counts.** rust-analyzer takes the last of the file or the block.
10. **A type that a macro is given is complete.** In `1 as $t << n` with `$t:ty` rust-analyzer reads the `<<` as type arguments, and `rand` gives wrong numbers.
11. **`stringify!` gives the text that rustc gives**: `http.method`, not `http . method`.
12. **A closure holds what it uses after `Alias::Variant`** too, where `Alias` is a `type` for an enum.
13. **`swap_bytes()`, `reverse_bits()` and `black_box()` work in constants**, and so do `to_be_bytes()` and `from_be_bytes()`. The type of `time`'s `Iso8601::DEFAULT` has one.
14. **`extern "C" fn()` is an `Fn` too**, as every safe function since Rust 1.101. rust-analyzer's `ra-ap-rustc_next_trait_solver` is older.
15. **`-a` and `!a` do not need the type of `a` yet**, as since Rust 1.101: `let b = -a; let c: i32 = a;`.
16. **A negative number that a procedural macro makes** is read as `-1`, not as 0. The macros of `time` make such ones: `offset!(-1)`.
17. **A function with `#[rustdoc_skip_body]` is there**: `std::os::unix::fs::symlink()` has that attribute since Rust 1.101.
18. **Types that hold each other twice come to an end**: `x = (y, y); y = (x, x);`. Without a limit on their size rust-analyzer works at them until the memory is full, and so does rustc.
19. **Macros that call themselves twice come to an end**: `($t:tt) => { twice!($t); twice!($t); }`. With the recursion limit alone there are 2^128 calls.
20. **So does an `impl Trait` that holds itself**: `fn deep() -> impl Copy { (deep(), deep(), deep(), deep()) }`.
21. **An associated type without end does not panic** when we ask whether it needs a drop.
22. **Macros that call themselves twice by a path** (`$crate::twice!`) **come to an end** too: at 16,384 macros from one call.
23. **The trait solver goes as deep as rustc** in a program that calls `set_recursion_limit_of_crates()`: to the crate's `#![recursion_limit]`, or 128. Without it the limit is 50: an iterator with 25 calls of `chain()` has no type, and `Queue` of `wgpu` is not known to be `Sync`.
24. **`TypeId::of()` works in constants**: an array can be as long as a list of `TypeId`s.
25. **An `impl` in a constant with a name is found**: `const _IMPL_FOO: () = { impl Foo for Bar {} };`, as older derive macros write it. rust-analyzer looks only into `const _`.
26. **`$crate::std` is there in edition 2015**, as rustc has `extern crate std;` in the root of such a crate. `winapi`'s macros name it so.
27. **`'a'...'z'` and `-1.0` are patterns** too.
28. **A tuple struct whose fields are visible in different modules has a constructor.**
29. **A module's own item hides the one of a glob for others too.** After `pub use std::sync::*; pub struct Condvar;` a `use` of the module by a glob gave the `Condvar` of `std`.
30. **`#[cfg(...)]` counts at a macro call in a block**: `#[cfg(windows)] items!();`.
31. **`include_bytes!()` has the length of its file** in a program that calls `read_included_files()`, and constants can read it. Without it the type is `&[u8; _]`: `static A: &Aligned<[u8]> = &Aligned(*include_bytes!("a.bin"));` has no layout.
32. **`body_diagnostics()` tells what is wrong in one function**, constant or static. `semantic_diagnostics()` asks for the types of every body in the file.

## Use it

```toml
hir-ty = { package = "rinko-rust-analyzer-hir-ty", version = "=0.373.3" }
base-db = { package = "ra_ap_base_db", version = "=0.0.373" }
```

| Crate | In place of |
|---|---|
| `rinko-rust-analyzer-mbe` | `ra_ap_mbe` |
| `rinko-rust-analyzer-hir-expand` | `ra_ap_hir_expand` |
| `rinko-rust-analyzer-test-fixture` | `ra_ap_test_fixture` |
| `rinko-rust-analyzer-hir-def` | `ra_ap_hir_def` |
| `rinko-rust-analyzer-hir-ty` | `ra_ap_hir_ty` |
| `rinko-rust-analyzer-hir-analysis` | `ra_ap_hir-analysis` |
| `rinko-rust-analyzer-hir-ide` | `ra_ap_hir-ide` |
| `rinko-rust-analyzer-hir` | `ra_ap_hir` |
| `rinko-rust-analyzer-ide-db` | `ra_ap_ide_db` |
| `rinko-rust-analyzer-ide-diagnostics` | `ra_ap_ide_diagnostics` |
| `rinko-rust-analyzer-load-cargo` | `ra_ap_load-cargo` |

- `0.373.3` is made from `ra_ap_*` 0.0.373. Take all eleven in one version, and rust-analyzer's own crates for the rest, in exactly the version they are made from.
- The libraries keep their names: the one of `rinko-rust-analyzer-hir-ty` is `ra_ap_hir_ty`.

## Work on the fork

The branch `rinko-0.373` is rust-analyzer's tag for `ra_ap_*` 0.0.373 (`2026-12-21`), then one commit for each change, and between them those that only publish. Keep the two apart: a change can go to rust-analyzer as it is.

Rust-analyzer's other crates come from crates.io on this branch, so a change in `crates/parser` does nothing here. When one is needed there, put the crate into `PUBLISHED` in `rinko/names.py`: the crates that name it have to be there too.

Test a change: `cargo test -p rinko-rust-analyzer-hir-ide`. The tests of `hir-ty` are there. Those of `hir-def`, `hir-expand` and `mbe` are in their own crates.

### Publish the first version

crates.io takes a new crate only from a person. After `cargo login`, and with this branch on GitHub:

```sh
python3 rinko/publish.py
```

It takes about 25 minutes, because crates.io takes 5 new crates at once, then one every 10 minutes. Stopped on the way, it goes on when you run it again.

Then give each crate its trusted publisher, so that the next versions need no token: on its page on crates.io, **Settings**, **Trusted Publishing**, **Add**: this repository, `publish-rinko.yml`, environment `crates-io`.

### Publish a crate that is new in the fork

The same rule holds for it: the workflow says so and stops. With the branch on GitHub, run `python3 rinko/publish.py` again. It publishes this crate, and the new version of all others. Then give the crate its trusted publisher.

### Publish a new version

1. Raise the last number: `python3 rinko/names.py 0.373.4`, then `cargo update --workspace`.
2. Push. The workflow `publish-rinko` builds the crates, then waits for a person to press **Review deployments** on the run's page.
3. In Storvald: raise the version in `crates/rinko/Cargo.toml`.

### Take a newer rust-analyzer

`ra_ap_*` 0.0.380, for example. The tag is the one of the commit that `.cargo_vcs_info.json` names in [its package](https://static.crates.io/crates/ra_ap_hir_ty/ra_ap_hir_ty-0.0.380.crate).

```sh
git fetch https://github.com/rust-lang/rust-analyzer --tags
git switch -c rinko-0.380 <the new tag>
git cherry-pick 2026-12-21..rinko-0.373
```

- A clash in one of the changes: read what rust-analyzer did there. When it has the change by now, `git cherry-pick --skip`.
- A clash in a `Cargo.toml` or in `Cargo.lock`: take rust-analyzer's file (`git checkout --ours <file>`), then run the two commands below again.

```sh
python3 rinko/names.py 0.380.0
cargo update --workspace
cargo test -p rinko-rust-analyzer-hir-ide -p rinko-rust-analyzer-hir-def -p rinko-rust-analyzer-hir-expand -p rinko-rust-analyzer-mbe
```

Then the tests of Rinko that need each change, in Storvald (**Try it in Storvald**): `RINKO_ONLY=edits`, `RINKO_ONLY=everyday`, `RINKO_ONLY=constants_among_arguments`, `RINKO_ONLY=read_as_rustc`, `RINKO_ONLY=left_out_by_cfg`, `RINKO_ONLY=macros_of_one_name`, `RINKO_ONLY=type_fragments`, `RINKO_ONLY=since_1_101`, `RINKO_ONLY=names_and_macros`, `RINKO_ONLY=before_2018`, `RINKO_ONLY=included_files`, `RINKO_ONLY=nested_types` and `RINKO_ONLY=of_one_system`, each with `cargo test -p rinko --test same_as_rustc`. Storvald's `CONTRIBUTING.md` says how to list what rust-analyzer reads wrong in crates that rustc compiled (**How do I check a new rust-analyzer or a new Rust in Rinko?**).

Write the new version here and in **Use it**, push the branch, and make it the default one.

### Try it in Storvald before it is published

Give Storvald's `Cargo.toml` the clone's folder for all eleven, and take the lines out again before you commit:

```toml
[patch.crates-io]
rinko-rust-analyzer-mbe = { path = "../rust-analyzer/crates/mbe" }
rinko-rust-analyzer-hir-expand = { path = "../rust-analyzer/crates/hir-expand" }
rinko-rust-analyzer-test-fixture = { path = "../rust-analyzer/crates/test-fixture" }
rinko-rust-analyzer-hir-def = { path = "../rust-analyzer/crates/hir-def" }
rinko-rust-analyzer-hir-ty = { path = "../rust-analyzer/crates/hir-ty" }
rinko-rust-analyzer-hir-analysis = { path = "../rust-analyzer/crates/hir-analysis" }
rinko-rust-analyzer-hir-ide = { path = "../rust-analyzer/crates/hir-ide" }
rinko-rust-analyzer-hir = { path = "../rust-analyzer/crates/hir" }
rinko-rust-analyzer-ide-db = { path = "../rust-analyzer/crates/ide-db" }
rinko-rust-analyzer-ide-diagnostics = { path = "../rust-analyzer/crates/ide-diagnostics" }
rinko-rust-analyzer-load-cargo = { path = "../rust-analyzer/crates/load-cargo" }
```

`cargo tree -p rinko -i rinko-rust-analyzer-hir-ty` then shows the clone's folder. When it doesn't, the two versions are different: a patch counts only for the version that Storvald asks for.
