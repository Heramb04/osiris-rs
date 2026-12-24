use osiris_supervisor::frames::{mime, still};
use serde_json::{Value, json};
fn main() {
    let inputs: Vec<Value> = serde_json::from_reader(std::io::stdin().lock()).unwrap();
    for item in inputs {
        let result = if let Some(input) = item.get("bytes") {
            let bytes: Vec<u8> = serde_json::from_value(input.clone()).unwrap();
            json!(mime(&bytes))
        } else {
            json!(still(&item))
        };
        println!("{result}")
    }
}
