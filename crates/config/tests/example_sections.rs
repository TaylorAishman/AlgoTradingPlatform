//! C30 (R-709, D-130): the example config documents the new sections as comments
//! and parses to the same value as the file at `bb699fa`.

use std::path::{Path, PathBuf};

use pt_config::config::parse;

const DOCUMENTED_HEADERS: [&str; 6] = [
    "# [ingest]",
    "# [[sources]]",
    "# [model]",
    "# [agent]",
    "# [tools]",
    "# [[stocks]]",
];
const ALLOWED_HOST: &str = "https://HOST.invalid";

fn example_text() -> String {
    let path: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../config/paper-trader.example.toml");
    std::fs::read_to_string(path).expect("example config must be readable")
}

/// The scheme and host of `url`: the text before the first `/`, `?` or `#`
/// that follows `://`.
fn scheme_and_host(url: &str) -> &str {
    let Some(start) = url.find("://") else {
        return url;
    };
    let after = start + "://".len();
    match url[after..].find(['/', '?', '#']) {
        Some(end) => &url[..after + end],
        None => url,
    }
}

#[test]
fn example_config_documents_each_new_section_as_a_comment_line() {
    // R-709
    let text = example_text();
    let missing: Vec<&str> = DOCUMENTED_HEADERS
        .iter()
        .copied()
        .filter(|h| !text.lines().any(|l| l.starts_with(h)))
        .collect();
    assert_eq!(missing, Vec::<&str>::new());
}

#[test]
fn example_config_parses_to_the_same_value_as_without_its_comments() {
    // R-709: comments add nothing; the example at bb699fa had no active new section.
    let text = example_text();
    let uncommented: String = text
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .map(|l| format!("{l}\n"))
        .collect();
    let with = parse(&text).expect("example config must parse");
    let without = parse(&uncommented).expect("example config without comments must parse");
    assert_eq!(with, without);
    let landed = parse(EXAMPLE_AT_BB699FA).expect("example config at bb699fa must parse");
    assert_eq!(with, landed);
    assert!(!with.ingest.enabled);
    assert!(!with.agent.enabled);
    assert!(with.sources.is_empty());
}

#[test]
fn example_config_comments_use_only_the_reserved_invalid_host() {
    // R-709: the only host in the comments is https://HOST.invalid
    let text = example_text();
    let urls: Vec<&str> = text
        .lines()
        .flat_map(|l| l.split_whitespace())
        .map(|t| t.trim_matches(|c| c == '"' || c == ',' || c == '\''))
        .filter(|t| t.contains("://"))
        .collect();
    assert!(!urls.is_empty(), "the comments must show a source host");
    let bad: Vec<&str> = urls
        .iter()
        .copied()
        .filter(|u| scheme_and_host(u) != ALLOWED_HOST)
        .collect();
    assert_eq!(bad, Vec::<&str>::new());
}

/// `config/paper-trader.example.toml` as it was at commit `bb699fa`.
const EXAMPLE_AT_BB699FA: &str = r##"# Example paper-trader configuration. Omitted keys take their defaults.

[strategy]
id = "tsmom-v1"

[data]
feed = "sip"

[backtest]
initial_capital = 100000

[[universe]]
symbol = "SPY"
asset_class = "equity"
shortable = true

[[universe]]
symbol = "QQQ"
asset_class = "equity"
shortable = true

[[universe]]
symbol = "IWM"
asset_class = "equity"
shortable = true

[[universe]]
symbol = "MDY"
asset_class = "equity"
shortable = true

[[universe]]
symbol = "EFA"
asset_class = "equity"
shortable = true

[[universe]]
symbol = "EEM"
asset_class = "equity"
shortable = true

[[universe]]
symbol = "VGK"
asset_class = "equity"
shortable = true

[[universe]]
symbol = "EWJ"
asset_class = "equity"
shortable = true

[[universe]]
symbol = "EWU"
asset_class = "equity"
shortable = true

[[universe]]
symbol = "EWG"
asset_class = "equity"
shortable = true

[[universe]]
symbol = "EWC"
asset_class = "equity"
shortable = true

[[universe]]
symbol = "EWA"
asset_class = "equity"
shortable = true

[[universe]]
symbol = "EWZ"
asset_class = "equity"
shortable = true

[[universe]]
symbol = "FXI"
asset_class = "equity"
shortable = true

[[universe]]
symbol = "INDA"
asset_class = "equity"
shortable = true

[[universe]]
symbol = "SHY"
asset_class = "treasury"
shortable = true

[[universe]]
symbol = "IEI"
asset_class = "treasury"
shortable = true

[[universe]]
symbol = "IEF"
asset_class = "treasury"
shortable = true

[[universe]]
symbol = "TLH"
asset_class = "treasury"
shortable = true

[[universe]]
symbol = "TLT"
asset_class = "treasury"
shortable = true

[[universe]]
symbol = "TIP"
asset_class = "treasury"
shortable = true

[[universe]]
symbol = "LQD"
asset_class = "credit"
shortable = true

[[universe]]
symbol = "HYG"
asset_class = "credit"
shortable = true

[[universe]]
symbol = "EMB"
asset_class = "credit"
shortable = true

[[universe]]
symbol = "GLD"
asset_class = "commodity"
shortable = true

[[universe]]
symbol = "SLV"
asset_class = "commodity"
shortable = true

[[universe]]
symbol = "DBC"
asset_class = "commodity"
shortable = true

[[universe]]
symbol = "USO"
asset_class = "commodity"
shortable = true

[[universe]]
symbol = "UNG"
asset_class = "commodity"
shortable = true

[[universe]]
symbol = "DBA"
asset_class = "commodity"
shortable = true

[[universe]]
symbol = "UUP"
asset_class = "currency"
shortable = true

[[universe]]
symbol = "FXE"
asset_class = "currency"
shortable = true

[[universe]]
symbol = "FXY"
asset_class = "currency"
shortable = true

[[universe]]
symbol = "FXB"
asset_class = "currency"
shortable = true

[[universe]]
symbol = "FXA"
asset_class = "currency"
shortable = true

[[universe]]
symbol = "VNQ"
asset_class = "real_estate"
shortable = true

[[universe]]
symbol = "RWX"
asset_class = "real_estate"
shortable = true
"##;
