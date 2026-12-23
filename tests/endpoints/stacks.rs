use crate::{TestPaginator, build_client};
use tenrai::{
    TenraiAPI,
    schemas::query::{PageQueryHelper, StackQuery},
};

TestPaginator!(
    stacks,
    (async |client: &TenraiAPI, page| {
        client
            .stacks(
                StackQuery::builder()
                    .page(page)
                    .limit(100_u32)
                    .build()
                    .unwrap(),
            )
            .await
    })
);
