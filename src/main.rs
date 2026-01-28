use std::io::{self, BufRead, Write};

mod board;
mod engine;
mod eval;
mod search;
mod zobrist;
mod tt;

use engine::Engine;

fn main() {
    let stdin = io::stdin();
    let mut handle = stdin.lock();
    let mut buffer = String::new();
    let mut engine = Engine::new();

    loop {
        buffer.clear();
        match handle.read_line(&mut buffer) {
            Ok(0) => break, // EOF
            Ok(_) => {}, 
            Err(_) => break,
        }

        let line = buffer.trim();
        if line.is_empty() {
            continue;
        }

        let parts: Vec<&str> = line.split([',', ' '].as_ref()).filter(|s| !s.is_empty()).collect();
        if parts.is_empty() {
            continue;
        }

        let cmd = parts[0].to_uppercase();

        match cmd.as_str() {
            "START" => {
                let size = if parts.len() > 1 {
                    parts[1].parse::<usize>().unwrap_or(20)
                } else {
                    20
                };
                if size > 100 {
                    println!("ERROR size too big");
                } else if size < 5 {
                    println!("ERROR size too small");
                } else {
                    engine.start(size);
                    println!("OK");
                }
            },
            "END" => {
                break;
            },
            "ABOUT" => {
                println!("name=\"pbrain-gomoku-ai\", version=\"1.0\", author=\"GomokuTeam\", country=\"FR\"");
            },
            "INFO" => {
                if parts.len() >= 3 {
                    if parts[1] == "timeout_turn" {
                        if let Ok(t) = parts[2].parse::<u128>() {
                            engine.time_limit_ms = t;
                        }
                    }
                }
            },
            "BEGIN" => {
                let (x, y) = engine.begin();
                println!("{},{}", x, y);
            },
            "TURN" => {
                if parts.len() >= 3 {
                    if let (Ok(x), Ok(y)) = (parts[1].parse::<usize>(), parts[2].parse::<usize>()) {
                        let (my_x, my_y) = engine.turn(x, y);
                        println!("{},{}", my_x, my_y);
                    }
                }
            },
            "BOARD" => {
                engine.start(engine.board.size);
                loop {
                    buffer.clear();
                    match handle.read_line(&mut buffer) {
                        Ok(0) => break,
                        Ok(_) => {}, 
                        Err(_) => break,
                    }
                    let line = buffer.trim();
                    if line == "DONE" {
                        break;
                    }
                    let coords: Vec<&str> = line.split(',').collect();
                    if coords.len() == 3 {
                        if let (Ok(x), Ok(y), Ok(p)) = (coords[0].parse::<usize>(), coords[1].parse::<usize>(), coords[2].parse::<u8>()) {
                            engine.board.set(x, y, p);
                        }
                    }
                }
                let (x, y) = engine.board_loaded();
                println!("{},{}", x, y);
            },
            _ => {
                println!("UNKNOWN");
            }
        }
        io::stdout().flush().ok();
    }
}