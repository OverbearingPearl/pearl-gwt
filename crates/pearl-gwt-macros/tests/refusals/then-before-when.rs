// a `then` with no action before it.
//
// The macro refuses it, and the message it prints is the grammar.

pearl_gwt_macros::gwt! {
    given "a" then "b"
}

fn main() {}
