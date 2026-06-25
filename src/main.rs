use std::env;
use std::fs;
use std::process;

mod counter;
use counter::Counter;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("エラー: ファイル名の指定がありません");
        process::exit(1);
    }

    let filename = &args[1];

    let content = match fs::read_to_string(filename) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("エラー: {}: {}", filename, e);
            process::exit(1);
        }
    };

    let result = Counter::count(&content);
    println!("lines: {}  chars: {}  bytes: {}", result.lines, result.chars, result.bytes);
}
