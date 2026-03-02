use crate::optimize::History;
use anyhow::Result;
use std::collections::HashSet;
use std::default::Default;
use std::fs::OpenOptions;
use std::io::BufWriter;
use std::{collections::HashMap, fs::File, hash::Hash};

use serde::{Deserialize, Serialize};

pub fn read_tournament_file(f_name: &str) -> Result<Tournament> {
    let f = File::open(f_name)?;
    let tournament: Tournament = serde_json::from_reader(f)?;
    Ok(tournament)
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Tournament {
    tournament: TournamentMeta,
    player: Vec<Player>,
    game: Vec<Game>,
    teams: HashMap<String, Vec<String>>,
}

impl Tournament {
    pub fn new(
        tournament: TournamentMeta,
        player: Vec<Player>,
        game: Vec<Game>,
        teams: Vec<Vec<String>>,
    ) -> Self {
        let mut new_teams: HashMap<_, _> = Default::default();
        for val in teams.iter().cloned().flatten() {
            for t in teams.iter() {
                if t.contains(&val) {
                    new_teams.insert(val, t.clone());
                    break;
                }
            }
        }
        Self {
            tournament,
            player,
            game,
            teams: new_teams,
        }
    }

    pub fn shares_team(&self, p1: &Player, p2: &Player) -> bool {
        self.teams
            .get(&p1.name)
            .map(|x| x.contains(&p2.name))
            .unwrap_or(false)
    }

    pub fn known_playtak_ids(&self) -> HashSet<u64> {
        let mut out: HashSet<_> = Default::default();
        for game in self.game.iter() {
            out.extend(game.games.iter().map(|id| *id as u64))
        }
        out
    }

    pub fn set_games_incomplete(&mut self) {
        for g in self.game.iter_mut() {
            g.played = 0;
        }
    }
    pub fn build_player_map(&self) -> HashMap<i32, Player> {
        self.player.iter().cloned().map(|p| (p.id, p)).collect()
    }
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
            if game.played != 1 && !(game.is_bye()) {
                continue;
            }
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
    pub fn add_new_pairings(&mut self, pairings: super::Series) {
        self.tournament.generated += 1;
        let id_offset = self.game.last().map(|x| x.id + 1).unwrap_or(0);
        for (i, pairing) in pairings.into_iter().enumerate() {
            let id = id_offset + i as i32;
            let game = Game::new(
                id,
                pairing.white.id,
                pairing.black.id,
                0,
                0,
                0,
                Default::default(),
                self.tournament.generated,
            );
            self.game.push(game);
            println!("{} vs. {}", pairing.white.name, pairing.black.name);
        }
    }
    pub fn output(&self) -> Result<()> {
        let f = BufWriter::new(
            OpenOptions::new()
                .create(true)
                .truncate(true)
                .write(true)
                .append(false)
                .open("t.json")?,
        );
        serde_json::to_writer_pretty(f, &self)?;
        Ok(())
    }
    pub fn unresolved(&mut self) -> impl Iterator<Item = &mut Game> {
        self.game
            .iter_mut()
            .filter(|g| g.played == 0 && !g.is_bye())
    }
    pub fn print_standings(&self) {
        let history = self.construct_history();
        let mut data: Vec<_> = self
            .player
            .iter()
            .cloned()
            .map(|p| (history.get_score(&p), p))
            .collect();
        data.sort_by_key(|(score, _p)| *score);
        for (score, player) in data {
            println!("{}: {score}", player.name);
        }
    }
    pub fn next_pairing_kind(&self) -> crate::optimize::RoundType {
        let round = self.tournament.generated;
        let num_matches = self.tournament.rounds.get(round).copied().unwrap_or(1);
        if num_matches == 1 {
            crate::optimize::RoundType::Single
        } else {
            crate::optimize::RoundType::Double
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TournamentMeta {
    id: i32,
    name: String,
    rounds: Vec<usize>,
    generated: usize, // This appears to be the index of the "next round" to be generated
}

impl TournamentMeta {
    pub fn new(id: i32, name: String, rounds: Vec<usize>, generated: usize) -> Self {
        Self {
            id,
            name,
            rounds,
            generated,
        }
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq, Clone)]
pub struct Player {
    pub id: i32,
    pub name: String,   // Needs to be a Option to handle const expr for null
    pub disqualify: i8, // Should be a bool, but backwards compatibility
    pub bonus: i32,
}

impl Player {
    pub fn new(id: i32, name: String, disqualify: i8, bonus: i32) -> Self {
        Self {
            id,
            name,
            disqualify,
            bonus,
        }
    }

    pub fn bye() -> Self {
        Player {
            id: crate::BYE_ID,
            name: String::from(""),
            disqualify: 1,
            bonus: 0,
        }
    }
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
    round: usize, // 1-index
}

impl Game {
    pub fn new(
        id: i32,
        p1_id: i32,
        p2_id: i32,
        score1: i32,
        score2: i32,
        played: i8,
        games: Vec<usize>,
        round: usize,
    ) -> Self {
        Self {
            id,
            p1_id,
            p2_id,
            score1,
            score2,
            played,
            games,
            round,
        }
    }
    pub fn get_id(&self) -> i32 {
        self.id
    }
    pub fn p1(&self) -> i32 {
        self.p1_id
    }
    pub fn p2(&self) -> i32 {
        self.p2_id
    }
    pub fn num_games(&self) -> usize {
        self.games.len()
    }
    pub fn add_game(&mut self, id: usize, p1_score: i32, p2_score: i32) {
        self.games.push(id);
        self.score1 += p1_score;
        self.score2 += p2_score;
        if self.num_games() == crate::GAMES_PER_SET {
            self.set_played();
        }
    }
    pub fn set_played(&mut self) {
        self.played = 1;
    }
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
