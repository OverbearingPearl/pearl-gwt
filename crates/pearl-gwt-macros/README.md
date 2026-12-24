# pearl-gwt-macros

The `gwt!` macro: a story written as Its Given, When and Then clauses, filed
under a name read from them, and run in a room of its own.

Use [`pearl-gwt`](https://crates.io/crates/pearl-gwt), which re-exports this
macro and provides the runtime the story expands to. This crate is an
implementation detail of that one, published because a procedural macro cannot
be exported from a crate that also exports types.

Its 24 compile-time refusals are the documentation of the grammar: a story
that opens with `when`, a `then` that is not the last clause, an effect that
is not one of `home`, `env` and `process`, a clause whose words would make a
name the harness cannot file.

## Versions

`0.1.0` is the first release. A `0.1.x` release adds; it does not change what
is already here. A refusal this crate does not make yet is an addition, and
the refusals it does make are the grammar's document: changing what one says
is what makes a version the next one.

## In the family

- **Built on:** nothing from PEARL.
- **Used by:** `pearl-gwt`.
