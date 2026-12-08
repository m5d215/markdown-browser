//! Markdown parsing configuration shared by every front-end (CLI render,
//! TUI). Centralized so extension flags don't drift across sinks.

use comrak::nodes::AstNode;
use comrak::{Arena, Options, parse_document};

pub fn options() -> Options<'static> {
    // comrak 1.x marks `Options` / `Extension` as `#[non_exhaustive]`, so
    // struct-literal construction is no longer allowed outside the crate.
    let mut opts = Options::default();
    opts.extension.strikethrough = true;
    opts.extension.table = true;
    opts.extension.tasklist = true;
    opts.extension.autolink = true;
    opts.extension.shortcodes = true;
    opts
}

/// Detect a YAML (`---`) or TOML (`+++`) front matter delimiter on the
/// first line of `input` and pick the matching delimiter for comrak so the
/// block lands in the AST as `NodeValue::FrontMatter` instead of being
/// parsed as content. `shortcodes` toggles the `:emoji:` extension.
pub fn options_for(input: &str, shortcodes: bool) -> Options<'static> {
    let mut opts = options();
    opts.extension.shortcodes = shortcodes;
    let first = input.lines().next().unwrap_or("").trim_end_matches('\r');
    if first == "+++" {
        opts.extension.front_matter_delimiter = Some("+++".into());
    } else if first == "---" {
        opts.extension.front_matter_delimiter = Some("---".into());
    }
    opts
}

pub fn parse<'a>(arena: &'a Arena<'a>, input: &'a str, shortcodes: bool) -> &'a AstNode<'a> {
    let opts = options_for(input, shortcodes);
    parse_document(arena, input, &opts)
}
