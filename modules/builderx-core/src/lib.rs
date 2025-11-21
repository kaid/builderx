//! Core traits for the builderx DSL (builder-pattern adapters).
//!
//! These traits define how the `bx!` macro talks to concrete UI toolkits. Adapters
//! bridge between a generic builder syntax and a specific “attach child/children”
//! API that each toolkit exposes.
//!
//! ## Picking an integration style
//! - If you control the builder type (or it already has attach semantics), implement
//!   [`AttachChild`] / [`AttachChildren`] and use [`DefaultAdapter`] for the most
//!   ergonomic path—no adapter type needed.
//! - If the builder is foreign or needs custom glue, implement [`BxAdapter`] +
//!   [`CanAttach`] / [`CanAttachMany`] on a small adapter type instead.

/// Adapter hook to make the builder DSL agnostic to concrete APIs.
///
/// # Examples
/// Implement a custom adapter that forwards to methods on your builder type:
/// ```rust
/// use builderx_core::{BxAdapter, CanAttach, CanAttachMany};
///
/// #[derive(Default, Debug, PartialEq)]
/// struct MyBuilder(Vec<&'static str>);
///
/// impl MyBuilder {
///     fn push_one(mut self, child: &'static str) -> Self {
///         self.0.push(child);
///         self
///     }
///
///     fn push_many<I>(mut self, children: I) -> Self
///     where
///         I: IntoIterator<Item = &'static str>,
///     {
///         self.0.extend(children);
///         self
///     }
/// }
///
/// struct MyAdapter;
///
/// impl BxAdapter for MyAdapter {}
///
/// impl CanAttach<MyBuilder, &'static str> for MyAdapter {
///     fn do_attach(builder: MyBuilder, child: &'static str) -> MyBuilder {
///         builder.push_one(child)
///     }
/// }
///
/// impl<I> CanAttachMany<MyBuilder, I, &'static str> for MyAdapter
/// where
///     I: IntoIterator<Item = &'static str>,
/// {
///     fn do_attach_many(builder: MyBuilder, children: I) -> MyBuilder {
///         builder.push_many(children)
///     }
/// }
///
/// let built = MyAdapter::attach_many(MyAdapter::attach(MyBuilder::default(), "a"), ["b", "c"]);
/// assert_eq!(built.0, ["a", "b", "c"]);
/// ```
pub trait BxAdapter {
    /// Build or wrap the initial builder for a tag. Override when the underlying
    /// toolkit requires additional setup on each new element.
    fn start<B>(builder: B) -> B {
        builder
    }

    /// Attach a single child to the builder using the adapter-specific glue.
    fn attach<B, C>(builder: B, child: C) -> B
    where
        Self: CanAttach<B, C>,
    {
        <Self as CanAttach<B, C>>::do_attach(builder, child)
    }

    /// Attach an iterator of children to the builder using the adapter-specific
    /// glue. Prefer this for spread (`..iter`) children to avoid intermediate
    /// allocations where possible.
    fn attach_many<B, I, C>(builder: B, children: I) -> B
    where
        Self: CanAttachMany<B, I, C>,
    {
        <Self as CanAttachMany<B, I, C>>::do_attach_many(builder, children)
    }
}

/// Trait for builders that can accept a single child value. Implement this on
/// your toolkit’s builder type when you want to opt into the default adapter.
pub trait AttachChild<C>: Sized {
    fn attach_child(self, child: C) -> Self;
}

/// Trait for builders that can accept an iterator of child values. Implement
/// alongside [`AttachChild`] to handle spread (`..iter`) children efficiently.
pub trait AttachChildren<C>: Sized {
    fn attach_children<I>(self, children: I) -> Self
    where
        I: IntoIterator<Item = C>;
}

/// Marker/behavior for adapter-specific single-child support.
pub trait CanAttach<B, C> {
    fn do_attach(builder: B, child: C) -> B;
}

/// Marker/behavior for adapter-specific multi-child support.
pub trait CanAttachMany<B, I, C> {
    fn do_attach_many(builder: B, children: I) -> B;
}

/// Default adapter that delegates to `AttachChild` / `AttachChildren`. Use this
/// when your builder already implements those extension traits.
pub struct DefaultAdapter;

impl BxAdapter for DefaultAdapter {}

impl<B, C> CanAttach<B, C> for DefaultAdapter
where
    B: AttachChild<C>,
{
    #[inline]
    fn do_attach(builder: B, child: C) -> B {
        builder.attach_child(child)
    }
}

impl<B, I, C> CanAttachMany<B, I, C> for DefaultAdapter
where
    B: AttachChildren<C>,
    I: IntoIterator<Item = C>,
{
    #[inline]
    fn do_attach_many(builder: B, children: I) -> B {
        builder.attach_children(children)
    }
}
