// a `given` that arrives after the action.
//
// The macro refuses it, and the message it prints is the grammar.

pearl_gwt_macros::gwt! {
    given "a" when "b" given "c" then "d"
}

fn main() {}
