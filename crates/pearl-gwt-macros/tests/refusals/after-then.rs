// a clause after the observation.
//
// The macro refuses it, and the message it prints is the grammar.

pearl_gwt_macros::gwt! {
    given "a" when "b" then "c" given "d"
}

fn main() {}
