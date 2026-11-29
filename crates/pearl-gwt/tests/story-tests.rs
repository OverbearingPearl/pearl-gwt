//! Stories for `pearl-gwt` itself: the name is read from the clauses, and a
//! story that touches the machine has to say so and put it back.

use std::path::Path;
use std::process::Command;

use pearl_gwt::{Payload, Story, gwt};

/// The words a panic left behind, for a story that has to read a failure.
fn said(payload: &Payload) -> String {
    if let Some(text) = payload.downcast_ref::<String>() {
        return text.clone();
    }
    if let Some(text) = payload.downcast_ref::<&str>() {
        return (*text).to_string();
    }
    String::from("<a panic with no words>")
}

gwt! {
    given "a story written as three clauses"
    when "the macro names it"
    then "the name is the clauses in order" {
        assert_eq!(
            std::thread::current().name(),
            Some(concat!(
                "given_a_story_written_as_three_clauses_when_the_macro_names_it",
                "_then_the_name_is_the_clauses_in_order"
            )),
            "the test is not filed under its clauses"
        );
    }
}

gwt! {
    given "a clause written as ␠ (U+2420)"
    when "the macro names it"
    then "the symbol is one underscore and the words keep their order" {
        assert_eq!(
            std::thread::current().name(),
            Some(concat!(
                "given_a_clause_written_as_u_2420_when_the_macro_names_it_then",
                "_the_symbol_is_one_underscore_and_the_words_keep_their_order"
            )),
            "a symbol in a clause produced a name the harness cannot file"
        );
    }
}

gwt! {
    // The hold belongs to the story that takes it, and a story begun inside
    // it shares the hold rather than deadlocking on it. So the outer story
    // takes the hold by declaring `env`, and the inner one takes a room
    // inside it: while the outer holds, no other story can move HOME, and the
    // inner story's putting back is something the outer can read.
    effects(env);

    given "a story that holds the environment"
    when "a story with a home of its own runs inside it" {
        story.env("PEARL_GWT_OUTER", "1");
        let before = std::env::var_os("HOME").unwrap_or_default();
        std::fs::write(story.file("before.txt"), before.to_string_lossy().as_bytes())
            .expect("the room has no before.txt");
        let mut inner =
            Story::begin("inner-home", &["home"], option_env!("CARGO_TARGET_TMPDIR"));
        let inside = std::env::var_os("HOME").expect("the inner story has no HOME");
        assert!(
            Path::new(&inside).starts_with(inner.dir()),
            "HOME is not inside the inner story's room: {}",
            Path::new(&inside).display()
        );
        inner.finish(Ok(()));
    }
    then "HOME is what it was, and the outer variable is still set" {
        let before = std::fs::read_to_string(story.file("before.txt"))
            .expect("the room has lost before.txt");
        let after = std::env::var_os("HOME").unwrap_or_default();
        assert_eq!(
            after.to_string_lossy(),
            before,
            "the old HOME did not come back"
        );
        assert_eq!(
            std::env::var_os("PEARL_GWT_OUTER").as_deref(),
            Some(std::ffi::OsStr::new("1"))
        );
    }
}

/// The name of the story the audit story runs, so that the file it leaves
/// is blamed on it and on nobody else.
const PROBE: &str =
    "given_a_story_that_writes_a_file_into_its_working_directory_when_it_is_run_then_it_fails_and_names_the_file";

gwt! {
    #[test]
    #[ignore = "run by the story below, in a directory of its own"]
    given "a story that writes a file into its working directory"
    when "it is run"
    then "it fails and names the file" {
        let name = "pearl-gwt-probe.txt";
        std::fs::write(name, "a leftover").expect("the probe was not written");
    }
}

gwt! {
    effects(process);
    given "a story that writes into the working directory"
    when "it is run beside no other story"
    then "the run fails and names the file" {
        let exe = std::env::current_exe().expect("the test binary is not named");
        let mut run = Command::new(exe);
        run.arg("--exact")
            .arg(PROBE)
            .arg("--ignored")
            .arg("--test-threads")
            .arg("1");
        let output = story.run(run);
        assert!(
            !output.status.success(),
            "the probe passed with a file in its working directory"
        );
        let told = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            told.contains("pearl-gwt-probe.txt"),
            "the failure does not name the file: {told}"
        );
        assert!(
            told.contains("the story's directory was kept"),
            "the failure does not say where the room was kept: {told}"
        );
    }
}

gwt! {
    given "a story that leaves nothing behind"
    when "it ends"
    then "its room is removed" {
        let mut inner =
            Story::begin("inner-clean", &[], option_env!("CARGO_TARGET_TMPDIR"));
        let note = inner.file("note.txt");
        std::fs::write(&note, "written").expect("the note was not written");
        let room = inner.dir().to_path_buf();
        inner.finish(Ok(()));
        assert!(!room.exists(), "the room was left behind: {}", room.display());
    }
}

gwt! {
    given "a story that declares an effect and never uses it"
    when "it ends"
    then "it fails naming the declaration" {
        let failure = std::panic::catch_unwind(|| {
            let inner = Story::begin(
                "inner-unused",
                &["process"],
                option_env!("CARGO_TARGET_TMPDIR"),
            );
            inner.finish(Ok(()));
        });
        let payload = failure.expect_err("an unused declaration was not caught");
        let told = said(&payload);
        assert!(
            told.contains("effects(process)"),
            "the failure does not name the declaration: {told}"
        );
    }
}

gwt! {
    given "a story that declares no effect"
    when "it asks to start a program"
    then "it fails saying the declaration is missing" {
        let failure = std::panic::catch_unwind(|| {
            let mut inner = Story::begin(
                "inner-undeclared",
                &[],
                option_env!("CARGO_TARGET_TMPDIR"),
            );
            let _ = inner.command("git");
        });
        let payload = failure.expect_err("a program was started without a declaration");
        let told = said(&payload);
        assert!(
            told.contains("effects(process)"),
            "the failure does not name the declaration: {told}"
        );
        assert!(
            told.contains("inner-undeclared"),
            "the failure does not name the story: {told}"
        );
    }
}

gwt! {
    effects(process);
    given "a story that starts a program"
    when "the program lists the tests of this binary"
    then "its output is read back" {
        let exe = std::env::current_exe().expect("the test binary is not named");
        let mut listed = Command::new(exe);
        listed.arg("--list").arg("--format").arg("terse");
        let output = story.run(listed);
        assert!(output.status.success(), "the program failed: {}", output.status);
        let listed = String::from_utf8_lossy(&output.stdout);
        assert!(
            listed.contains("given_a_story_written_as_three_clauses"),
            "the program did not name the stories: {listed}"
        );
    }
}

gwt! {
    effects(process);

    given "a story that starts a program and keeps it"
    when "it reads the child before waiting for it" {
        let exe = std::env::current_exe().expect("the test binary is not named");
        let mut listed = Command::new(exe);
        listed.arg("--list").arg("--format").arg("terse");
        let mut running = story.spawn(listed);
        assert!(
            running.child().id() != 0,
            "the program was started without a process id"
        );
        let output = running.wait();
        let words = String::from_utf8_lossy(&output.stdout);
        assert!(output.status.success(), "the program failed: {}", output.status);
        assert!(
            words.contains("given_a_story_written_as_three_clauses"),
            "the child's words were not read: {words}"
        );
    }
    then "the room it was started in is still there" {
        assert!(story.dir().is_dir(), "the room went away under the story");
    }
}

gwt! {
    #[tokio::test]
    effects(home);

    async
    given "an async story that declares a home"
    when "its body awaits once" {
        tokio::task::yield_now().await;
    }
    then "HOME is the room, and the room outlives the await" {
        let inside = std::env::var_os("HOME").expect("HOME is not set");
        assert!(
            Path::new(&inside).is_dir(),
            "HOME is not the room the story was given: {}",
            Path::new(&inside).display()
        );
        assert!(story.home().is_some(), "the story has no room to name");
    }
}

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
