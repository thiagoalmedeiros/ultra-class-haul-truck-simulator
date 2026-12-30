use std::env;
use std::fs;
use std::path::Path;
use std::process;

use mine_terrain::{build_mine_map, parse_mine_plan, validate_mine_map, BuildOptions, MineMap};

const USAGE: &str =
    "usage: mine-terrain build <input.mine.xml> [--out <file>] | mine-terrain summary <input.mine.xml>\n";

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let code = run(&args);
    process::exit(code);
}

fn run(args: &[String]) -> i32 {
    let Some(command) = args.first().map(String::as_str) else {
        eprint!("{USAGE}");
        return 1;
    };
    let Some(input_path) = args.get(1) else {
        eprint!("{USAGE}");
        return 1;
    };
    let output_path = match parse_out(&args[2..]) {
        Ok(path) => path,
        Err(()) => {
            eprint!("{USAGE}");
            return 1;
        }
    };

    if (command != "build" && command != "summary")
        || (command == "summary" && output_path.is_some())
    {
        eprint!("{USAGE}");
        return 1;
    }

    let xml_text = match fs::read_to_string(input_path) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("mine-terrain: {err}");
            return 1;
        }
    };

    let doc = match parse_mine_plan(&xml_text) {
        Ok(doc) => doc,
        Err(err) => {
            eprintln!("mine-terrain: {err}");
            return 1;
        }
    };

    let source = Path::new(input_path)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(input_path.as_str())
        .to_string();

    let mine_map = build_mine_map(&doc, &BuildOptions { source });
    let validation_errors = validate_mine_map(&mine_map);
    if !validation_errors.is_empty() {
        for err in validation_errors {
            eprintln!("mine-terrain: validation error: {err}");
        }
        return 1;
    }

    let summary_line = format_summary(&mine_map);
    if command == "summary" {
        print!("{summary_line}");
        return 0;
    }

    let json_text = match serde_json::to_string_pretty(&mine_map) {
        Ok(text) => format!("{text}\n"),
        Err(err) => {
            eprintln!("mine-terrain: {err}");
            return 1;
        }
    };

    if let Some(out_file) = output_path {
        if let Some(parent) = Path::new(out_file).parent() {
            if !parent.as_os_str().is_empty() {
                if let Err(err) = fs::create_dir_all(parent) {
                    eprintln!("mine-terrain: {err}");
                    return 1;
                }
            }
        }
        if let Err(err) = fs::write(out_file, json_text) {
            eprintln!("mine-terrain: {err}");
            return 1;
        }
    } else {
        print!("{json_text}");
    }

    eprint!("{summary_line}");
    0
}

fn parse_out(remaining: &[String]) -> Result<Option<&str>, ()> {
    if remaining.is_empty() {
        return Ok(None);
    }
    if remaining.len() == 2 && remaining[0] == "--out" {
        return Ok(Some(remaining[1].as_str()));
    }
    Err(())
}

fn format_summary(mine_map: &MineMap) -> String {
    let stats = &mine_map.stats;
    let layer_counts: Vec<String> = stats
        .edges_by_layer
        .iter()
        .map(|(layer, count)| format!("{} {count}", layer.as_str()))
        .collect();
    format!(
        "{}: nodes {}, edges {} ({}), intersections {}, switchbacks {}, max_grade {:.1}%, elevation {:.0}..{:.0}m, warnings {}\n",
        mine_map.source,
        stats.nodes,
        stats.edges,
        layer_counts.join(", "),
        stats.intersections,
        stats.switchbacks,
        stats.max_grade_pct,
        stats.min_elevation_m,
        stats.max_elevation_m,
        mine_map.warnings.len()
    )
}
