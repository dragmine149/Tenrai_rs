use crate::{
    TenraiAPI,
    schemas::{
        TenraiPaginatorResponse, TenraiResponse,
        article::Article,
        common::Images,
        people::{AnimePersonConnection, MangaPersonConnection, Person, VoiceConnection},
        query::{ArticleQuery, PeopleQuery, SfwQuery},
    },
};

/// API Functions related to People
impl TenraiAPI {
    /// Search people, such as VAs, Staff and Authors
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/people/GET/people>
    #[tenrai_macros::example_docs("mal_id", "1")]
    pub async fn people_search(
        &self,
        query: PeopleQuery,
    ) -> crate::Result<TenraiPaginatorResponse<Person>> {
        Ok(self
            .request(format!("people{query}"))
            .await?
            .result_paginator()?)
    }
    /// Get details for a person
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/people/GET/people/{id}>
    #[tenrai_macros::example_docs("mal_id", "1")]
    pub async fn people_details(&self, id: &u32) -> crate::Result<TenraiResponse<Person>> {
        Ok(self.request(format!("people/{id}")).await?.result()?)
    }

    /// Get Full details for a person
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/people/GET/people/{id}/full>
    #[tenrai_macros::example_docs("mal_id", "1")]
    pub async fn people_full_details(
        &self,
        id: &u32,
        query: SfwQuery,
    ) -> crate::Result<TenraiResponse<Person>> {
        Ok(self
            .request(format!("people/{id}/full{query}"))
            .await?
            .result()?)
    }
    /// Get the anime a person worked on
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/people/GET/people/{id}/anime>
    #[tenrai_macros::example_docs("anime.mal_id", "30016")]
    pub async fn people_anime_roles(
        &self,
        id: &u32,
        query: SfwQuery,
    ) -> crate::Result<TenraiResponse<Vec<AnimePersonConnection>>> {
        Ok(self
            .request(format!("people/{id}/anime{query}"))
            .await?
            .result()?)
    }
    /// Get the manga a person worked on
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/people/GET/people/{id}/manga>
    #[tenrai_macros::example_docs("manga.mal_id", "2")]
    pub async fn people_manga_roles(
        &self,
        id: &u32,
        query: SfwQuery,
    ) -> crate::Result<TenraiResponse<Vec<MangaPersonConnection>>> {
        Ok(self
            .request(format!("people/{id}/manga{query}"))
            .await?
            .result()?)
    }
    /// Get a person voice acting roles.
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/people/GET/people/{id}/voices>
    #[tenrai_macros::example_docs("anime.mal_id", "64059")]
    pub async fn people_voices(
        &self,
        id: &u32,
        query: SfwQuery,
    ) -> crate::Result<TenraiResponse<Vec<VoiceConnection>>> {
        Ok(self
            .request(format!("people/{id}/voices{query}"))
            .await?
            .result()?)
    }
    /// Get pictures of a person
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/people/GET/people/{id}/pictures>
    #[tenrai_macros::example_docs(
        "jpg.image_url.as_ref().unwrap()",
        "\"https://cdn.myanimelist.net/images/voiceactors/3/17141.jpg\""
    )]
    pub async fn people_pictures(&self, id: &u32) -> crate::Result<TenraiResponse<Vec<Images>>> {
        Ok(self
            .request(format!("people/{id}/pictures"))
            .await?
            .result()?)
    }
    /// Get featured articles about a person
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/people/GET/people/{id}/articles>
    #[tenrai_macros::example_docs("mal_id", "2230")]
    pub async fn people_articles(
        &self,
        id: &u32,
        query: ArticleQuery,
    ) -> crate::Result<TenraiPaginatorResponse<Article>> {
        Ok(self
            .request(format!("people/{id}/articles{query}"))
            .await?
            .result_paginator()?)
    }
}
