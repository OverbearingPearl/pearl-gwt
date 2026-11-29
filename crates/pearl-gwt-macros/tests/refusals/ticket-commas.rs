// effects written without a comma.
//
// The macro refuses it, and the message it prints is the grammar.

pearl_gwt_macros::gwt! {
    effects(home env);
    given "a" when "b" then "c"
}

fn main() {}
