use crate::{
    TenraiAPI,
    schemas::{
        TenraiIncludesResponse, TenraiPaginatorResponse, TenraiResponse,
        article::{Article, NewsArticle},
        common::{
            External, Forum, Images, MoreInfo, Recommendation, RelationDetails, StatsHistory,
        },
        filter::BasicInfo,
        manga::{Manga, MangaStatistics},
        people::Character,
        query::{
            AdaptedQuery, ArticleQuery, BasicQuery, ExtendedDetailsQuery, ForumQuery,
            MagazineQuery, MangaQuery, NewsArticleQuery, RecommendationQuery, ReviewQuery,
            SfwQuery, StackQuery, StatsHistoryQuery,
        },
        reviews::Review,
        stacks::Stack,
    },
};

/// API Functions related to Manga
impl TenraiAPI {
    /// Search and filter manga
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/manga/GET/manga>
    #[tenrai_macros::example_docs("mal_id", "1")]
    pub async fn manga_search(
        &self,
        query: MangaQuery,
    ) -> crate::Result<TenraiPaginatorResponse<Manga>> {
        Ok(self
            .request(format!("manga{query}"))
            .await?
            .result_paginator()?)
    }
    /// Get details for a manga
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/manga/GET/manga/{id}>
    #[tenrai_macros::example_docs("mal_id", "1")]
    pub async fn manga_details(&self, id: &u32) -> crate::Result<TenraiResponse<Manga>> {
        Ok(self.request(format!("manga/{id}")).await?.result()?)
    }
    /// Get full detailed data for a manga.
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/manga/GET/manga/{id}/full>
    #[tenrai_macros::example_docs("mal_id", "1")]
    pub async fn manga_full_details(
        &self,
        id: &u32,
        query: ExtendedDetailsQuery,
    ) -> crate::Result<TenraiIncludesResponse<Manga>> {
        Ok(self
            .request(format!("manga/{id}/full{query}"))
            .await?
            .result_includes()?)
    }
    /// Get recommendations for a manga
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/manga/GET/manga/{id}/recommendations>
    #[tenrai_macros::example_docs("entry.mal_id", "1")]
    pub async fn manga_recommendations(
        &self,
        id: &u32,
        query: RecommendationQuery,
    ) -> crate::Result<TenraiResponse<Vec<Recommendation>>> {
        Ok(self
            .request(format!("manga/{id}/recommendations{query}"))
            .await?
            .result()?)
    }
    /// Get manga characters
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/manga/GET/manga/{id}/characters>
    #[tenrai_macros::example_docs("character.mal_id", "720")]
    pub async fn manga_characters(
        &self,
        id: &u32,
    ) -> crate::Result<TenraiResponse<Vec<Character>>> {
        Ok(self
            .request(format!("manga/{id}/characters"))
            .await?
            .result()?)
    }
    /// Get news about a manga
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/manga/GET/manga/{id}/news>
    #[tenrai_macros::example_docs("mal_id", "46767949")]
    pub async fn manga_news(
        &self,
        id: &u32,
        query: NewsArticleQuery,
    ) -> crate::Result<TenraiPaginatorResponse<NewsArticle>> {
        Ok(self
            .request(format!("manga/{id}/news{query}"))
            .await?
            .result_paginator()?)
    }
    /// Get featured articles about a manga
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/manga/GET/manga/{id}/articles>
    #[tenrai_macros::example_docs("mal_id", "1969")]
    pub async fn manga_articles(
        &self,
        id: &u32,
        query: ArticleQuery,
    ) -> crate::Result<TenraiPaginatorResponse<Article>> {
        Ok(self
            .request(format!("manga/{id}/articles{query}"))
            .await?
            .result_paginator()?)
    }
    /// Get pictures for a manga
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/manga/GET/manga/{id}/pictures>

    #[tenrai_macros::example_docs(
        "jpg.image_url.as_ref().unwrap()",
        "\"https://cdn.myanimelist.net/images/manga/3/258224.jpg\""
    )]
    pub async fn manga_pictures(&self, id: &u32) -> crate::Result<TenraiResponse<Vec<Images>>> {
        Ok(self
            .request(format!("manga/{id}/pictures"))
            .await?
            .result()?)
    }
    /// Get statistics for a manga
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/manga/GET/manga/{id}/statistics>
    #[tenrai_macros::example_docs("total > 298_197", "overwrite")]
    pub async fn manga_statistics(
        &self,
        id: &u32,
    ) -> crate::Result<TenraiResponse<MangaStatistics>> {
        Ok(self
            .request(format!("manga/{id}/statistics"))
            .await?
            .result()?)
    }
    /// Get historical statistics for a manga
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/manga/GET/manga/{id}/statistics/history>
    #[tenrai_macros::example_docs("score", "Some(9.16)")]
    pub async fn manga_statistics_historyical(
        &self,
        id: &u32,
        query: StatsHistoryQuery,
    ) -> crate::Result<TenraiPaginatorResponse<StatsHistory<MangaStatistics>>> {
        Ok(self
            .request(format!("manga/{id}/statistics/history{query}"))
            .await?
            .result_paginator()?)
    }
    /// Get more information about a manga
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/manga/GET/manga/{id}/moreinfo>
    #[tenrai_macros::example_docs("more_info.is_some()", "overwrite")]
    pub async fn manga_more_info(&self, id: &u32) -> crate::Result<TenraiResponse<MoreInfo>> {
        Ok(self
            .request(format!("manga/{id}/moreinfo"))
            .await?
            .result()?)
    }
    /// Get relations for a manga
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/manga/GET/manga/{id}/relations>
    #[tenrai_macros::example_docs("relation", "tenrai::schemas::common::Relation::Adaptation")]
    pub async fn manga_relations(
        &self,
        id: &u32,
        query: SfwQuery,
    ) -> crate::Result<TenraiResponse<Vec<RelationDetails>>> {
        Ok(self
            .request(format!("manga/{id}/relations{query}"))
            .await?
            .result()?)
    }
    /// Get links to other sites about a manga
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/manga/GET/manga/{id}/external>
    #[tenrai_macros::example_docs("name", "\"Wikipedia\"")]
    pub async fn manga_external(&self, id: &u32) -> crate::Result<TenraiResponse<Vec<External>>> {
        Ok(self
            .request(format!("manga/{id}/external"))
            .await?
            .result()?)
    }
    /// Get user reviews of a manga.
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/manga/GET/manga/{id}/reviews>
    #[tenrai_macros::example_docs("mal_id", "11794")]
    pub async fn manga_reviews(
        &self,
        id: &u32,
        query: ReviewQuery,
    ) -> crate::Result<TenraiPaginatorResponse<Review>> {
        Ok(self
            .request(format!("manga/{id}/reviews/{query}"))
            .await?
            .result_paginator()?)
    }
    /// Get forum topics related to the manga entry. Episode discussion threads only
    ///
    /// NOTE: You can use the official MAL API to fetch the threads themselves by using the thread id.
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/manga/GET/manga/{id}/forum>
    #[tenrai_macros::example_docs("mal_id", "395601")]
    pub async fn manga_forum(
        &self,
        id: &u32,
        query: ForumQuery,
    ) -> crate::Result<TenraiPaginatorResponse<Forum>> {
        Ok(self
            .request(format!("manga/{id}/forum{query}"))
            .await?
            .result_paginator()?)
    }
    /// Get all public interest stacks for an manga
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/manga/GET/manga/{id}/stacks>
    #[tenrai_macros::example_docs("mal_id", "94651")]
    pub async fn manga_stacks(
        &self,
        id: &u32,
        query: StackQuery,
    ) -> crate::Result<TenraiPaginatorResponse<Stack>> {
        Ok(self
            .request(format!("manga/{id}/stacks{query}"))
            .await?
            .result_paginator()?)
    }
    /// Get manga waiting for MAL approval
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/manga/GET/manga/unapproved>
    #[tenrai_macros::example_docs("mal_id", "98559")]
    pub async fn manga_unapproved(
        &self,
        query: BasicQuery,
    ) -> crate::Result<TenraiPaginatorResponse<Manga>> {
        Ok(self
            .request(format!("manga/unapproved{query}"))
            .await?
            .result_paginator()?)
    }
    /// Get manga MAL denied
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/manga/GET/manga/denied>
    #[tenrai_macros::example_docs("mal_id", "45383")]
    pub async fn manga_denied(
        &self,
        query: BasicQuery,
    ) -> crate::Result<TenraiPaginatorResponse<Manga>> {
        Ok(self
            .request(format!("manga/denied{query}"))
            .await?
            .result_paginator()?)
    }
    /// Get manga that have been adapted into anime
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/manga/GET/manga/adapted>
    #[tenrai_macros::example_docs("mal_id", "2")]
    pub async fn manga_adapted(
        &self,
        query: AdaptedQuery,
    ) -> crate::Result<TenraiPaginatorResponse<Manga>> {
        Ok(self
            .request(format!("manga/adapted{query}"))
            .await?
            .result_paginator()?)
    }
    /// Get manga that has been removed from MAL
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/manga/GET/manga/deleted>
    #[tenrai_macros::example_docs("mal_id", "3185")]
    pub async fn manga_deleted(
        &self,
        query: BasicQuery,
    ) -> crate::Result<TenraiPaginatorResponse<Manga>> {
        Ok(self
            .request(format!("manga/deleted{query}"))
            .await?
            .result_paginator()?)
    }
}

// This is wayy too small to be on it's own. And it fits nicely in with manga (as well yeah).
// If this expands, then we break it out.
/// API Functions related to Magazines
impl TenraiAPI {
    /// Search manga magazines
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/magazines/GET/magazines>
    #[tenrai_macros::example_docs("mal_id", "1")]
    pub async fn magazines(
        &self,
        query: MagazineQuery,
    ) -> crate::Result<TenraiPaginatorResponse<BasicInfo>> {
        Ok(self
            .request(format!("magazines{query}"))
            .await?
            .result_paginator()?)
    }
}
