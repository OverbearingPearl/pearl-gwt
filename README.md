# pearl-gwt

Stories in Given-When-Then clauses, with their side effects in a room.

`gwt!` names a test with the sentences a person would say, then gives the body a
`Story` whose files and environment are its own. A failure says what the story
was; a story that uses the machine without declaring the effect fails before it
runs.

```rust
use pearl_gwt::gwt;

gwt! {
    effects(home);
    given "a room of its own"
    when "it writes a line" {
        std::fs::write(story.file("notes.txt"), "a line\n").unwrap();
    }
    then "the line is there" {
        assert_eq!(std::fs::read_to_string(story.file("notes.txt")).unwrap(), "a line\n");
    }
}
```

```sh
make lint     # the check suite in ci/
make test     # the stories in crates/*/tests/
```

`ci/` is a subtree of `ci-rust`, shared with the rest of the family.

## Details

| Document | What it holds |
|----------|---------------|
| [docs/stories.md](docs/stories.md) | Grammar, room, effects, nesting, audit |
| [docs/versions.md](docs/versions.md) | Version promise, macro crate split, published name |

## In the family

- **Built on:** `pearl-gwt-macros`, published from this repository just before
  this crate; it is the `gwt!` proc-macro.
- **Used by:** the stories in [pearl-agent](https://github.com/OverbearingPearl/pearl-agent)
  and [pearl-keys-playground](https://github.com/OverbearingPearl/pearl-keys-playground),
  and any crate that names its tests in Given-When-Then.

See [the family map](https://github.com/OverbearingPearl/pearl-agent#the-family)
for the whole set.
