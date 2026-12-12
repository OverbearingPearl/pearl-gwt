# Versions

`0.1.0` is the first release of both crates, and they carry the same number. A
`0.1.x` release adds; it does not change what is already here. The grammar of
`gwt!` is the surface, so a new clause or a new effect is an addition, while
`given`, `when`, `then` and `effects` keep their meaning.

A change that cannot be an addition is `0.2.0`. What 0.1 still owes is behaviour
rather than signature: an `async` story that panics is not audited.

The macro is a crate of its own because a `proc-macro` crate may export nothing
else; `pearl-gwt` re-exports `gwt!` and holds `Story`. The two are published in
that order. `gwt!` expands to `::pearl_gwt::...` paths, so a crate that renames
the dependency breaks its own stories; the name is part of the surface.
