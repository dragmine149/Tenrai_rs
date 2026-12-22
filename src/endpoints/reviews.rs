use crate::{
    TenraiAPI,
    schemas::{TenraiPaginatorResponse, query::TopReviewQuery, reviews::Review},
};

/// API Functions related to Reviews
impl TenraiAPI {
    /// Get the latest anime reviews.
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/reviews/GET/reviews/anime>
    #[doc(alias = "reviews_anime_recent")]
    #[doc(alias = "anime_reviews")]
    #[tenrai_macros::example_docs("mal_id", "628293")]
    pub async fn reviews_anime(
        &self,
        query: TopReviewQuery,
    ) -> crate::Result<TenraiPaginatorResponse<Review>> {
        Ok(self
            .request(format!("reviews/anime{query}"))
            .await?
            .result_paginator()?)
    }
    /// Get the latest manga reviews.
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/reviews/GET/reviews/manga>
    #[doc(alias = "reviews_manga_recent")]
    #[doc(alias = "manga_reviews")]
    #[tenrai_macros::example_docs("mal_id", "628269")]
    pub async fn reviews_manga(
        &self,
        query: TopReviewQuery,
    ) -> crate::Result<TenraiPaginatorResponse<Review>> {
        Ok(self
            .request(format!("reviews/manga{query}"))
            .await?
            .result_paginator()?)
    }
}
