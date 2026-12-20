//! Query version 2
//!
//! Plans for this version follow closely to what was learnt in the first version. *and somehow it fells like this is going to get a v3 when v2 happens*
//!
//! # Changes in v2
//! - More focus on categorise
//!
//! # Plans for v2
//! - Category support (wasn't a priority until the docs updated to have some...)
//! 	- Current system is a weird mix of `*custom:value:type`, which is terrible...
//! - Documentation support
//! 	- Especially across categories, which should be easier now that we have proc_macros
//! - Documentation -> Examples?
//! 	- Examples should be support for parameters where its a bit harder to work out what they are doing.
//! 	- Hence examples are manually made, and no need to worry about auto-gen.
//! - Integrated test support
//! 	- Macros will generate the tests instead of having to like write the macros again...
//! 	- Not sure how possible this is though, so less of a piority.
//! - Better validation
//! 	- Whilst not terrible, remember which of `il`/`i`/`vl`/`v` to use was a pain...
//! - Toggle functions?
//! 	- Just be existing these functions toggle from state -> state -> state
//! 	- Kinda like enum_cycle.up() or bool = !bool.
//! - Default values
//! 	- This needs to be defined in the macro to work properly, due to not always existing.
//! 	- The only purpose of this is feature-deriven parameters, like `sfw` and `sfw-strict`
//! 	- Stuff like `server_keys` are unaffected. (they are endpoint only anyway...)
//!
//! Of cause, everything good from v1 including:
//! - Parameters requiring/conflicting with other parameters
//! - Formatting parameters for query use. (when name != query param name)
//! - Display giving out the query so `format!("{query}")` is possible.
//! - Converting to and from builders
//! - read-only fields when not in builder mode.

query_v2!(
    SearchList {
        query: String: (|_, v| format!("q={v}")),
        letter: char,
        synopsis: String,
    }
);
query_v2!(
    Genres {
        genres: Vec<u32>:query_vec,
    }
);
query_v2!(Content {
    sfw: bool,
    sfw_strict: bool,
});

query_v2!(
    /// This is some test desription
    AnimeExample {
        // this gets everything from the query.
        // However, can have extra documentation
        search_list: *,
        type_status: {},
        genres: {},
        credits: {},
        // in some cases, a category is allowed.
        va: {
            // these are like normal.
            voice_actors: Vec<u32>,
            voice_language: Vec<VoiceLanguage>,
        },
        music: {},
        ids: {},
        stats: {},
        length: {},
        date: {},
        content: *,
        sort_paging: {},
    }
);

query_v2!(
    /// Some more description
    AnimeStackExample {
        // this only pulls the `query` from the category. The rest is ignored.
        SearchList: (query),
        Stack: {},
        Stats: {},
        Dates: {},
        Variety: {},
        Content: *,
        SortPaging: {},
    }
);

query_v2!(
    AnimeFullExample {
        // this pulls the category
        content: *,

        // and the other fields are like normal
        ids: Vec<u32>,
        mode: Option<Mode>,
    }
);
