use crate::{TestPaginator, build_client};
use tenrai::{
    TenraiAPI,
    schemas::query::{CompanyQuery, PageQueryHelper},
};
TestPaginator!(
    company_search,
    (async |client: &TenraiAPI, page| {
        client
            .company_search(
                CompanyQuery::builder()
                    .page(page)
                    .limit(100_u32)
                    .build()
                    .unwrap(),
            )
            .await
    })
);
