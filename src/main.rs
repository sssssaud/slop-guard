use slop_guard::SlopEngine;
use std::env;
use std::fs;
use std::io::{self, Read};
use std::process;

fn print_help() {
    println!(
        r#"slop-guard v0.1.0 - Deterministic Anti-AI-Slop Engine
Enforces senior developer design standards and blocks generic AI aesthetic patterns.

USAGE:
    slop-guard check <file_path> [--json]
    slop-guard check --stdin [--file-name <name>] [--json]
    slop-guard --version
    slop-guard --help

EXIT CODES:
    0   Clean (Passes all aesthetic invariants)
    1   Slop Detected (Blocked)
    2   Error / Missing Input
"#
    );
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        print_help();
        process::exit(2);
    }

    match args[1].as_str() {
        "--help" | "-h" => {
            print_help();
            process::exit(0);
        }
        "--version" | "-v" => {
            println!("slop-guard 0.1.0");
            process::exit(0);
        }
        "check" => {
            handle_check(&args[2..]);
        }
        unknown => {
            eprintln!("Unknown command: {}", unknown);
            print_help();
            process::exit(2);
        }
    }
}

fn handle_check(args: &[String]) {
    let mut is_stdin = false;
    let mut json_mode = false;
    let mut target_file: Option<String> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--stdin" => is_stdin = true,
            "--json" => json_mode = true,
            "--file-name" => {
                i += 1;
                if i < args.len() {
                    target_file = Some(args[i].clone());
                }
            }
            arg if !arg.starts_with('-') => {
                target_file = Some(arg.to_string());
            }
            _ => {}
        }
        i += 1;
    }

    let (content, file_display) = if is_stdin {
        let mut buffer = String::new();
        if let Err(e) = io::stdin().read_to_string(&mut buffer) {
            eprintln!("Failed to read from stdin: {}", e);
            process::exit(2);
        }
        (buffer, target_file.unwrap_or_else(|| "stdin".into()))
    } else if let Some(path) = target_file {
        match fs::read_to_string(&path) {
            Ok(c) => (c, path),
            Err(e) => {
                eprintln!("Failed to read file '{}': {}", path, e);
                process::exit(2);
            }
        }
    } else {
        eprintln!("Error: No target file or --stdin specified.");
        print_help();
        process::exit(2);
    };

    let verdict = SlopEngine::scan(&content, Some(file_display.clone()));

    if json_mode {
        print_json_verdict(&verdict);
    } else {
        print_human_verdict(&verdict);
    }

    if !verdict.is_clean {
        process::exit(1);
    }
}

fn print_human_verdict(verdict: &slop_guard::SlopVerdict) {
    let file = verdict.file_path.as_deref().unwrap_or("input");

    if verdict.is_clean {
        println!("✅ [SLOP-GUARD PASS]: {} is clean. (Senior Agency Grade)", file);
        return;
    }

    eprintln!("\n🚨 [SLOP-GUARD BLOCKED]: {} failed aesthetic quality gates!", file);
    eprintln!("Found {} AI-slop violation(s):\n", verdict.violations.len());

    for (i, v) in verdict.violations.iter().enumerate() {
        eprintln!("  {}. [Rule: {}] (Line {})", i + 1, v.rule, v.line_number);
        eprintln!("     Offending: {}", v.offending_snippet);
        eprintln!("     Why:       {}", v.explanation);
        eprintln!("     Fix:       {}\n", v.suggested_fix);
    }

    eprintln!("Action: Tool write rejected. Remove generic AI aesthetics and declare a calibrated palette.");
}

fn print_json_verdict(verdict: &slop_guard::SlopVerdict) {
    // Pure stdlib JSON formatting
    let mut json = String::new();
    json.push_str("{\n");
    json.push_str(&format!("  \"clean\": {},\n", verdict.is_clean));
    json.push_str(&format!(
        "  \"file\": \"{}\",\n",
        verdict.file_path.as_deref().unwrap_or("stdin")
    ));
    json.push_str("  \"violations\": [\n");

    for (i, v) in verdict.violations.iter().enumerate() {
        let comma = if i + 1 < verdict.violations.len() { "," } else { "" };
        let escaped_snippet = v.offending_snippet.replace('\"', "\\\"").replace('\n', " ");
        let escaped_why = v.explanation.replace('\"', "\\\"");
        let escaped_fix = v.suggested_fix.replace('\"', "\\\"");

        json.push_str(&format!(
            "    {{\n      \"rule\": \"{}\",\n      \"line\": {},\n      \"snippet\": \"{}\",\n      \"why\": \"{}\",\n      \"fix\": \"{}\"\n    }}{}\n",
            v.rule, v.line_number, escaped_snippet, escaped_why, escaped_fix, comma
        ));
    }

    json.push_str("  ]\n}");
    println!("{}", json);
}
