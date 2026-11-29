// effects with no semicolon after it.
//
// The macro refuses it, and the message it prints is the grammar.

pearl_gwt_macros::gwt! {
    effects(home)
    given "a" when "b" then "c"
}

fn main() {}
