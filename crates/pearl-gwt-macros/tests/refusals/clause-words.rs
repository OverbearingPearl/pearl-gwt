// a clause whose words make no name.
//
// The macro refuses it, and the message it prints is the grammar.

pearl_gwt_macros::gwt! {
    given "  " when "b" then "c"
}

fn main() {}
