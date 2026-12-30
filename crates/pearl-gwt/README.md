# pearl-gwt

A test is a sentence: the state, the action, and what a person sees
afterwards. `gwt!` writes that sentence as three clauses, files the test under
a name derived from them, and runs the story in a room of its own that is
audited when it ends.

```rust
use pearl_gwt::gwt;

gwt! {
    effects(home);

    given "a story with a room of its own"
    when "it writes a line into the room" {
        std::fs::write(story.file("notes.txt"), "a line\n").ok();
    }
    then "the line is there and HOME points at the room" {
        let notes = std::fs::read_to_string(story.file("notes.txt"))
            .expect("the room has no notes in it");
        assert_eq!(notes, "a line\n");
        assert_eq!(
            story.home().map(std::ffi::OsString::from),
            std::env::var_os("HOME")
        );
    }
}
```

That story is filed as
`given_a_story_with_a_room_of_its_own_when_it_writes_a_line_into_the_room_then_the_line_is_there_and_home_points_at_the_room`,
so the words in the report are the words in the file.

## The room

Every story gets a directory under `CARGO_TARGET_TMPDIR`, named after the
story. `story.file("notes.txt")` hands out a path inside it and refuses
`..` and absolute paths; a story that passes deletes the room, and one that
fails keeps it and prints where it is.

## The effects

A story that touches the machine says so before it does:

```rust,ignore
gwt! {
    effects(process);

    given "a program that prints its arguments"
    when "the story runs it" {
        let output = story.run(std::process::Command::new("echo"));
    }
    then "the words are the story's to read" {
        assert!(story.dir().exists());
    }
}
```

`home`, `env` and `process` are the three tickets. `home` points `HOME`,
`USERPROFILE` and the four `XDG_*` variables at the room; `env` lets a story
set a variable and have it put back; `process` lets it start a program, which
is killed if the story never waits for it. An effect that is used without
being declared fails the story, and one that is declared and never used fails
it too.

## The audit

When a story returns, its room's parent, the working directory, the
environment and the children it started are compared with what they were
before. A story that leaves a file in the working directory, a variable
changed or a program running fails, naming what it did not put back.

A story that declared `home` or `env` holds the environment while it runs, and
the values it wrote are read once more after they are put back, so a putting
back that did not take fails that story rather than the next. A story begun
inside another shares its hold, which is how the crate's own stories nest one
inside a story.

The price, said plainly: the environment audit runs only while the story holds
that hold, so a story that sets a variable without a ticket in another thread
is not caught; and an `async` story is audited when its body returns, not when
it panics.

## Where the names come from

The macro lives in `pearl-gwt-macros`; this crate is the runtime a story
expands to. `gwt!` writes paths rooted at `::pearl_gwt`, so the dependency
cannot be renamed.

Rust 1.101 or newer.

## Versions

`0.1.0` is the first release, and the shape is meant to hold. A `0.1.x`
release adds; it does not change what is already here.

The grammar is the API. A new clause kind or a new effect is an addition; the
words `given`, `when`, `then` and `effects` are the surface and keep their
meaning. A clause's words make the test's name, so rewording one renames a
story rather than breaking a build.

`0.2.0` is where the behaviour still owed lands: an `async` story that panics
is not audited today, and it will be. That is behaviour, not a signature.

## In the family

- **Built on:** `pearl-gwt-macros`, published from the same repository just
  before this crate; it is the `gwt!` proc-macro.
- **Used by:** the stories in the
  [pearl-agent](https://crates.io/crates/pearl-agent) workspace and
  [pearl-keys-playground](https://crates.io/crates/pearl-keys-playground), and any
  crate that names its tests in Given-When-Then.

See [the family map](https://github.com/OverbearingPearl/pearl-agent#the-family) for the whole set.
