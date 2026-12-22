use crate::{
    TenraiAPI,
    schemas::{
        TenraiPaginatorResponse, anime::Anime, common::Season, filter::SeasonLookup,
        query::SeasonalQuery,
    },
};

/// API Functions related to Seasonal Data
impl TenraiAPI {
    /// Get the anime of a given season
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/seasons/GET/seasons/{year}/{season}>
    #[tenrai_macros::example_docs("mal_id", "58567")]
    pub async fn seasonal_anime(
        &self,
        year: &u32,
        season: &Season,
        query: SeasonalQuery,
    ) -> crate::Result<TenraiPaginatorResponse<Anime>> {
        if *year <= 1000 || *year >= 2999 {
            return Err(crate::errors::TenraiError::Custom(
                "Year must be between 1000 and 2999 (inclusive)",
            ));
        }
        Ok(self
            .request(format!("seasons/{year}/{season}{query}"))
            .await?
            .result_paginator()?)
    }

    /// Get the current season's anime
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/seasons/GET/seasons/now>
    #[tenrai_macros::example_docs("mal_id > 0", "overwrite")]
    pub async fn seasonal_anime_current(
        &self,
        query: SeasonalQuery,
    ) -> crate::Result<TenraiPaginatorResponse<Anime>> {
        Ok(self
            .request(format!("seasons/now{query}"))
            .await?
            .result_paginator()?)
    }
    /// Get the previous season's anime
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/seasons/GET/seasons/previous>
    #[tenrai_macros::example_docs("mal_id > 0", "overwrite")]
    pub async fn seasonal_anime_previous(
        &self,
        query: SeasonalQuery,
    ) -> crate::Result<TenraiPaginatorResponse<Anime>> {
        Ok(self
            .request(format!("seasons/previous{query}"))
            .await?
            .result_paginator()?)
    }
    /// Get announced anime that hasn't aired
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/seasons/GET/seasons/upcoming>
    #[tenrai_macros::example_docs("mal_id > 0", "overwrite")]
    pub async fn seasonal_anime_upcoming(
        &self,
        query: SeasonalQuery,
    ) -> crate::Result<TenraiPaginatorResponse<Anime>> {
        if query.status().is_some() {
            return Err(crate::errors::TenraiError::Custom(
                "anime_upcoming does not accept the `status` parameter",
            ));
        }
        if query.status_exclude().is_some() {
            return Err(crate::errors::TenraiError::Custom(
                "anime_upcoming does not accept the `status_exclude` parameter",
            ));
        }

        Ok(self
            .request(format!("seasons/upcoming{query}"))
            .await?
            .result_paginator()?)
    }
    /// Get every season that can be looked up
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/seasons/GET/seasons>
    #[tenrai_macros::example_docs("seasons.len() >= 1", "overwrite")]
    pub async fn seasonal_all(&self) -> crate::Result<TenraiPaginatorResponse<SeasonLookup>> {
        Ok(self
            .request("seasons".to_string())
            .await?
            .result_paginator()?)
    }
}
