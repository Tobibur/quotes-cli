use reqwest;
use serde::Deserialize;
use colored::*;
use rand::seq::SliceRandom;
use std::error::Error;
use unicode_width::UnicodeWidthStr;
use textwrap::fill;

#[derive(Deserialize)]
struct ZenQuote {
    q: String, // quote text
    a: String, // author
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // Fetch quote
    let resp = reqwest::get("https://zenquotes.io/api/random")
        .await?
        .json::<Vec<ZenQuote>>()
        .await?;
    let quote = &resp[0];

    // Colors
    let colors: Vec<fn(&str) -> ColoredString> = vec![
        |s| s.red().bold(),
        |s| s.green().bold(),
        |s| s.blue().bold(),
        |s| s.yellow().bold(),
        |s| s.magenta().bold(),
        |s| s.cyan().bold(),
        |s| s.bright_white().bold(),
    ];
    let mut rng = rand::thread_rng();
    let colorizer = colors.choose(&mut rng).unwrap();

    // Wrap the quote (max 60 characters wide)
    let wrapped_quote = fill(&format!("“{}”", quote.q), 60);

    // Split into lines
    let lines: Vec<String> = wrapped_quote.lines().map(|s| s.to_string()).collect();

    // Author line
    let author_raw = format!("- {}", quote.a);

    // Calculate box width
    let max_line_width = lines.iter().map(|l| UnicodeWidthStr::width(l.as_str())).max().unwrap_or(0);
    let author_width = UnicodeWidthStr::width(author_raw.as_str());
    let width = max_line_width.max(author_width) + 4;
    let border = "─".repeat(width);

    // Print box
    println!("\n{}", format!("┌{}┐", border).dimmed());
    for line in lines {
        println!(
            "{} {:width$} {}",
            "│".dimmed(),
            colorizer(&line),
            "│".dimmed(),
            width = width - 2
        );
    }
    println!(
        "{} {:>width$} {}",
        "│".dimmed(),
        author_raw.green().italic(),
        "│".dimmed(),
        width = width - 2
    );
    println!("{}", format!("└{}┘", border).dimmed());
    println!();

    Ok(())
}

