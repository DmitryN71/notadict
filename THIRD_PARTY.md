# Third-party work

**lsd2dsl** by Vladimir Mokhovikov (nongeneric), https://github.com/nongeneric/lsd2dsl, MIT licence.
`crates/core/src/formats/lsd.rs`, `bits.rs` and the archive layout in `lsa.rs` are a Rust port
of its decoder, and the
files in `crates/core/tests/fixtures/lsd` come from its test suite. Licence text:
`crates/core/tests/fixtures/lsd/LICENSE`.

**core-js** by Denis Pushkarev, https://github.com/zloirock/core-js, MIT licence.
Its bundle is part of `old.js`, which only WebViews older than the app needs load.

Rust and npm dependencies keep their own licences, see `Cargo.lock` and `package-lock.json`.

The layout of Babylon files was looked up in the documentation and source of pyglossary
(GPL); `bgl.rs` is our own code.
The layout of Slob files is documented by its author, Igor Tkach, at https://github.com/itkach/slob;
`slob.rs` is our own code, and its test files were made by pyglossary.

Not used: lingvoreader / lsdreader. It is published without a licence.
