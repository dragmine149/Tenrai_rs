use regex::Regex;
use tenrai::schemas::query::AnimeQuery;

async fn fetch_endpoints() -> Vec<String> {
    let main = reqwest::get("https://api.tenrai.org/llms.txt")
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
    let data = reqwest::get(endpoint)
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

async fn get_data() {
    for endpoint in fetch_endpoints().await {
        if endpoint.contains("@") || endpoint.contains("discord") {
            continue;
        }

        println!("{endpoint} - {:?}", fetch_parameters(&endpoint).await)
    }
}

#[tokio::test]
pub async fn test_parameters() {
    println!("{:?}", AnimeQuery::get_parameters());

    // get_data().await;
    assert!(false)
}
