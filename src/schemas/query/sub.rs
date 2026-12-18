//! # Sub Queries
//!
//! These queries are mostly used in other queries with the exception of stuff like [SfwQuery] and [PageQuery].
//! Whilst making a sub query is not Undefined Behaviour (UB), The use of such a query is probably not that useful.

use crate::{
    query,
    schemas::{common::AgeRating, query_vec},
};
use derive_builder::Builder;

query!(
/// Filter out anime which are not SFW. NOTE: In some cases it might look like no filtering in done. In these cases, only external relations have been filtered.
SFW {
	/// Filter out: R+, Rx, Hentai, Erotica
    sfw: bool,
    /// Filter out: R+, Rx, Hentai, Erotica, Ecchi
    sfw_strict: bool:(|_, v| format!("sfw-strict={v}")),
}, {});

query!(
/// Basic paginator query. Allows the selection of a different page.
BasicPage {
    /// Page Number
    page: u32,
}, {
    page: "Page must be less than 20k": (|p: &u32| *p > 20000),
});

query!(
/// Full paginator query. Allows the selection of a different page.
Page {
    /// Page Number
    page: u32,
    /// Results per page (Default: 25)
    limit: u32,
}, {
    page: "Page must be less than 20k": (|p: &u32| *p > 20000),
    limit: "Can not request more than 100 entries at once": (|l: &u32| *l > 100),
});

query!(
/// A combination of [SfwQuery] and [BasicPageQuery]
PageSFW {
    page: u32,
    /// Filter out: R+, Rx, Hentai, Erotica
    sfw: bool,
    /// Filter out: R+, Rx, Hentai, Erotica, Ecchi
    sfw_struct: bool:(|_, v| format!("sfw-strict={v}")),
}, {
    page: "Page must be less than 20k": (|p: &u32| *p > 20000),
});

query!(
/// A combination of [SfwQuery] and [PageQuery]
FullPageSFW {
    page: u32,
    /// Filter out: R+, Rx, Hentai, Erotica
    sfw: bool,
    /// Filter out: R+, Rx, Hentai, Erotica, Ecchi
    sfw_struct: bool:(|_, v| format!("sfw-strict={v}")),
    /// Results per page (Default: 25)
    limit: u32,
}, {
    page: "Page must be less than 20k": (|p: &u32| *p > 20000),
    limit: "Can not request more than 100 entries at once": (|l: &u32| *l > 100),
});

query!(
    /// Sub query for getting ids.
    IDs {
        /// Minimum MAL ID (inclusive)
        min_id: u32,
        /// Maximum MAL ID (inclusive)
        max_id: u32,
        /// Only search within the entries whose MAL IDs you choose, such as the ones on a user's list. All other filters and sorting still apply.
        ids: Vec<u32>:query_vec,
        /// Only search within the entries whose MAL IDs you choose, such as the ones on a user's list. All other filters and sorting still apply.
        exclude_ids: Vec<u32>:query_vec,
    }, {
        /il/ min_id:1,
        /il/ max_id:1,
        /vl/ ids:1000,
        /v/  ids:1,
        /v/  exclude_ids:1,
        /vl/ exclude_ids:1000,
    }
);

query!(
    /// Sub query for scoring information
    Score {
        /// Only entries with this exact score. Use [min_score](ScoreQuery::min_score) and [max_score](ScoreQuery::max_score) for a range.
        score: f64,
        /// Only entries with this score or higher
        min_score: f64,
        /// Only entries with this score or lower
        max_score: f64,
        /// Only entries that have been scored by this many users (inclusive) (`>=`)
        min_scored_by: u32,
        /// Only entries that have been scored by this many users (inclusive) (`>=`)
        max_scored_by: u32,
    }, {
        score: "Score must be between 1 and 10 (inclusive)": (|l: &f64| *l < 1.0 || *l > 10.0),
        score: "Score must not have more than 2dp": (|s: &f64| (s * 100.0).fract() != 0.0),
        min_score: "Min Score must be between 0 and 10 (inclusive)": (|l: &f64| *l < 0.0 || *l > 10.0),
        min_score: "Min Score must not have more than 2dp": (|s: &f64| (s * 100.0).fract() != 0.0),
        max_score: "Max Score must be between 1 and 10 (inclusive)": (|l: &f64| *l < 1.0 || *l > 10.0),
        max_score: "Max Score must not have more than 2dp": (|s: &f64| (s * 100.0).fract() != 0.0),
    },
    {
        score:min_score:max_score,
    }
);

query!(
    /// Sub query for scoring information
    NoScore {
        /// Only entries with this score or higher
        min_score: f64,
        /// Only entries with this score or lower
        max_score: f64,
        /// Only entries that have been scored by this many users (inclusive) (`>=`)
        min_scored_by: u32,
        /// Only entries that have been scored by this many users (inclusive) (`>=`)
        max_scored_by: u32,
    }, {
        min_score: "Min Score must be between 0 and 10 (inclusive)": (|l: &f64| *l < 0.0 || *l > 10.0),
        min_score: "Min Score must not have more than 2dp": (|s: &f64| (s * 100.0).fract() != 0.0),
        max_score: "Max Score must be between 1 and 10 (inclusive)": (|l: &f64| *l < 1.0 || *l > 10.0),
        max_score: "Max Score must not have more than 2dp": (|s: &f64| (s * 100.0).fract() != 0.0),
    }
);

query!(
    /// Sub query for scoring information
    MiniScore {
        /// Only entries with this exact score. Use [min_score](ScoreQuery::min_score) and [max_score](ScoreQuery::max_score) for a range.
        score: f64,
        /// Only entries with this score or higher
        min_score: f64,
        /// Only entries with this score or lower
        max_score: f64,
    }, {
        score: "Score must be between 1 and 10 (inclusive)": (|l: &f64| *l < 1.0 || *l > 10.0),
        score: "Score must not have more than 2dp": (|s: &f64| (s * 100.0).fract() != 0.0),
        min_score: "Min Score must be between 0 and 10 (inclusive)": (|l: &f64| *l < 0.0 || *l > 10.0),
        min_score: "Min Score must not have more than 2dp": (|s: &f64| (s * 100.0).fract() != 0.0),
        max_score: "Max Score must be between 1 and 10 (inclusive)": (|l: &f64| *l < 1.0 || *l > 10.0),
        max_score: "Max Score must not have more than 2dp": (|s: &f64| (s * 100.0).fract() != 0.0),
    },
    {
        score:min_score:max_score,
    }
);

query!(
    /// Sub query for year information
    Year {
        /// Calendar year of the aired or published start date. Cannot be combined with [min_year](YearQuery::min_year) or [max_year](YearQuery::max_year). For anime, this can differ from MAL's season year. Multiple years match any selected year.
        year:Vec<u32>:query_vec,
        /// Minimum calendar year of the aired or published start date.
        min_year:u32,
        /// Maximum calendar year of the aired or published start date.
        max_year:u32,
    }, {
        year: "Year must be between 1 and 9999 (inclusive)": (|y: &[u32]| y.iter().any(|y| *y < 1 || *y > 9999)),
        min_year: "Min Year must be between 1 and 9999 (inclusive)": (|y: &u32| *y < 1 || *y > 9999),
        max_year: "Max Year must be between 1 and 9999 (inclusive)": (|y: &u32| *y < 1 || *y > 9999),
    }, {
        year:min_year:max_year,
    }
);

query!(
    /// Sub query for genres
    GenreSub {
        /// List of genres to filter by. Use the ID of the genre.
        genres: Vec<u32>:query_vec,
        /// List of genres to exclude. Use the ID of the genre.
        genres_exclude: Vec<u32>:query_vec,
    },
    {
        /v/  genres:1,
        /v/  genres_exclude:1,
    }
);
query!(
    /// Sub query for age rating
    Rating {
        /// Only {{STRUCT}} with any selected rating. Multiple values match any selected rating.
        rating: Vec<AgeRating>:query_vec,
        /// Exclude entries with any selected rating. Multiple values match any selected rating.
        rating_exclude: Vec<AgeRating>:query_vec,
    },
    {
        rating: "Rating cannot be None": (|r: &[AgeRating]| r.contains(&AgeRating::None)),
        rating_exclude: "Rating Exclude cannot be None": (|r: &[AgeRating]| r.contains(&AgeRating::None)),
    }
);

query!(
    /// Sub query for query parameters
    Query {
        /// The name of the {{STRUCT}} to search for
        query: String:(|_, v| format!("q={v}")),
        /// Only {{STRUCT}} whose title starts with this letter. Cannot be combined with [MagazineQuery::query].
        letter: char,
    },
    {
        query: "Query length is too long": (|q: &String| q.len() > 300),
    },
    {
        query:letter,
    }
);
