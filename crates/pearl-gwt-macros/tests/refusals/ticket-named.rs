// an effect that is not a name.
//
// The macro refuses it, and the message it prints is the grammar.

pearl_gwt_macros::gwt! {
    effects(1);
    given "a" when "b" then "c"
}

fn main() {}
