use tenrai::{
    TenraiAPI,
    schemas::{
        common::IDList,
        query::{MagazineQuery, MangaIdsQuery, PageQueryHelper, QueryQueryHelper},
    },
};

#[tokio::main]
pub async fn main() {
    let query = MagazineQuery::builder()
        .query("e")
        .page(20_u32)
        .limit(00_u32)
        .build()
        .unwrap();
    // query.page()
    // query.page().unwrap().limit();
    // query
    //
    let api = TenraiAPI::new(None);
    matches!(
        api.manga_ids(MangaIdsQuery::default()).await.unwrap().data,
        IDList::IDs(_)
    );
}
