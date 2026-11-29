// a clause that names an escape sequence.
//
// The macro refuses it, and the message it prints is the grammar.

pearl_gwt_macros::gwt! {
    given "a\nb" when "b" then "c"
}

fn main() {}
