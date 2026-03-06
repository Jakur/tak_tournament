use std::{
    collections::{HashMap, HashSet},
    fs::OpenOptions,
    io::Write,
};

use crate::Tournament;

use super::Player;
use anyhow::Result;
use serde::Deserialize;

// Game parameters
const SIZE: usize = 6;
const TIMER: u64 = 900;
const INC: u64 = 15;
const EXTRA: u64 = 0;

// Query parameters
const LIMIT: usize = 25;
const HTTP_TIMEOUT: u64 = 5;
const SLEEP_MILLIS: u64 = 100;

pub fn query(
    last_known_id: u64,
    player_map: &HashMap<i32, Player>,
    tournament: &mut Tournament,
) -> Result<usize> {
    let mut q_log = std::io::BufWriter::new(
        OpenOptions::new()
            .create(true)
            .append(true)
            .open("query_log.csv")?,
    );
    let mut last = u64::MAX;
    let mut page = 0;
    let mut counter = 0;
    let playtak_ids = tournament.known_playtak_ids();
    while last > last_known_id {
        let mut payload = do_request(page)?;
        payload.drop_known_games(&playtak_ids);
        counter = 0;
        last = payload.items.last().map(|x| x.id).unwrap_or(last);
        for game in tournament.unresolved() {
            let p1 = player_map.get(&game.p1()).unwrap();
            let p2 = player_map.get(&game.p2()).unwrap();
            for data in payload.items.iter() {
                let outcome = GameResult::from_playtak(&data.result);
                if let GameResult::Unresolved = outcome {
                    continue; // Incomplete game, ignore
                }
                if (p1.name == data.player_white || p1.name == data.player_black)
                    && (p2.name == data.player_white || p2.name == data.player_black)
                {
                    // Figure out sides
                    let (s1, s2) = if p1.name == data.player_white {
                        (outcome.white_score(), outcome.black_score())
                    } else {
                        (outcome.black_score(), outcome.white_score())
                    };
                    game.add_game(data.id as usize, s1, s2);
                    data.write_short(&mut q_log)?;
                }
            }
            counter += 1;
        }
        // No more games left to resolve, stop querying
        if counter == 0 {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(SLEEP_MILLIS));
        page += 1;
    }
    Ok(counter) // Number of games left unresolved
}

#[derive(Debug, Clone, Copy)]
pub enum GameResult {
    WhiteWin,
    BlackWin,
    Draw,
    Unresolved,
}

impl GameResult {
    pub fn from_playtak(s: &str) -> Self {
        if s == "F-0" || s == "R-0" || s == "1-0" {
            return Self::WhiteWin;
        }
        if s == "0-F" || s == "0-R" || s == "0-1" {
            return Self::BlackWin;
        }
        if s == "1/2-1/2" {
            return Self::Draw;
        }
        Self::Unresolved
    }
    pub fn white_score(&self) -> i32 {
        match self {
            GameResult::WhiteWin => 2,
            GameResult::BlackWin => 0,
            GameResult::Draw => 1,
            GameResult::Unresolved => unimplemented!(),
        }
    }
    pub fn black_score(&self) -> i32 {
        2 - self.white_score()
    }
}

#[derive(Debug, Deserialize)]
struct PlaytakPayload {
    items: Vec<GameData>,
}

impl PlaytakPayload {
    fn drop_known_games(&mut self, known: &HashSet<u64>) {
        self.items.retain(|x| !known.contains(&x.id))
    }
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct GameData {
    id: u64,
    date: u64,
    size: u8,
    player_white: String,
    player_black: String,
    notation: String,
    result: String,
    timertime: u64,
    timerinc: u64,
    rating_white: u16,
    rating_black: u16,
    unrated: i8, // Truly a boolean
    tournament: u8,
    komi: u8,
    pieces: u8,
    capstones: u8,
    rating_change_white: i16,
    rating_change_black: i16,
    extra_time_amount: u64,
    extra_time_trigger: u8,
}

impl GameData {
    fn write_short<W: Write>(&self, w: &mut W) -> Result<()> {
        writeln!(
            w,
            "{},{},{},{}",
            self.player_white, self.player_black, self.result, self.id
        )?;
        Ok(())
    }
}

fn do_request(page: usize) -> Result<PlaytakPayload> {
    let req = minreq::get(get_api_url(page))
        .with_timeout(HTTP_TIMEOUT)
        .send()?;
    let payload = req.as_str()?;
    let mut payload: PlaytakPayload = serde_json::from_str(payload)?;
    payload.items.retain(|v| {
        v.notation.len() > 6 // Non-trivial game
            && v.timertime == TIMER
            && v.timerinc == INC
            && v.extra_time_amount == EXTRA
    });
    Ok(payload)
}

fn get_api_url(page: usize) -> String {
    format!(
        "https://api.playtak.com/v1/games-history?limit={LIMIT}&page={page}&size={SIZE}&type=tournament"
    )
}
