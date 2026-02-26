use pulldown_cmark::{Parser, Options, html};
use walkdir::WalkDir;
use std::fs;
use std::path::{Path, PathBuf};
use std::collections::HashMap;

// ── Front matter ──────────────────────────────────────────────────────────────

#[derive(Debug, Default)]
struct FrontMatter {
    title: String,
    date: String,
    description: String,
    tags: Vec<String>,
}

/// Split off the `--- ... ---` block at the top of a file.
/// Returns (front_matter_text, body_markdown).
fn split_front_matter(source: &str) -> (Option<String>, &str) {
    if !source.starts_with("---") {
        return (None, source);
    }
    // Find the closing ---
    if let Some(end) = source[3..].find("\n---") {
        let fm = &source[3..end + 3];
        let body = &source[end + 7..]; // skip closing --- and newline
        return (Some(fm.to_string()), body);
    }
    (None, source)
}

fn parse_front_matter(fm: &str) -> FrontMatter {
    let mut out = FrontMatter::default();
    for line in fm.lines() {
        if let Some((key, val)) = line.split_once(':') {
            let key = key.trim();
            let val = val.trim().trim_matches('"');
            match key {
                "title"       => out.title = val.to_string(),
                "date"        => out.date  = val.to_string(),
                "description" => out.description = val.to_string(),
                "tags"        => {
                    out.tags = val
                        .trim_matches(|c| c == '[' || c == ']')
                        .split(',')
                        .map(|t| t.trim().trim_matches('"').to_string())
                        .filter(|t| !t.is_empty())
                        .collect();
                }
                _ => {}
            }
        }
    }
    out
}

// ── Markdown → HTML ───────────────────────────────────────────────────────────

fn md_to_html(markdown: &str) -> String {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_FOOTNOTES);
    opts.insert(Options::ENABLE_TASKLISTS);
    let parser = Parser::new_ext(markdown, opts);
    let mut output = String::new();
    html::push_html(&mut output, parser);
    output
}

// ── Templating ────────────────────────────────────────────────────────────────

struct SiteConfig {
    title: String,
    base_url: String,
    description: String,
}

impl Default for SiteConfig {
    fn default() -> Self {
        Self {
            title: "My Site".into(),
            base_url: "".into(),
            description: "A simple static site".into(),
        }
    }
}

fn load_config(root: &Path) -> SiteConfig {
    let config_path = root.join("config.toml");
    if !config_path.exists() {
        return SiteConfig::default();
    }
    let text = fs::read_to_string(&config_path).unwrap_or_default();
    let table: toml::Table = toml::from_str(&text).unwrap_or_default();
    SiteConfig {
        title:       table.get("title").and_then(|v| v.as_str()).unwrap_or("My Site").to_string(),
        base_url:    table.get("base_url").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        description: table.get("description").and_then(|v| v.as_str()).unwrap_or("").to_string(),
    }
}

fn css() -> &'static str {
    r#"
    *, *::before, *::after { box-sizing: border-box; }
    :root {
      --bg: #ffffff; --fg: #1a1a1a; --muted: #6b7280;
      --accent: #2563eb; --border: #e5e7eb;
      --max: 680px; --mono: 'JetBrains Mono', 'Fira Code', monospace;
    }
    @media (prefers-color-scheme: dark) {
      :root { --bg: #0f172a; --fg: #e2e8f0; --muted: #94a3b8;
              --accent: #60a5fa; --border: #1e293b; }
    }
    body { font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
           background: var(--bg); color: var(--fg); margin: 0;
           line-height: 1.7; font-size: 1.05rem; }
    a { color: var(--accent); text-decoration: none; }
    a:hover { text-decoration: underline; }
    header { border-bottom: 1px solid var(--border); padding: 1rem 0; }
    header .inner { max-width: var(--max); margin: 0 auto; padding: 0 1.5rem;
                    display: flex; align-items: center; gap: 1rem; }
    header .site-title { font-weight: 700; font-size: 1.15rem; color: var(--fg); }
    header nav a { color: var(--muted); font-size: 0.9rem; margin-left: 1rem; }
    main { max-width: var(--max); margin: 2.5rem auto; padding: 0 1.5rem; }
    footer { border-top: 1px solid var(--border); text-align: center;
             color: var(--muted); font-size: 0.85rem; padding: 2rem 0; margin-top: 4rem; }
    h1,h2,h3,h4 { line-height: 1.3; }
    h1 { font-size: 1.9rem; margin-bottom: 0.25rem; }
    .post-meta { color: var(--muted); font-size: 0.88rem; margin-bottom: 2rem; }
    .post-meta .tag { background: var(--border); border-radius: 4px;
                      padding: 2px 7px; margin-left: 6px; font-size: 0.8rem; }
    pre { background: var(--border); border-radius: 8px; padding: 1.1rem;
          overflow-x: auto; font-family: var(--mono); font-size: 0.88rem; }
    code { font-family: var(--mono); font-size: 0.9em; background: var(--border);
           padding: 1px 5px; border-radius: 4px; }
    pre code { background: none; padding: 0; }
    blockquote { border-left: 3px solid var(--accent); margin: 0;
                 padding-left: 1rem; color: var(--muted); }
    img { max-width: 100%; border-radius: 8px; }
    hr { border: none; border-top: 1px solid var(--border); margin: 2rem 0; }
    table { width: 100%; border-collapse: collapse; }
    th, td { border: 1px solid var(--border); padding: 0.5rem 0.75rem; text-align: left; }
    th { background: var(--border); }
    /* Post list */
    .post-list { list-style: none; padding: 0; margin: 0; }
    .post-list li { border-bottom: 1px solid var(--border); padding: 1.2rem 0; }
    .post-list li:first-child { padding-top: 0; }
    .post-list .post-date { color: var(--muted); font-size: 0.85rem; margin-top: 0.2rem; }
    .post-list .post-desc { color: var(--muted); font-size: 0.92rem; margin-top: 0.3rem; }
    .page-title { font-size: 1.5rem; font-weight: 700; margin-bottom: 1.5rem; }
    "#
}

fn page_shell(site: &SiteConfig, title: &str, body: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{page_title} — {site_title}</title>
  <style>{css}</style>
</head>
<body>
  <header>
    <div class="inner">
      <a class="site-title" href="{base}/">{site_title}</a>
      <nav>
        <a href="{base}/">Home</a>
        <a href="{base}/posts/">Posts</a>
      </nav>
    </div>
  </header>
  <main>{body}</main>
  <footer>Built with md2site</footer>
</body>
</html>"#,
        page_title = title,
        site_title = site.title,
        css = css(),
        base = site.base_url,
        body = body,
    )
}

// ── Page/Post types ───────────────────────────────────────────────────────────

#[derive(Debug)]
struct Post {
    title: String,
    date: String,
    description: String,
    tags: Vec<String>,
    slug: String,
    html_content: String,
}

impl Post {
    fn url(&self) -> String {
        format!("/posts/{}/", self.slug)
    }
}

// ── Build ─────────────────────────────────────────────────────────────────────

fn ensure_dir(p: &Path) {
    fs::create_dir_all(p).expect("failed to create directory");
}

fn write(path: &Path, content: &str) {
    ensure_dir(path.parent().unwrap());
    fs::write(path, content).expect("failed to write file");
}

/// Collect and build all posts from `posts/` directory.
fn build_posts(root: &Path, out: &Path, site: &SiteConfig) -> Vec<Post> {
    let posts_dir = root.join("posts");
    if !posts_dir.exists() {
        return vec![];
    }

    let mut posts: Vec<Post> = vec![];

    for entry in WalkDir::new(&posts_dir).min_depth(1).max_depth(1) {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }

        let source = fs::read_to_string(path).unwrap();
        let (fm_raw, body) = split_front_matter(&source);
        let fm = fm_raw.as_deref().map(parse_front_matter).unwrap_or_default();

        let stem = path.file_stem().unwrap().to_string_lossy().to_string();

        // title fallback: first h1 in body, then filename
        let title = if !fm.title.is_empty() {
            fm.title.clone()
        } else {
            // try first line
            body.lines()
                .find(|l| l.starts_with("# "))
                .map(|l| l.trim_start_matches("# ").to_string())
                .unwrap_or_else(|| stem.replace('-', " "))
        };

        let html_content = md_to_html(body);
        let slug = stem.clone();

        posts.push(Post {
            title,
            date: fm.date,
            description: fm.description,
            tags: fm.tags,
            slug,
            html_content,
        });
    }

    // Sort newest first
    posts.sort_by(|a, b| b.date.cmp(&a.date));

    // Write each post page
    for post in &posts {
        let tags_html: String = post.tags.iter()
            .map(|t| format!("<span class=\"tag\">{}</span>", t))
            .collect();

        let body = format!(
            r#"<h1>{title}</h1>
<div class="post-meta">{date}{tags}</div>
<article>{content}</article>"#,
            title   = post.title,
            date    = post.date,
            tags    = tags_html,
            content = post.html_content,
        );

        let page = page_shell(site, &post.title, &body);
        let dest = out.join("posts").join(&post.slug).join("index.html");
        write(&dest, &page);
    }

    posts
}

/// Build all loose `.md` files in root (except README.md → becomes index if no index.md).
fn build_pages(root: &Path, out: &Path, site: &SiteConfig) -> HashMap<String, String> {
    let mut pages = HashMap::new();

    for entry in WalkDir::new(root).min_depth(1).max_depth(1) {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }

        let stem = path.file_stem().unwrap().to_string_lossy().to_lowercase();
        if stem == "readme" || stem == "index" {
            continue; // handled separately
        }

        let source = fs::read_to_string(path).unwrap();
        let (fm_raw, body) = split_front_matter(&source);
        let fm = fm_raw.as_deref().map(parse_front_matter).unwrap_or_default();
        let title = if !fm.title.is_empty() { fm.title } else { stem.replace('-', " ") };
        let html_content = md_to_html(body);

        let page = page_shell(site, &title, &format!("<h1>{}</h1>{}", title, html_content));
        let dest = out.join(&*stem).join("index.html");
        write(&dest, &page);
        pages.insert(stem, title);
    }

    pages
}

fn build_post_list(out: &Path, site: &SiteConfig, posts: &[Post]) {
    let items: String = if posts.is_empty() {
        "<p>No posts yet.</p>".to_string()
    } else {
        let list: String = posts.iter().map(|p| {
            format!(
                r#"<li>
  <a href="{url}"><strong>{title}</strong></a>
  <div class="post-date">{date}</div>
  {desc}
</li>"#,
                url   = p.url(),
                title = p.title,
                date  = p.date,
                desc  = if p.description.is_empty() { String::new() }
                        else { format!("<div class=\"post-desc\">{}</div>", p.description) },
            )
        }).collect();
        format!("<ul class=\"post-list\">{}</ul>", list)
    };

    let body = format!("<div class=\"page-title\">Posts</div>{}", items);
    let page = page_shell(site, "Posts", &body);
    write(&out.join("posts").join("index.html"), &page);
}

fn build_home(root: &Path, out: &Path, site: &SiteConfig, posts: &[Post]) {
    // Prefer index.md, then README.md, then generate a default
    let index_path = root.join("index.md");
    let readme_path = root.join("README.md");

    let source = if index_path.exists() {
        fs::read_to_string(&index_path).unwrap()
    } else if readme_path.exists() {
        fs::read_to_string(&readme_path).unwrap()
    } else {
        format!("# {}\n\n{}", site.title, site.description)
    };

    let (fm_raw, body) = split_front_matter(&source);
    let fm = fm_raw.as_deref().map(parse_front_matter).unwrap_or_default();
    let content_html = md_to_html(body);

    // Append recent posts section
    let recent = if !posts.is_empty() {
        let items: String = posts.iter().take(5).map(|p| {
            format!(
                r#"<li><a href="{url}">{title}</a> <span style="color:var(--muted);font-size:.85rem">{date}</span></li>"#,
                url = p.url(), title = p.title, date = p.date
            )
        }).collect();
        format!(
            "<hr><h2>Recent Posts</h2><ul class=\"post-list\">{}</ul><p><a href=\"/posts/\">All posts →</a></p>",
            items
        )
    } else {
        String::new()
    };

    let title = if !fm.title.is_empty() { fm.title } else { site.title.clone() };
    let page = page_shell(site, &title, &format!("{}{}", content_html, recent));
    write(&out.join("index.html"), &page);
}

fn copy_static(root: &Path, out: &Path) {
    let static_dir = root.join("static");
    if !static_dir.exists() { return; }
    for entry in WalkDir::new(&static_dir) {
        let entry = entry.unwrap();
        let src = entry.path();
        if src.is_file() {
            let rel = src.strip_prefix(&static_dir).unwrap();
            let dest = out.join(rel);
            ensure_dir(dest.parent().unwrap());
            fs::copy(src, &dest).unwrap();
        }
    }
}

// ── Entry point ───────────────────────────────────────────────────────────────

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let root = PathBuf::from(args.get(1).map(String::as_str).unwrap_or("."));
    let out  = PathBuf::from(args.get(2).map(String::as_str).unwrap_or("_site"));

    if out.exists() {
        fs::remove_dir_all(&out).unwrap();
    }
    ensure_dir(&out);

    let site = load_config(&root);
    println!("Building \"{}\" → {}", site.title, out.display());

    copy_static(&root, &out);
    let posts = build_posts(&root, &out, &site);
    build_pages(&root, &out, &site);
    build_post_list(&out, &site, &posts);
    build_home(&root, &out, &site, &posts);

    println!("Done — {} post(s) built.", posts.len());
}
