builderx
========

Builder-pattern UI DSL for Rust with pluggable adapters.

Crates
- `modules/builderx`: facade re-exporting `bx!`, core traits, and optional adapters.
- `modules/builderx-core`: adapter/attach traits and the default adapter.
- `modules/builderx-macros`: proc-macro implementation of `bx!`.
- `modules/builderx-gpui`: gpui adapter (enable via `builderx` feature `gpui`).

Usage
```rust
use builderx::{bx, AttachChild, AttachChildren};

#[derive(Default, Debug, PartialEq)]
struct Stub(Vec<&'static str>);

impl AttachChild<&'static str> for Stub {
    fn attach_child(mut self, child: &'static str) -> Self {
        self.0.push(child);
        self
    }
}

impl AttachChildren<&'static str> for Stub {
    fn attach_children<I>(mut self, children: I) -> Self
    where
        I: IntoIterator<Item = &'static str>,
    {
        self.0.extend(children);
        self
    }
}

let built = bx! { Stub::default() { "a", ..["b", "c"] } };
assert_eq!(built.0, ["a", "b", "c"]);
```

Docs
- Generate workspace docs without dependencies: `cargo doc --no-deps --workspace`.
- gpui adapter: `cargo doc -p builderx --features gpui`.
