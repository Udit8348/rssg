# md2site

A tiny Rust static site generator. Drop Markdown files, push, get a website.

## Setup

1. Copy these files into your repo
2. In GitHub → Settings → Pages → set source to **GitHub Actions**
3. Push to `main` — the action builds and deploys automatically

## Writing posts

Create a `.md` file in `posts/`:

```markdown
---
title: "My Post Title"
date: 2026-02-25
description: "Optional summary shown on the post list"
tags: [rust, notes]
---

Your markdown content here.
```

File name doesn't matter but using `YYYY-MM-DD-slug.md` keeps things tidy.

## Site pages

- `README.md` or `index.md` → becomes the homepage
- Any other `.md` in root → becomes `/page-name/`
- `posts/*.md` → becomes `/posts/slug/`

## Config

Edit `config.toml`:

```toml
title = "My Site"
description = "My notes and blog posts"
# Set to "/repo-name" if hosting at username.github.io/repo-name
base_url = ""
```

## Static files

Drop anything in `static/` and it gets copied to the output as-is (images, custom CSS, etc).

## Local preview

```bash
cargo run -- . _site
# then open _site/index.html in your browser
```

