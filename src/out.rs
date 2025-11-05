use std::{collections::HashMap, fs::File, hash::Hash};

use serde::{Deserialize, Serialize};

use super::History;

pub fn foo() -> Tournament {
    let f = File::open("/home/justin/Downloads/7s_open/t.json").unwrap();
    let tournament: Tournament = serde_json::from_reader(f).unwrap();
    tournament
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Tournament {
    tournament: TournamentMeta,
    player: Vec<Player>,
    game: Vec<Game>,
}

impl Tournament {
    pub fn valid_players(&self) -> Vec<Player> {
        self.player
            .clone()
            .into_iter()
            .filter(|x| x.disqualify == 0)
            .collect()
    }
    pub fn get_player(&self, id: i32) -> Player {
        self.player.iter().find(|p| p.id == id).unwrap().clone()
    }
    pub fn construct_history<'a>(&'a self) -> History<'a> {
        let mut out: HashMap<Player, Vec<&Game>> = HashMap::new();
        for game in self.game.iter() {
            if game.p1_id != super::BYE_ID {
                let p1 = self.get_player(game.p1_id);
                out.entry(p1).or_default().push(&game);
            }
            if game.p2_id != super::BYE_ID {
                let p2 = self.get_player(game.p2_id);
                out.entry(p2).or_default().push(&game);
            }
        }
        History::new(out)
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TournamentMeta {
    id: i32,
    name: String,
    rounds: Vec<usize>,
    generated: usize,
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq, Clone)]
pub struct Player {
    pub id: i32,
    pub name: Option<String>,
    pub disqualify: i8, // Should be a bool, but backwards compatibility
}

impl Hash for Player {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Game {
    id: i32,
    p1_id: i32,
    p2_id: i32,
    score1: i32,
    score2: i32,
    played: i8, // Should be a bool, but backwards compatibility (Or is this games.len?)
    games: Vec<usize>,
    round: usize,
}

impl Game {
    pub fn is_bye(&self) -> bool {
        self.p1_id == super::BYE_ID || self.p2_id == super::BYE_ID
    }
    pub fn has_player(&self, player: &Player) -> bool {
        self.p1_id == player.id || self.p2_id == player.id
    }
    pub fn score(&self, player: &Player) -> i32 {
        if self.p1_id == player.id {
            self.score1
        } else if self.p2_id == player.id {
            self.score2
        } else {
            unimplemented!()
        }
    }
}
