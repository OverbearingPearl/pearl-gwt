// effects with no list in parentheses.
//
// The macro refuses it, and the message it prints is the grammar.

pearl_gwt_macros::gwt! {
    effects;
    given "a" when "b" then "c"
}

fn main() {}
