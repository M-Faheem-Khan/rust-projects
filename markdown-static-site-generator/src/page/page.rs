pub mod page {
    use crate::errors::SsgError;
    use crate::models::Page;
    use std::{
        fs::read_to_string,
        path::{Path, PathBuf},
    };

    pub fn parse(path: PathBuf) -> Result<Page, SsgError> {
        let raw_content = read_to_string(&path).map_err(|source| SsgError::Io {
            path: path.clone(),
            source,
        })?;
        let (mut page_properties, idx) = split_frontmatter(&path, &raw_content)?;
        page_properties.path = path.to_string_lossy().into_owned();
        page_properties.content =
            markdown::to_html_with_options(&raw_content[idx..], &markdown::Options::gfm())
                .map_err(|e| SsgError::Markdown {
                    path: path.clone(),
                    reason: e.to_string(),
                })?;
        Ok(page_properties)
    }

    /// Splits `raw` into its parsed YAML frontmatter and the byte offset in `raw`
    /// where the markdown body starts (just after the closing `---` line).
    fn split_frontmatter(path: &Path, raw: &str) -> Result<(Page, usize), SsgError> {
        let err = |reason: &'static str| SsgError::Frontmatter {
            path: path.to_path_buf(),
            reason,
        };

        let open_len = if raw.starts_with("---\r\n") {
            5
        } else if raw.starts_with("---\n") {
            4
        } else {
            return Err(err("missing opening --- fence"));
        };

        // Walk line by line, tracking the byte offset into `raw`. The closing
        // fence must be a line that is exactly `---`.
        let mut offset = open_len;
        for line in raw[open_len..].split_inclusive('\n') {
            if line.trim_end() == "---" {
                let page: Page =
                    yaml_serde::from_str(&raw[open_len..offset]).map_err(|source| {
                        SsgError::Yaml {
                            path: path.to_path_buf(),
                            source,
                        }
                    })?;
                return Ok((page, offset + line.len()));
            }
            offset += line.len();
        }

        Err(err("missing closing --- fence"))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const FIELDS: &str = "author: a\ndate: d\ndescription: x\ntags: [t1, t2]\n";

        fn split(raw: &str) -> Result<(Page, usize), SsgError> {
            split_frontmatter(Path::new("test.md"), raw)
        }

        fn reason(err: SsgError) -> &'static str {
            match err {
                SsgError::Frontmatter { reason, .. } => reason,
                other => panic!("expected Frontmatter error, got {other}"),
            }
        }

        #[test]
        fn parses_frontmatter_and_returns_body_offset() {
            let raw = format!("---\n{FIELDS}title: Hello\n---\n# Body\n");
            let (page, idx) = split(&raw).unwrap();
            assert_eq!(page.title, "Hello");
            assert_eq!(page.author, "a");
            assert_eq!(page.tags, vec!["t1", "t2"]);
            assert_eq!(&raw[idx..], "# Body\n");
        }

        #[test]
        fn handles_crlf_line_endings() {
            let raw = format!("---\n{FIELDS}title: Hello\n---\n# Body\n").replace('\n', "\r\n");
            let (page, idx) = split(&raw).unwrap();
            assert_eq!(page.title, "Hello");
            assert_eq!(&raw[idx..], "# Body\r\n");
        }

        #[test]
        fn dashes_inside_a_value_do_not_end_frontmatter() {
            let raw = format!("---\n{FIELDS}title: \"a --- b\"\n---\nbody");
            let (page, idx) = split(&raw).unwrap();
            assert_eq!(page.title, "a --- b");
            assert_eq!(&raw[idx..], "body");
        }

        #[test]
        fn body_may_contain_a_horizontal_rule() {
            let raw = format!("---\n{FIELDS}title: T\n---\nabove\n\n---\n\nbelow");
            let (_, idx) = split(&raw).unwrap();
            assert_eq!(&raw[idx..], "above\n\n---\n\nbelow");
        }

        #[test]
        fn body_may_be_empty() {
            let raw = format!("---\n{FIELDS}title: T\n---");
            let (_, idx) = split(&raw).unwrap();
            assert_eq!(idx, raw.len());
        }

        #[test]
        fn missing_opening_fence_is_an_error() {
            let err = split("# just markdown\n").unwrap_err();
            assert_eq!(reason(err), "missing opening --- fence");
        }

        #[test]
        fn missing_closing_fence_is_an_error() {
            let raw = format!("---\n{FIELDS}title: T\n# no end\n");
            assert_eq!(reason(split(&raw).unwrap_err()), "missing closing --- fence");
        }

        #[test]
        fn missing_required_field_is_a_yaml_error() {
            let err = split("---\ntitle: T\n---\nbody").unwrap_err();
            assert!(matches!(err, SsgError::Yaml { .. }), "got {err}");
        }

        #[test]
        fn error_messages_name_the_file() {
            let err = split("nope").unwrap_err();
            assert!(err.to_string().starts_with("test.md:"), "got {err}");
        }

        #[test]
        fn parse_renders_gfm_and_records_path() {
            let path = std::env::temp_dir().join(format!("ssg-test-{}.md", std::process::id()));
            std::fs::write(
                &path,
                format!("---\n{FIELDS}title: T\n---\n| a |\n|---|\n| 1 |\n\n~~gone~~\n"),
            )
            .unwrap();
            let page = parse(path.clone()).unwrap();
            std::fs::remove_file(&path).unwrap();
            assert!(page.content.contains("<table>"), "got {}", page.content);
            assert!(page.content.contains("<del>gone</del>"));
            assert_eq!(page.path, path.to_string_lossy());
        }

        #[test]
        fn parse_reports_missing_file_as_io_error() {
            let err = parse(PathBuf::from("/definitely/not/here.md")).unwrap_err();
            assert!(matches!(err, SsgError::Io { .. }), "got {err}");
        }
    }
}
