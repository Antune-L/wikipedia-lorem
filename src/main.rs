use std::io::Write;
use std::process::{Command, Stdio};
use std::time::Duration;

use rand::seq::SliceRandom;
use serde_json::Value;

const DEFAULT_LANG: &str = "en";
const TIMEOUT_MS: u64 = 3000;
const FETCH_ERROR: &str = "Error: could not fetch article";
const USER_AGENT: &str = concat!(
    "wikipedia-lorem/",
    env!("CARGO_PKG_VERSION"),
    " (https://github.com/Antune-L/wikipedia-lorem)"
);
const COPIED_MSG: &str = "Copied to clipboard.";
const NO_CLIPBOARD_MSG: &str = "Warning: clipboard not available";

/// Categories `--animals` narrows article selection to. One is picked at random.
const ANIMAL_CATEGORIES: &[&str] = &[
    "Category:Mammals",
    "Category:Birds",
    "Category:Reptiles",
    "Category:Amphibians",
    "Category:Fish",
    "Category:Insects",
    "Category:Arachnids",
    "Category:Crustaceans",
];

struct Article {
    title: String,
    extract: String,
}

struct Args {
    lang: String,
    copy: bool,
    animals: bool,
}

fn parse_args(argv: &[String]) -> Args {
    let mut lang = DEFAULT_LANG.to_string();
    let mut copy = false;
    let mut animals = false;
    let mut i = 0;
    while i < argv.len() {
        let arg = &argv[i];
        if arg == "--copy" || arg == "-c" {
            copy = true;
        } else if arg == "--animals" {
            animals = true;
        } else if arg == "--lang" {
            lang = argv.get(i + 1).cloned().unwrap_or_else(|| DEFAULT_LANG.to_string());
            i += 1;
        } else if let Some(rest) = arg.strip_prefix("--lang=") {
            lang = rest.to_string();
        }
        i += 1;
    }
    Args { lang, copy, animals }
}

/// Percent-encode a value for use in a query string (RFC 3986 unreserved set).
fn encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            _ => out.push_str(&format!("%{:02X}", byte)),
        }
    }
    out
}

fn get_json(agent: &ureq::Agent, url: &str) -> Option<Value> {
    let body = agent.get(url).call().ok()?.into_string().ok()?;
    serde_json::from_str(&body).ok()
}

/// First page object out of a MediaWiki `query.pages` response.
fn first_page(data: &Value) -> Option<&Value> {
    data.get("query")?.get("pages")?.as_object()?.values().next()
}

fn as_article(page: &Value) -> Option<Article> {
    let title = page.get("title")?.as_str()?;
    let extract = page.get("extract")?.as_str()?;
    Some(Article {
        title: title.to_string(),
        extract: extract.to_string(),
    })
}

fn fetch_article(agent: &ureq::Agent, lang: &str) -> Option<Article> {
    let url = format!(
        "https://{lang}.wikipedia.org/w/api.php?action=query&prop=extracts&explaintext=1&format=json&generator=random&grnnamespace=0&grnlimit=1"
    );
    let data = get_json(agent, &url)?;
    as_article(first_page(&data)?)
}

/// Pick a random animal category, then a random article within it.
fn fetch_animal_article(agent: &ureq::Agent, lang: &str) -> Option<Article> {
    let mut rng = rand::thread_rng();
    let category = ANIMAL_CATEGORIES.choose(&mut rng)?;
    let members_url = format!(
        "https://{lang}.wikipedia.org/w/api.php?action=query&list=categorymembers&cmtitle={}&cmnamespace=0&cmlimit=500&format=json",
        encode(category)
    );
    let data = get_json(agent, &members_url)?;
    let members = data.get("query")?.get("categorymembers")?.as_array()?;
    let titles: Vec<&str> = members
        .iter()
        .filter_map(|m| m.get("title").and_then(Value::as_str))
        .collect();
    let title = titles.choose(&mut rng)?;
    let extract_url = format!(
        "https://{lang}.wikipedia.org/w/api.php?action=query&prop=extracts&explaintext=1&format=json&titles={}",
        encode(title)
    );
    let data = get_json(agent, &extract_url)?;
    as_article(first_page(&data)?)
}

fn clipboard_command() -> Option<Vec<&'static str>> {
    match std::env::consts::OS {
        "macos" => Some(vec!["pbcopy"]),
        "windows" => Some(vec!["clip"]),
        "linux" => Some(vec!["xclip", "-selection", "clipboard"]),
        _ => None,
    }
}

fn copy_to_clipboard(text: &str) -> bool {
    let cmd = match clipboard_command() {
        Some(cmd) => cmd,
        None => return false,
    };
    let result = (|| -> std::io::Result<bool> {
        let mut child = Command::new(cmd[0])
            .args(&cmd[1..])
            .stdin(Stdio::piped())
            .spawn()?;
        child
            .stdin
            .take()
            .expect("stdin was piped")
            .write_all(text.as_bytes())?;
        Ok(child.wait()?.success())
    })();
    result.unwrap_or(false)
}

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let args = parse_args(&argv);

    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_millis(TIMEOUT_MS))
        .user_agent(USER_AGENT)
        .build();

    let article = if args.animals {
        fetch_animal_article(&agent, &args.lang)
    } else {
        fetch_article(&agent, &args.lang)
    };

    let article = match article {
        Some(article) => article,
        None => {
            eprintln!("{FETCH_ERROR}");
            std::process::exit(1);
        }
    };

    let output = format!("{}\n\n{}", article.title, article.extract);
    println!("{output}");

    if args.copy {
        if copy_to_clipboard(&output) {
            eprintln!("{COPIED_MSG}");
        } else {
            eprintln!("{NO_CLIPBOARD_MSG}");
        }
    }
}
