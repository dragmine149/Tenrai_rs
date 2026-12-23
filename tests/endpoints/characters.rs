use crate::{TestPaginator, build_client};
use tenrai::{
    TenraiAPI,
    schemas::query::{CharacterQuery, PageQueryHelper},
};

TestPaginator!(
    character_search,
    (async |client: &TenraiAPI, page| {
        client
            .character_search(
                CharacterQuery::builder()
                    .page(page)
                    .limit(100_u32)
                    .build()
                    .unwrap(),
            )
            .await
    })
);
