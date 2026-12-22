use crate::{
    TenraiAPI,
    schemas::{
        TenraiPaginatorResponse, TenraiResponse,
        article::Article,
        characters::{AnimeCharacterConnection, CharacterDetails, MangaCharacterConnection},
        common::Images,
        people::CharacterVA,
        query::{ArticleQuery, CharacterQuery, SfwQuery},
    },
};

/// API Functions related to Characters
impl TenraiAPI {
    /// Search for characters
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/characters/GET/characters>

    #[tenrai_macros::example_docs("mal_id", "417")]
    pub async fn character_search(
        &self,
        query: CharacterQuery,
    ) -> crate::Result<TenraiPaginatorResponse<CharacterDetails>> {
        Ok(self
            .request(format!("characters{query}"))
            .await?
            .result_paginator()?)
    }
    /// Get details for a character
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/characters/GET/characters/{id}>
    #[tenrai_macros::example_docs("mal_id", "1")]
    pub async fn character_details(
        &self,
        id: &u32,
    ) -> crate::Result<TenraiResponse<CharacterDetails>> {
        Ok(self.request(format!("characters/{id}")).await?.result()?)
    }
    /// Get full details for a character
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/characters/GET/characters/{id}/full>
    #[tenrai_macros::example_docs("mal_id", "1")]
    pub async fn character_full_details(
        &self,
        id: &u32,
        query: SfwQuery,
    ) -> crate::Result<TenraiResponse<CharacterDetails>> {
        Ok(self
            .request(format!("characters/{id}/full{query}"))
            .await?
            .result()?)
    }
    /// Get the anime the character appears in
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/characters/GET/characters/{id}/anime>
    #[tenrai_macros::example_docs("anime.mal_id", "11794")]
    pub async fn character_anime_appearance(
        &self,
        id: &u32,
        query: SfwQuery,
    ) -> crate::Result<TenraiResponse<Vec<AnimeCharacterConnection>>> {
        Ok(self
            .request(format!("characters/{id}/anime{query}"))
            .await?
            .result()?)
    }
    /// Get the manga a character appears in
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/characters/GET/characters/{id}/manga>
    #[tenrai_macros::example_docs("manga.mal_id", "173")]
    pub async fn character_manga_appearance(
        &self,
        id: &u32,
        query: SfwQuery,
    ) -> crate::Result<TenraiResponse<Vec<MangaCharacterConnection>>> {
        Ok(self
            .request(format!("characters/{id}/manga{query}"))
            .await?
            .result()?)
    }
    /// Get a character voice actors
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/characters/GET/characters/{id}/voices>
    #[tenrai_macros::example_docs("person.mal_id", "11")]
    pub async fn character_voice_actors(
        &self,
        id: &u32,
    ) -> crate::Result<TenraiResponse<Vec<CharacterVA>>> {
        Ok(self
            .request(format!("characters/{id}/voices"))
            .await?
            .result()?)
    }
    /// Get the pictures for a character
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/characters/GET/characters/{id}/pictures>
    #[tenrai_macros::example_docs(
        "jpeg.image_url.as_ref().unwrap()",
        "\"https://cdn.myanimelist.net/images/characters/10/34138.jpg\""
    )]
    pub async fn character_pictures(&self, id: &u32) -> crate::Result<TenraiResponse<Vec<Images>>> {
        Ok(self
            .request(format!("characters/{id}/pictures"))
            .await?
            .result()?)
    }
    /// Get featured articles about a character
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/characters/GET/characters/{id}/articles>

    #[tenrai_macros::example_docs("mal_id", "2061")]
    pub async fn character_articles(
        &self,
        id: &u32,
        query: ArticleQuery,
    ) -> crate::Result<TenraiPaginatorResponse<Article>> {
        Ok(self
            .request(format!("characters/{id}/articles{query}"))
            .await?
            .result_paginator()?)
    }
}
