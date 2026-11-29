// an effect the crate does not keep.
//
// The macro refuses it, and the message it prints is the grammar.

pearl_gwt_macros::gwt! {
    effects(dir);
    given "a" when "b" then "c"
}

fn main() {}
