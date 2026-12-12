# pearl-gwt

Stories in Given-When-Then clauses, with their side effects in a room.

A test written as the three sentences a person would say: the state it starts
in, the one action it takes, and what is then seen. The `gwt!` macro turns
those sentences into a test whose name *is* the sentences, and hands the body
a `Story` to work inside.

```rust
use pearl_gwt::gwt;

gwt! {
    effects(home);

    given "a story with a room of its own"
    when "it writes a line into the room" {
        std::fs::write(story.file("notes.txt"), "a line\n").unwrap();
    }
    then "the line is there, and HOME points at the room" {
        let text = std::fs::read_to_string(story.file("notes.txt")).unwrap();
        assert_eq!(text, "a line\n");
        assert_eq!(std::env::var_os("HOME").unwrap(), story.home().unwrap());
    }
}
```

That expands to a `#[test]` named

```
given_a_story_with_a_room_of_its_own_when_it_writes_a_line_into_the_room_then_the_line_is_there_and_home_points_at_the_room
```

so a failure in a CI log says what the story was.

## The room, and the machine

A story that needs the machine has to say so:

```
effects(home);            // HOME, USERPROFILE and the XDG directories
effects(env);             // a variable of its own
effects(process);         // a child process
```

Everything reached through `story` lives in a directory of that story's own,
under `target/tmp`, and `HOME` points inside it by default. When the story
ends the environment is put back, the working directory is compared against
what it was, and a story that left anything behind fails with the list of
what it changed and the path of the room it kept. A story that used the
machine without declaring the effect fails before it runs.

`cargo test` runs stories in parallel threads, so the room is where effects
are allowed; a raw `std::env::set_var` in a story that declared nothing is
the one thing the audit cannot see.

## Building

```
make lint     # the check suite in ci/
make test     # the stories in crates/*/tests/
```

## Versions

`0.1.0` is the first release of both crates, and they carry the same number.
A `0.1.x` release adds; it does not change what is already here. The grammar of
`gwt!` is the surface, so a new clause or a new effect is an addition, while
the words `given`, `when`, `then` and `effects` keep their meaning.

A change that cannot be an addition is `0.2.0`. What 0.1 still owes is
behaviour rather than signature: an `async` story that panics is not audited.

## Publishing

The macro is a crate of its own because a `proc-macro` crate may export
nothing else; `pearl-gwt` re-exports `gwt!` and holds `Story`. The two carry
the same version and are published in that order.

`gwt!` expands to `::pearl_gwt::...` paths, so a crate that renames the
dependency breaks its own stories; the name is part of the surface.

A story that declared `home` or `env` holds the environment for as long as it
runs, and the values it wrote are read once more after they are put back, so a
putting back that did not take fails that story rather than the next. A story
begun inside another shares its hold instead of deadlocking on it, which is
how this crate's own stories nest a story inside a story.

## In the family

- **Built on:** `pearl-gwt-macros`, published from the same repository just
  before this crate; it is the `gwt!` proc-macro.
- **Used by:** the stories in [pearl-agent](https://crates.io/crates/pearl-agent)
  and [pearl-keys-playground](https://crates.io/crates/pearl-keys-playground),
  and any crate that names its tests in Given-When-Then.

See [the family map](https://github.com/OverbearingPearl/pearl-agent#the-family) for the whole set.
