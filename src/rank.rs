use std::{collections::HashMap, fs::OpenOptions, io::BufReader};

use anyhow::Result;
use serde::Deserialize;
use serde_json::{Number, Value};

use once_cell::sync::Lazy;

static RANKING: Lazy<HashMap<String, usize>> =
    Lazy::new(|| read_rankings(crate::RATING_LIST, crate::PLAYERS.get().unwrap().clone()).unwrap());

pub fn ranking_diff(p1: &str, p2: &str) -> i32 {
    if p1 == "BYE" || p2 == "BYE" {
        return 0;
    }
    let r1 = *RANKING.get(p1).unwrap() as i32;
    let r2 = *RANKING.get(p2).unwrap() as i32;
    (r1 - r2).abs()
}

struct Rank {}

#[derive(Deserialize, Debug)]
struct Player {
    name: String,
    surname: String,
    country: String, // It's actually an index, but someone made it a string.
    username: String,
    prov: u32, // Idk
}

#[derive(Deserialize, Debug)]
struct Ratings {
    ratings: Vec<Vec<Number>>,
}

impl Ratings {
    fn last_rating(&self) -> f64 {
        self.ratings
            .last()
            .and_then(|arr| arr[1].as_f64())
            .unwrap_or(0.0)
    }
}

pub fn read_rankings(f_name: &str, mut names: Vec<String>) -> Result<HashMap<String, usize>> {
    let reader = BufReader::new(OpenOptions::new().read(true).open(f_name)?);
    let mut v: Value = serde_json::from_reader(reader)?;
    let players: HashMap<usize, Player> = serde_json::from_value(v["players"].take())?;
    let name_to_id: HashMap<String, usize> =
        players.into_iter().map(|(k, v)| (v.username, k)).collect();
    let mut rating_list = HashMap::new();
    let ratings = &v["ratings"];
    for name in names.iter() {
        // Yay, they became strings again, thanks javascript!
        if let Some(data) = name_to_id
            .get(name.as_str())
            .and_then(|id| ratings.get(id.to_string()))
        {
            if let Value::Array(d) = data {
                let rating = d.last().and_then(|arr| arr[1].as_f64()).unwrap_or(0.0);
                rating_list.insert(name.to_string(), rating);
            }
        }
    }
    names.sort_by(|a, b| {
        let r1 = rating_list.get(a).copied().unwrap_or(0.0);
        let r2 = rating_list.get(b).copied().unwrap_or(0.0);
        r2.total_cmp(&r1)
    });
    let rankings = names
        .iter()
        .enumerate()
        .map(|(i, name)| (name.clone(), i))
        .collect();
    Ok(rankings)
}
