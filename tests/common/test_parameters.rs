use fs2::FileExt;
use regex::Regex;
use reqwest::Client;
use std::{
    collections::HashMap,
    fs::{File, OpenOptions},
    io::{Read, Seek, SeekFrom, Write},
};
use tenrai::schemas::{
    anime::OrderBy,
    common::{Date, Nulls, SortDirection},
    filter::MagazineOrder,
    people::CharacterRole,
    query::{
        AnimeQueryBuilder, GenreSubQueryHelper, IdsQueryHelper, MagazineQueryBuilder,
        PageQueryHelper, QueryQueryHelper, RatingQueryHelper, ScoreQueryHelper, SfwQueryHelper,
        YearQueryHelper,
    },
};

use crate::ParamTest;
fn client() -> Client {
    Client::builder()
        .user_agent(format!(
            "Tenrai Rust Client (Tests) - {} ({})",
            env!("CARGO_PKG_VERSION"),
            env!("CARGO_PKG_HOMEPAGE")
        ))
        .build()
        .unwrap()
}

async fn fetch_endpoints() -> Vec<String> {
    let main = client()
        .get("https://api.tenrai.org/llms.txt")
        .send()
        .await
        .expect("Failed to get llms")
        .text()
        .await
        .expect("Failed to process llms");

    let regex = Regex::new(r"(?mu)- \[.*]\((.*)\):").unwrap();

    regex
        .captures_iter(&main)
        .map(|endpoint| endpoint.get(1).unwrap().as_str().to_string())
        .collect::<Vec<String>>()
}
async fn fetch_parameters(endpoint: &String) -> Vec<String> {
    // println!("{endpoint}");
    let data = client()
        .get(endpoint)
        .send()
        .await
        .expect("Failed to get endpoint")
        .text()
        .await
        .expect("Failed to process text");

    let regex = Regex::new(r"(?mu)- (.*) \(query\):").unwrap();
    regex
        .captures_iter(&data)
        .map(|param| param.get(1).unwrap().as_str().replace("`", ""))
        .collect()
}

#[tokio::test]
#[ignore = "Please run via the script tests/endpoints.sh"]
async fn test_data_param_get() {
    let mut data = HashMap::new();

    for endpoint in fetch_endpoints().await {
        if endpoint.contains("@") || endpoint.contains("discord") {
            continue;
        }
        let params = fetch_parameters(&endpoint).await;
        let name = endpoint
            .split("/")
            .last()
            .unwrap()
            .strip_suffix(".md")
            .unwrap()
            .to_owned();
        data.insert(name, params);
    }

    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open("tests/common/endpoints.json")
        .expect("Failed to open file");

    file.set_len(0).expect("Failed to reset file (len)");
    file.seek(SeekFrom::Start(0))
        .expect("Failed to reset file (seek)");
    file.write_all(&serde_json::to_vec(&data).expect("How??"))
        .expect("Failed to re-write file");
    file.sync_all().expect("Failed to flush data");
}

fn read_endpoint_file(file: &mut File, endpoint: &String) -> Vec<String> {
    let mut contents = String::new();
    file.read_to_string(&mut contents)
        .expect("Failed to read file");

    let mut data: HashMap<String, Vec<String>> =
        serde_json::from_str(&contents).expect("Failed to convert endpoints to json");

    let params = data
        .remove(endpoint)
        .unwrap_or_else(|| panic!("Endpoint not found: {endpoint}!"));
    file.set_len(0).expect("Failed to reset file (len)");
    file.seek(SeekFrom::Start(0))
        .expect("Failed to reset file (seek)");

    file.write_all(&serde_json::to_vec(&data).expect("How??"))
        .expect("Failed to re-write file");
    file.sync_all().expect("Failed to flush data");

    params
}

fn get_endpoints_params_file(endpoint: &String) -> Vec<String> {
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .open("tests/common/endpoints.json")
        .expect(
            "Failed to open endpoints. Please run this via the helper script (tests/endpoints.sh)",
        );

    file.lock_exclusive().expect("Failed to lock endpoints");
    let result = read_endpoint_file(&mut file, endpoint);
    file.unlock().expect("Failed to unlock file");
    result
}

#[test]
#[ignore = "Please run via the script tests/endpoints.sh"]
fn test_data_param_all() {
    let mut file = OpenOptions::new()
        .read(true)
        .open("tests/common/endpoints.json")
        .expect(
            "Failed to open endpoints. Please run this via the helper script (tests/endpoints.sh)",
        );
    let mut content = String::new();
    file.read_to_string(&mut content)
        .expect("Failed to read file");
    let data: HashMap<String, Vec<String>> =
        serde_json::from_str(&content).expect("Failed to translate json");
    assert_eq!(data.len(), 0);
}

ParamTest!(anime, AnimeQueryBuilder, {
    |builder: &mut AnimeQueryBuilder| {builder.query("e");},
    |builder: &mut AnimeQueryBuilder| {builder.letter('e');},
    |builder: &mut AnimeQueryBuilder| {builder.anime_type(vec![]);},
    |builder: &mut AnimeQueryBuilder| {builder.anime_type_exclude(vec![]);},
    |builder: &mut AnimeQueryBuilder| {builder.status(vec![]);},
    |builder: &mut AnimeQueryBuilder| {builder.status_exclude(vec![]);},
    |builder: &mut AnimeQueryBuilder| {builder.rating(vec![]);},
    |builder: &mut AnimeQueryBuilder| {builder.rating_exclude(vec![]);},
    |builder: &mut AnimeQueryBuilder| {builder.source(vec![]);},
    |builder: &mut AnimeQueryBuilder| {builder.source_exclude(vec![]);},
    |builder: &mut AnimeQueryBuilder| {builder.has_trailer(false);},
    |builder: &mut AnimeQueryBuilder| {builder.streaming_service(vec![]);},
    |builder: &mut AnimeQueryBuilder| {builder.has_relations(false);},
    |builder: &mut AnimeQueryBuilder| {builder.genres(vec![]);},
    |builder: &mut AnimeQueryBuilder| {builder.genres_exclude(vec![]);},
    |builder: &mut AnimeQueryBuilder| {builder.producers(vec![]);},
    |builder: &mut AnimeQueryBuilder| {builder.producers_exclude(vec![]);},
    |builder: &mut AnimeQueryBuilder| {builder.staff(vec![]);},
    |builder: &mut AnimeQueryBuilder| {builder.characters(vec![]);},
    |builder: &mut AnimeQueryBuilder| {builder.character_role(CharacterRole::Main);},
    |builder: &mut AnimeQueryBuilder| {builder.voice_actors(vec![]);},
    |builder: &mut AnimeQueryBuilder| {builder.voice_language(vec![]);},
    |builder: &mut AnimeQueryBuilder| {builder.ids(vec![]);},
    |builder: &mut AnimeQueryBuilder| {builder.exclude_ids(vec![]);},
    |builder: &mut AnimeQueryBuilder| {builder.min_id(1_u32);},
    |builder: &mut AnimeQueryBuilder| {builder.max_id(1_u32);},
    |builder: &mut AnimeQueryBuilder| {builder.score(4.0);},
    |builder: &mut AnimeQueryBuilder| {builder.min_score(2.0);},
    |builder: &mut AnimeQueryBuilder| {builder.max_score(3.0);},
    |builder: &mut AnimeQueryBuilder| {builder.min_scored_by(0_u32);},
    |builder: &mut AnimeQueryBuilder| {builder.max_scored_by(0_u32);},
    |builder: &mut AnimeQueryBuilder| {builder.min_reviews(0_u32);},
    |builder: &mut AnimeQueryBuilder| {builder.max_reviews(0_u32);},
    |builder: &mut AnimeQueryBuilder| {builder.min_members(0_u32);},
    |builder: &mut AnimeQueryBuilder| {builder.max_members(0_u32);},
    |builder: &mut AnimeQueryBuilder| {builder.min_favorites(0_u32);},
    |builder: &mut AnimeQueryBuilder| {builder.max_favorites(0_u32);},
    |builder: &mut AnimeQueryBuilder| {builder.min_episodes(1_u32);},
    |builder: &mut AnimeQueryBuilder| {builder.max_episodes(1_u32);},
    |builder: &mut AnimeQueryBuilder| {builder.year(vec![]);},
    |builder: &mut AnimeQueryBuilder| {builder.min_year(2000_u32);},
    |builder: &mut AnimeQueryBuilder| {builder.max_year(2026_u32);},
    |builder: &mut AnimeQueryBuilder| {builder.season(vec![]);},
    |builder: &mut AnimeQueryBuilder| {builder.season_year(vec![]);},
    |builder: &mut AnimeQueryBuilder| {builder.broadcast_day(vec![]);},
    |builder: &mut AnimeQueryBuilder| {builder.start_date(Date::default());},
    |builder: &mut AnimeQueryBuilder| {builder.end_date(Date::default());},
    |builder: &mut AnimeQueryBuilder| {builder.added_after(Date::default());},
    |builder: &mut AnimeQueryBuilder| {builder.added_before(Date::default());},
    |builder: &mut AnimeQueryBuilder| {builder.sfw(true);},
    |builder: &mut AnimeQueryBuilder| {builder.sfw_strict(true);},
    |builder: &mut AnimeQueryBuilder| {builder.unapproved(true);},
    |builder: &mut AnimeQueryBuilder| {builder.sort(SortDirection::Ascending);},
    |builder: &mut AnimeQueryBuilder| {builder.nulls(Nulls::First).order_by(OrderBy::Rank);},
    |builder: &mut AnimeQueryBuilder| {builder.page(0_u32);},
    |builder: &mut AnimeQueryBuilder| {builder.limit(0_u32);},
});

ParamTest!(magazines, MagazineQueryBuilder, {
    |builder: &mut MagazineQueryBuilder| {builder.query("something");},
    |builder: &mut MagazineQueryBuilder| {builder.letter('c');},
    |builder: &mut MagazineQueryBuilder| {builder.sfw(true);},
    |builder: &mut MagazineQueryBuilder| {builder.sfw_strict(true);},
    |builder: &mut MagazineQueryBuilder| {builder.order_by(MagazineOrder::Name);},
    |builder: &mut MagazineQueryBuilder| {builder.sort(SortDirection::Ascending);},
    |builder: &mut MagazineQueryBuilder| {builder.page(0_u32);},
    |builder: &mut MagazineQueryBuilder| {builder.limit(0_u32);},
});
