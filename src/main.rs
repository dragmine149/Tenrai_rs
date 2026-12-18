use tenrai::schemas::query::{MagazineQuery, PageQueryHelper};

pub fn main() {
    let query = MagazineQuery::builder()
        .page(20_u32)
        .limit(00_u32)
        .build()
        .unwrap();
    // query.page()
    // query.page().unwrap().limit();
    // query
}
