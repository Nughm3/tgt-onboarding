#![warn(missing_docs)]

//! Info trait definition

/// The Info trait provides a single associated method `info` that prints
/// information about a type and its fields.
///
/// It can be derived for structs using the `info-derive` macro.
pub trait Info {
    /// Print information about this type
    fn info();
}
