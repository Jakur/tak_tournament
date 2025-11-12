## Purpose
Constructs Swiss-like tournament pairings in the "Nohat" style. In particular, it performs double round pairings using a black box optimization method which minimizes the sum of squared differences between opponent scores, subject to certain constraints. 

## Instructions 
Minimum tested rust version: 1.90            
Modify the constants in main.rs that define the tournament parameters (seed, etc.) and modify the constants in playtak.rs to specify the time control for automatic querying from the playtak API. 
Create tournmanet.toml in the following format
### tournament.toml 
[init]  
id = 100    
name = "Example Open"           
players = []       
rounds = [2, 2, 2, 1]       
          
[manual]          
results = []           

### Initialize for creating a new tournament
`cargo run --release init`
### Perform pairings 
`cargo run --release pair`
### Query from Playtak
`cargo run --release query`

The normal workflow will be init, pair, query, pair, query, pair, query ... 
