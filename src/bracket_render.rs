extern crate handlebars;
extern crate serde;
extern crate serde_json;
use serde::Serialize;
use serde_json::value::{self, Map, Value as Json};

use std::error::Error;
use std::fs::File;
use std::io::{Read, Write};

use handlebars::{
    Context, Handlebars, Helper, JsonRender, Output, RenderContext, RenderError, RenderErrorReason,
    to_json,
};

// define a custom helper
fn format_helper(
    h: &Helper,
    _: &Handlebars,
    _: &Context,
    _: &mut RenderContext,
    out: &mut dyn Output,
) -> Result<(), RenderError> {
    // get parameter from helper or throw an error
    let param = h
        .param(0)
        .ok_or(RenderErrorReason::ParamNotFoundForIndex("format", 0))?;
    write!(out, "{} pts", param.value().render())?;
    Ok(())
}

// another custom helper
fn rank_helper(
    h: &Helper,
    _: &Handlebars,
    _: &Context,
    _: &mut RenderContext,
    out: &mut dyn Output,
) -> Result<(), RenderError> {
    let rank = h.param(0).and_then(|v| v.value().as_u64()).ok_or(
        RenderErrorReason::ParamTypeMismatchForName("rank", "0".to_string(), "u64".to_string()),
    )? as usize;
    let total = h
        .param(1)
        .as_ref()
        .and_then(|v| v.value().as_array())
        .map(Vec::len)
        .ok_or(RenderErrorReason::ParamTypeMismatchForName(
            "rank",
            "1".to_string(),
            "array".to_string(),
        ))?;
    if rank == 0 {
        out.write("champion")?;
    } else if rank >= total - 2 {
        out.write("relegation")?;
    } else if rank <= 2 {
        out.write("acl")?;
    }
    Ok(())
}

#[derive(Serialize, Clone)]
pub struct Player {
    name: String,
    flag: String,
    country: String,
    number: usize,
    won: String,
}

impl Player {
    pub fn new(name: String, flag: String, country: String, number: usize) -> Self {
        Self {
            name,
            flag,
            country,
            number,
            won: "".to_string(),
        }
    }

    fn with_won(mut self, won: bool) -> Self {
        if won {
            self.won = "player-win".to_string();
            self
        } else {
            self.won = "".to_string();
            self
        }
    }
}

#[derive(Serialize, Clone)]
struct Game {
    id: usize,
    player_color: String,
    outcome: String,
}

impl Game {
    fn new(id: usize, player_color: String, outcome: String) -> Self {
        Self {
            id,
            player_color,
            outcome,
        }
    }
}

#[derive(Serialize, Clone)]
struct Match {
    p1: Player,
    p2: Player,
    g1: Vec<Game>,
    g2: Vec<Game>,
}

impl Match {
    fn new(p1: Player, p2: Player, g1: Vec<Game>, g2: Vec<Game>) -> Self {
        Self { p1, p2, g1, g2 }
    }
}

#[derive(Serialize)]
struct Round {
    title: String,
    data: Vec<Match>,
}

impl Round {
    fn new(title: String, data: Vec<Match>) -> Self {
        Self { title, data }
    }
}

// produce some data
pub fn make_data() -> Map<String, Json> {
    let mut data = Map::new();
    let taket = Player::new(
        "Taket".to_string(),
        "SWE".to_string(),
        "Sweden".to_string(),
        455,
    );
    let cap = Player::new(
        "Cap88".to_string(),
        "DEU".to_string(),
        "Germany".to_string(),
        354,
    );
    let g1_1 = vec![
        Game::new(786637, "white".to_string(), "R".to_string()),
        Game::new(800890, "black".to_string(), "0".to_string()),
        Game::new(786637, "white".to_string(), "R".to_string()),
    ];
    let g1_2 = vec![
        Game::new(786637, "black".to_string(), "0".to_string()),
        Game::new(800890, "white".to_string(), "F".to_string()),
        Game::new(786637, "black".to_string(), "0".to_string()),
    ];

    let m1 = Match::new(taket.with_won(true), cap.with_won(false), g1_1, g1_2);
    let quarter = vec![m1.clone(), m1.clone(), m1.clone(), m1.clone()];
    let semi = vec![m1.clone(), m1.clone()];
    let fin = vec![m1];
    let bracket = vec![
        Round::new("QuarterFinal".to_string(), quarter),
        Round::new("SemiFinal".to_string(), semi),
        Round::new("Final".to_string(), fin),
    ];
    data.insert("bracket".to_string(), to_json(bracket));
    data
}

pub fn render_bracket() -> Result<(), Box<dyn Error>> {
    let mut handlebars = Handlebars::new();

    handlebars.register_helper("format", Box::new(format_helper));
    handlebars.register_helper("ranking_label", Box::new(rank_helper));
    // handlebars.register_helper("format", Box::new(FORMAT_HELPER));

    let data = make_data();

    handlebars
        .register_template_file("template", "src/templates/bracket.hbs")
        .unwrap();

    let mut output_file = File::create("foo.html")?;
    handlebars.render_to_write("template", &data, &mut output_file)?;
    println!("target/foo.html generated");
    Ok(())
}
