use crate::{TestPaginator, build_client};
use tenrai::{
    TenraiAPI,
    schemas::query::{MangaQuery, PageQueryHelper},
};

TestPaginator!(
    manga_search,
    (async |client: &TenraiAPI, page| {
        client
            .manga_search(
                MangaQuery::builder()
                    .page(page)
                    .limit(100_u32)
                    .build()
                    .unwrap(),
            )
            .await
    })
);
