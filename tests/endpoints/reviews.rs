use crate::{TestPaginator, build_client};
use tenrai::{
    TenraiAPI,
    schemas::query::{PageQueryHelper, TopReviewQuery},
};

TestPaginator!(
    review_anime_recent,
    (async |client: &TenraiAPI, page| {
        client
            .reviews_anime(
                TopReviewQuery::builder()
                    .page(page)
                    .limit(100_u32)
                    .build()
                    .unwrap(),
            )
            .await
    })
);
TestPaginator!(
    review_manga_recent,
    (async |client: &TenraiAPI, page| {
        client
            .reviews_manga(
                TopReviewQuery::builder()
                    .page(page)
                    .limit(100_u32)
                    .build()
                    .unwrap(),
            )
            .await
    })
);
