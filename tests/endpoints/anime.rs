use crate::{TestBuilder, build_client};
use tenrai::{
    TenraiAPI,
    schemas::{
        anime::EpisodeOrder,
        common::Nulls,
        query::{AnimeQuery, EpisodeQuery, ExtendedDetailsQuery, PageQueryHelper},
    },
};

#[tokio::test]
#[ignore = "This sends upwards of 300 requests hence takes like a minute or two."]
async fn anime_search() {
    let client = build_client();
    let mut page = 1_u32;
    loop {
        println!("{page}");
        let result = client
            .anime_search(
                AnimeQuery::builder()
                    .page(page)
                    .limit(100_u32)
                    .build()
                    .unwrap(),
            )
            .await
            .expect("This should not fail");
        page += 1;
        if !result.pagination.has_next_page {
            break;
        }
    }
}

TestBuilder!(
    anime_full_details,
    (async |client: &TenraiAPI, rand| {
        client
            .anime_full_details(
                rand,
                ExtendedDetailsQuery::builder()
                    .ids(
                        rand::random_iter()
                            .take(5)
                            .map(|s: i32| s.unsigned_abs())
                            .collect::<Vec<u32>>(),
                    )
                    .build()
                    .unwrap(),
            )
            .await
    })
);
TestBuilder!(
    anime_episodes_nertff,
    (async |client: &TenraiAPI, id| client
        .anime_episodes(
            id,
            EpisodeQuery::builder()
                .order_by(EpisodeOrder::MalId)
                .nulls(Nulls::Exclude)
                .recap(true)
                .filler(false)
                .build()
                .unwrap()
        )
        .await)
);
