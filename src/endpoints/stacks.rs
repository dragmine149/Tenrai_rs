use crate::{
    TenraiAPI,
    schemas::{
        TenraiPaginatorResponse, TenraiResponse,
        query::{SfwQuery, StackQuery},
        stacks::Stack,
    },
};

/// API Functions related to Intrest Stacks
impl TenraiAPI {
    ///Search interest stacks. Interest stacks are themed lists of anime or manga made by users.
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/interest-stacks/GET/stacks>
    #[tenrai_macros::example_docs("mal_id", "94982")]
    pub async fn stacks(&self, query: StackQuery) -> crate::Result<TenraiPaginatorResponse<Stack>> {
        Ok(self
            .request(format!("stacks{query}"))
            .await?
            .result_paginator()?)
    }
    /// Get an interest stack by its ID.
    ///
    /// API DOCUMENTATION: <https://api.tenrai.org/documentation#tag/interest-stacks/GET/stacks/{id}>
    #[tenrai_macros::example_docs("mal_id", "6512")]
    pub async fn stacks_details(
        &self,
        id: &u32,
        query: SfwQuery,
    ) -> crate::Result<TenraiResponse<Stack>> {
        Ok(self
            .request(format!("stacks/{id}{query}"))
            .await?
            .result()?)
    }
}
