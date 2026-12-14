use regex::Regex;
use reqwest::Client;
use std::{collections::HashMap, sync::OnceLock};
use tenrai::schemas::{
    anime::OrderBy,
    common::{Date, Nulls, SortDirection},
    people::CharacterRole,
    query::{
        AnimeQueryBuilder, GenreSubQueryHelper, IdsQueryHelper, PageQueryHelper, RatingQueryHelper,
        ScoreQueryHelper, SfwQueryHelper, YearQueryHelper,
    },
};
use tokio::runtime::Runtime;

static ENDPOINT_DATA: OnceLock<HashMap<String, Vec<String>>> = OnceLock::new();

fn client() -> Client {
    let client = Client::builder()
        .user_agent(format!(
            "Tenrai Rust Client (Tests) - {} ({})",
            env!("CARGO_PKG_VERSION"),
            env!("CARGO_PKG_HOMEPAGE")
        ))
        .build()
        .unwrap();
    client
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

async fn get_data() -> HashMap<String, Vec<String>> {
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
    data
}
fn get_endpoint_params(endpoint: &String) -> Vec<String> {
    ENDPOINT_DATA
        .get_or_init(|| {
            let runtime = Runtime::new().expect("Failed creating runtime");
            let data = runtime.block_on(get_data());
            println!("{data:#?}");
            data
        })
        .get(endpoint)
        .unwrap_or_else(|| panic!("No endpoint found! ({endpoint})"))
        .to_owned()
}

/// Another macro dedicated to making tests...
///
/// As much as the macro still requires dummy values for testing, it is only to build the builder.
/// The values don't need to be anything special.
///
/// # Tests
/// This macro generates one test function. The function purpose is to fetch the API and make sure all the params
/// that endpoint returns have been accounted for.
///
/// # Usage
/// ```ignore
/// ParamTest!(anime, AnimeQueryBuilder, {
///     |builder: &mut AnimeQueryBuilder| {builder.query("e");},
///     |builder: &mut AnimeQueryBuilder| {builder.letter('e');},
///     // ...
/// });
/// ```
/// Note that, they can be stacked
/// ```
/// |builder: &mut AnimeQueryBuilder| {builder.nulls(Nulls::First).order_by(OrderBy::Rank);},
/// ```
/// and both will be parsed at the same time.
macro_rules! ParamTest {
    ($endpoint:ident, $builder:ident, {
    	$(
     		$param:expr,
     	)+
    }) => {
        pastey::paste! {
            #[test]
            pub fn [<test_param_ $endpoint>]() {
            	let mut params = get_endpoint_params(&stringify!($endpoint).replace("_", "-"));
          		$(
            		{
	              		let mut builder = $builder::default();
	              		$param(&mut builder);
	                	let param_details = builder
	                 		.build()
	                   		.expect("Builder should never fail. API changed without updating tests")
	                     	.to_string();
						// println!("{param_details}");
						let parsed = param_details
							.strip_prefix("?")
							.expect("Prefix should always exist")
							.split("&")
							.map(|v| v
								.split_once("=")
								.expect("Value and key pair should always exist").0
								.to_owned()
							)
							.collect::<Vec<String>>();
						for param in parsed {
	                    	let pos = params.iter().position(|v| *v == param);
		                    params.remove(pos.unwrap_or_else(|| panic!("Invalid Query: {param}")));
						}
              		}
               	)+

                if params.len() > 0 {
                	println!("Not Dealt with: {params:?}");
                }
                assert_eq!(params.len(), 0);
            }
        }
    };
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

#[tokio::test]
pub async fn test_parameters() {
    // TenraiAPI::anime_search(&self, query)
    // AnimeQuery::builder().query("e");
    // let mut params = get_endpoint_params(&"anime-search".to_string());
    // assert!(params.iter().position(|v| v == "q").is_some());

    get_data().await;
    assert!(false)
}
