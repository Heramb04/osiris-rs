use osiris_supervisor::places::{Place, Places};
use serde_json::{Value as V, json};
use std::{hint::black_box, io, time::Instant};
fn project(p: &Place) -> V {
    json!([p.label(), p.kind, p.lat, p.lng, p.population, p.capital])
}
fn main() {
    let queries: Vec<V> = serde_json::from_reader(io::stdin().lock()).unwrap();
    let start = Instant::now();
    let places = Places::load();
    let setup = start.elapsed().as_secs_f64() * 1000.;
    let replay = || {
        let rows: Vec<_> = queries
            .iter()
            .map(|q| match q[0].as_str().unwrap() {
                "near" => places
                    .near(
                        q[1].as_f64().unwrap(),
                        q[2].as_f64().unwrap(),
                        q[3].as_f64().unwrap(),
                    )
                    .map_or(V::Null, project),
                "name" => V::Array(
                    places
                        .named(
                            q[1].as_str().unwrap(),
                            &q[2]
                                .as_array()
                                .unwrap()
                                .iter()
                                .filter_map(V::as_str)
                                .collect::<Vec<_>>(),
                        )
                        .into_iter()
                        .map(project)
                        .collect(),
                ),
                _ => V::Array(
                    places
                        .search(q[1].as_str().unwrap(), q[2].as_u64().unwrap() as usize)
                        .into_iter()
                        .map(project)
                        .collect(),
                ),
            })
            .collect();
        serde_json::to_string(&rows).unwrap()
    };
    if std::env::args().nth(1).unwrap() == "audit" {
        println!("{}", replay());
        return;
    }
    println!("{setup}");
    for i in -2..8 {
        let start = Instant::now();
        let n = black_box(replay()).len();
        println!("{} {} {n}", i, start.elapsed().as_secs_f64() * 1000.)
    }
}
