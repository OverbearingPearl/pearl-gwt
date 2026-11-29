// an async story with no runtime named.
//
// The macro refuses it, and the message it prints is the grammar.

pearl_gwt_macros::gwt! {
    async given "a" when "b" then "c"
}

fn main() {}
