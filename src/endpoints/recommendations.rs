use crate::{
    TenraiAPI,
    schemas::{TenraiPaginatorResponse, common::FullRecommendationInfo, query::FullPageSfwQuery},
};

/// API Functions related to Recommendations
impl TenraiAPI {
    /// Get the latest anime recommendations from users
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/recommendations/GET/recommendations/anime>

    #[tenrai_macros::example_docs("mal_id", "\"4081-64326\"")]
    pub async fn recommendations_anime_recent(
        &self,
        query: FullPageSfwQuery,
    ) -> crate::Result<TenraiPaginatorResponse<FullRecommendationInfo>> {
        Ok(self
            .request(format!("recommendations/anime{query}"))
            .await?
            .result_paginator()?)
    }
    /// Get the latest manga recommendations from users
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/recommendations/GET/recommendations/manga>
    #[tenrai_macros::example_docs("mal_id", "\"60783-99575\"")]
    pub async fn recommendations_manga_recent(
        &self,
        query: FullPageSfwQuery,
    ) -> crate::Result<TenraiPaginatorResponse<FullRecommendationInfo>> {
        Ok(self
            .request(format!("recommendations/manga{query}"))
            .await?
            .result_paginator()?)
    }
}
