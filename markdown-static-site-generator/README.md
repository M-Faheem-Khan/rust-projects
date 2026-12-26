# Markdown Static Site Generator (SSG)

A small markdown static site generator written in Rust. It reads markdown files with YAML frontmatter, renders them as GitHub Flavored Markdown, and writes finished HTML pages into `public/` using a single HTML theme.

## Build & Run

```bash
cargo build --release
./target/release/markdown-ssg config.yaml
```

Run it from the project root: the `content/` and `public/` paths are relative to the working directory. Pass the path to your config file as the only argument.

You can also run it without a release build:

```bash
cargo run -- config.yaml
```

## Project Layout

```
.
├── config.yaml            # site configuration (see example.config.yaml)
├── content/
│   ├── assets/            # copied to public/assets/ on every build
│   ├── themes/post.html   # HTML theme with {{placeholders}}
│   └── *.md               # pages (and one level of subdirectories)
├── public/                # generated output
└── src/
    ├── main.rs            # CLI entry point
    ├── lib.rs             # build pipeline
    ├── errors.rs          # SsgError type
    ├── models.rs          # Config and Page structs
    └── page/page.rs       # frontmatter + markdown parsing
```

## Configuration

Copy `example.config.yaml` to `config.yaml` and edit it:

```yaml
title: Static Blog
author: bob the builder
footer: Made for the 🕸️ with 🦀.
theme: content/themes/post.html
content: content
menu:
  home: /
  posts: /posts
  tags: /tags
```

| Key       | Description                                                          |
| --------- | -------------------------------------------------------------------- |
| `title`   | Site title. Also used as the page title when a page has none.        |
| `theme`   | Path to the HTML theme file.                                         |
| `content` | Directory scanned for markdown files.                                |
| `footer`  | Footer text.                                                         |
| `menu`    | Map of menu label to link. Each entry becomes an `<a>` in the nav.   |

## Writing Pages

Each page is a `.md` file that starts with YAML frontmatter between `---` fences:

```markdown
---
author: "m-faheem-khan"
title: "Example Page"
date: "December 18, 2026"
description: "A short summary of the page."
tags: [tag1, tag2, tag3]
---

# Hello

Body written in **GitHub Flavored Markdown**.
```

`author`, `date`, `description`, `tags` and `title` are required. The frontmatter ends at the first line that is exactly `---`, so `---` inside a value is fine. The body is rendered with GFM, so tables, task lists, strikethrough and fenced code blocks work.

Every `.md` file under `content/` is published as a page, including a `README.md`. Keep non-page documents out of that directory.

### Output paths

- `content/my post.md` becomes `public/my_post.html` (spaces become underscores).
- Markdown files inside a subdirectory of `content/` are written to `public/<directory-name>.html`, named after the directory rather than the file. Several files in one directory therefore overwrite each other.

## Themes

The theme is a plain HTML file. These placeholders are replaced for each page:

| Placeholder          | Replaced with                            |
| -------------------- | ---------------------------------------- |
| `{{site_title}}`     | `title` from the config                  |
| `{{title}}`          | Page title                               |
| `{{author}}`         | Page author                              |
| `{{date}}`           | Page date                                |
| `{{description}}`    | Page description                         |
| `{{tags}}`           | Page tags, comma separated               |
| `{{menu}}`           | Navigation links built from `menu`       |
| `{{body}}`           | Rendered markdown body                   |
| `{{footer}}`         | `footer` from the config                 |

A ready-made theme is in `content/themes/post.html`. It has light and dark modes.

## Assets

Everything in `content/assets/` is copied recursively to `public/assets/`. Reference images in markdown as `assets/<file>`.

## Errors

Problems are reported on stderr with the file that caused them, and the process exits non-zero:

```
error: content/post.md: bad frontmatter: missing closing --- fence
```

| Exit code | Meaning                                          |
| --------- | ------------------------------------------------ |
| `0`       | Build succeeded                                  |
| `1`       | Build failed (I/O, YAML, frontmatter or markdown error) |
| `2`       | Wrong arguments; usage is printed                |

A missing `content/assets/` directory is not an error and is skipped.

## Testing

```bash
cargo test
```

The unit tests cover frontmatter parsing (CRLF, `---` inside values, missing fences, missing fields), markdown rendering, theme placeholder substitution, menu links and asset copying.

## Known Limitations

- The build stops at the first page that fails; other pages are not reported.
- Menu links are lowercased with spaces replaced by `_`, and they have no `.html` suffix. Serve `public/` with a server that resolves extensionless paths, or link directly to the page.
- The `posts` and `tags` menu entries in the example config have no generated index pages yet.

## Dependencies

- [`markdown`](https://crates.io/crates/markdown) for markdown to HTML
- [`serde`](https://crates.io/crates/serde) and [`yaml_serde`](https://crates.io/crates/yaml_serde) for config and frontmatter parsing


## AI Notice
README.md was written using Claude. There are suggestion by Claude/Gemini but were implemented by human.
