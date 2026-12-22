//! Every struct related to making queries
//!
//! # Query Types
//! There are two different types of queries. `Sub` and `Main`. A `main` query is decided if it's used in an endpoint function, whilst a `sub` is used in a `main` query.
//! A `main` query can be a `sub` query as well.
//!
//! `Sub` queries are not designed to be made by the user.
//!
//! # Sealed Traits
//! For convince in making and using sub-queries. A `sealed` trait exists for every query. This trait just provides setter functions and shouldn't be used externally.
//!
//! # Query Data Types
//! Each query comes with 4 different data types
//! - (*Query) One main type that will be passed into functions
//! - (*QueryBuilder) One builder type for building (derive_builder)
//! - (*QueryBuilderError) One BuilderError for building (derive_builder)
//! - (*QueryHelper) One sealed trait for some functions (related to building)
//!
//! Only the main and builder types should be used in code. The helper trait is sealed as it's intended for the builder functions. (it's also not that useful outside of it)
//!
//! The values stored in the main trait are private and can only be gotten as references. This is to prevent editing of values before sending to the API and hence bypassing the verification done in the builder.
//! You can however do something like `QueryBuilder::from(Query)` to convert it back into a builder. This will consume the `Query` struct in doing so but allow modification of the struct once again.
//!
//! # Re-exports
//! All entries under this module have been re-exported to allow for easier and nicer access. The sub-modules are only used for seperating code.

pub mod main;
pub mod sub;

pub use main::*;
pub use sub::*;

use crate::query_v2;

// query_v2!(Content {
//     sfw: bool,
//     sfw_strict: bool,
// });

// query_v2!(Anime {
//     content: ContentQueryV2,
// });

// fn a() {
//     let sfw = ContentQueryV2::default().sfw();
//     let sfw2 = AnimeQueryV2::default().sfw();
// }
