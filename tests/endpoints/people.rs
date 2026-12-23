use crate::{TestPaginator, build_client};
use tenrai::{
    TenraiAPI,
    schemas::query::{PageQueryHelper, PeopleQuery},
};

TestPaginator!(
    people_search,
    (async |client: &TenraiAPI, page| {
        client
            .people_search(
                PeopleQuery::builder()
                    .page(page)
                    .limit(100_u32)
                    .build()
                    .unwrap(),
            )
            .await
    })
);
