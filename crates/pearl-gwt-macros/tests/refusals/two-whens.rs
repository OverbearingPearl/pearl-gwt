// two actions in one story.
//
// The macro refuses it, and the message it prints is the grammar.

pearl_gwt_macros::gwt! {
    given "a" when "b" when "c" then "d"
}

fn main() {}
