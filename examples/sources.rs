use osiris_supervisor::camera_sources::{Answer, Source};
use serde_json::{Value, json};
fn main() {
    let inputs: Vec<Value> = serde_json::from_reader(std::io::stdin().lock()).unwrap();
    for item in inputs {
        let q = serde_json::from_value(item["query"].clone()).unwrap();
        let answer = Source::parse(item["kind"].as_str().unwrap(), &q).map_or(
            Answer::Error(400),
            |source| {
                source.answer(
                    item["status"].as_u64().unwrap() as u16,
                    item["body"].as_str().unwrap(),
                )
            },
        );
        let out = match answer {
            Answer::Redirect(url) => json!([302, url, null]),
            Answer::Jpeg(bytes) => json!([
                200,
                null,
                bytes.iter().map(|b| format!("{b:02x}")).collect::<String>()
            ]),
            Answer::Error(status) => json!([status, null, null]),
        };
        println!("{out}");
    }
}
