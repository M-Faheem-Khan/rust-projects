mod errors;
mod models;
mod page;

pub mod lib {
    use std::{
        collections::HashMap,
        fs::{create_dir, write},
        path::{Path, PathBuf},
    };

    use crate::{
        errors::SsgError,
        models::{Config, Page},
        page::page::page::parse,
    };

    pub fn build(config_path: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
        create_public_dir_if_not_exist()?;
        let to = std::path::PathBuf::new().join("public/assets");
        let from = std::path::PathBuf::new().join("content/assets");
        copy_assets_dir_if_exists(&to, &from)?;

        let config_str =
            std::fs::read_to_string(config_path.clone()).map_err(|err| SsgError::Io {
                path: config_path.clone(),
                source: err,
            })?;

        let mut config: Config =
            yaml_serde::from_str(&config_str).map_err(|err| SsgError::Yaml {
                path: config_path.clone().to_path_buf(),
                source: err,
            })?;

        let theme: String = std::fs::read_to_string(&config.theme).map_err(|err| SsgError::Io {
            path: PathBuf::from(&config.theme),
            source: err,
        })?;

        let headers: String = build_headers(&config.menu);
        // Directory holding the theme: its contents are not pages.
        let theme_dir = Path::new(&config.theme).parent().map(Path::to_path_buf);

        for entry in std::fs::read_dir(&config.content).map_err(|err| SsgError::Io {
            path: PathBuf::from(&config.content),
            source: err,
        })? {
            let path = entry?.path();
            if theme_dir.as_deref() != Some(path.as_path()) {
                if path.is_dir() {
                    for md in std::fs::read_dir(&path).map_err(|err| SsgError::Io {
                        path: path.clone(),
                        source: err,
                    })? {
                        let md_path = md?.path();
                        if md_path.extension().is_some_and(|ext| ext == "md") {
                            let public_path = format!(
                                "public/{}.html",
                                md_path
                                    .parent()
                                    .unwrap()
                                    .to_string_lossy()
                                    .replace("content/", "")
                            );
                            let page = build_page(md_path, public_path, &theme, &headers, &config)?;
                            config.pages.push(page);
                        }
                    }
                } else if path.extension().is_some_and(|ext| ext == "md") {
                    let public_path = format!(
                        "public/{}.html",
                        path.file_stem()
                            .unwrap()
                            .to_string_lossy()
                            .replace(" ", "_")
                    );
                    let page = build_page(path, public_path, &theme, &headers, &config)?;
                    config.pages.push(page);
                }
            }
        }
        println!("{:?} pages were written.", config.pages.len());
        Ok(())
    }

    /// Parses one markdown file, renders it with the theme and writes it to
    /// `public_path`. Returns the parsed page so the caller can record it.
    fn build_page(
        md_path: PathBuf,
        public_path: String,
        theme: &str,
        headers: &str,
        config: &Config,
    ) -> Result<Page, SsgError> {
        let mut page = parse(md_path)?;
        if page.title.is_empty() {
            page.title = config.title.clone();
        }
        let body = build_post(theme, headers, config, &page);
        write_page(public_path, body)?;
        Ok(page)
    }

    fn build_headers(headers: &HashMap<String, String>) -> String {
        let header_html = "<a href=\"{{path}}\">{{val}}</a>";
        let mut headers_html: Vec<String> = Vec::new();

        for (k, v) in headers.iter() {
            // must be lowercase with no space(replaced with "_"
            let header_path = v.to_ascii_lowercase().replace(" ", "_");

            headers_html.push(
                header_html
                    .replace("{{val}}", &k)
                    .replace("{{path}}", &header_path),
            );
        }

        return headers_html.join("").to_string();
    }

    fn build_post(theme: &str, header: &str, config: &Config, page: &Page) -> String {
        theme
            .replace("{{site_title}}", &config.title)
            .replace("{{title}}", &page.title)
            .replace("{{author}}", &page.author)
            .replace("{{date}}", &page.date)
            .replace("{{description}}", &page.description)
            .replace("{{tags}}", &page.tags.join(", "))
            .replace("{{menu}}", header)
            .replace("{{body}}", &page.content)
            .replace("{{footer}}", &config.footer)
    }

    fn write_page(path: String, content: String) -> Result<(), SsgError> {
        write(&path, content).map_err(|source| SsgError::Io {
            path: PathBuf::from(&path),
            source,
        })?;
        println!("Written {}.", &path);
        Ok(())
    }

    fn create_public_dir_if_not_exist() -> Result<(), SsgError> {
        let path = std::path::Path::new("public");
        if !path.is_dir() {
            create_dir(path).map_err(|source| SsgError::Io {
                path: path.to_path_buf(),
                source,
            })?;
            println!("Successfully created {}", path.to_string_lossy());
        }
        Ok(())
    }

    fn copy_assets_dir_if_exists(to: &Path, from: &Path) -> Result<(), SsgError> {
        if !from.is_dir() {
            return Ok(());
        }
        let io_err = |path: &Path| {
            let path = path.to_path_buf();
            move |source| SsgError::Io { path, source }
        };
        std::fs::create_dir_all(to).map_err(io_err(to))?;
        for item in std::fs::read_dir(from).map_err(io_err(from))? {
            let entry = item.map_err(io_err(from))?;
            let target = to.join(entry.file_name());
            if entry.file_type().map_err(io_err(&entry.path()))?.is_dir() {
                copy_assets_dir_if_exists(&target, &entry.path())?;
            } else {
                std::fs::copy(entry.path(), &target).map_err(io_err(&entry.path()))?;
            }
        }
        Ok(())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn config() -> Config {
            yaml_serde::from_str(
                "menu: {home: /}\ntheme: t.html\nfooter: Foot\ncontent: content\ntitle: Site",
            )
            .unwrap()
        }

        fn page() -> Page {
            Page {
                author: "Ann".into(),
                content: "<p>hi</p>".into(),
                date: "Jan 1".into(),
                description: "Desc".into(),
                tags: vec!["a".into(), "b".into()],
                title: "Title".into(),
                path: String::new(),
            }
        }

        #[test]
        fn build_post_fills_every_placeholder() {
            let theme = "{{site_title}}|{{title}}|{{author}}|{{date}}|{{description}}|{{tags}}|{{menu}}|{{body}}|{{footer}}";
            let out = build_post(theme, "<nav>", &config(), &page());
            assert_eq!(out, "Site|Title|Ann|Jan 1|Desc|a, b|<nav>|<p>hi</p>|Foot");
        }

        #[test]
        fn build_headers_lowercases_and_underscores_paths() {
            let mut menu = HashMap::new();
            menu.insert("About Us".to_string(), "/About Us".to_string());
            assert_eq!(
                build_headers(&menu),
                "<a href=\"/about_us\">About Us</a>"
            );
        }

        #[test]
        fn copy_assets_is_a_noop_when_source_is_missing() {
            let from = PathBuf::from("/definitely/not/here");
            let to = std::env::temp_dir().join("ssg-never-created");
            assert!(copy_assets_dir_if_exists(&to, &from).is_ok());
            assert!(!to.exists());
        }

        #[test]
        fn copy_assets_copies_nested_files() {
            let root = std::env::temp_dir().join(format!("ssg-assets-{}", std::process::id()));
            let (from, to) = (root.join("from"), root.join("to"));
            std::fs::create_dir_all(from.join("img")).unwrap();
            std::fs::write(from.join("a.txt"), "a").unwrap();
            std::fs::write(from.join("img/b.txt"), "b").unwrap();

            copy_assets_dir_if_exists(&to, &from).unwrap();

            assert_eq!(std::fs::read_to_string(to.join("a.txt")).unwrap(), "a");
            assert_eq!(std::fs::read_to_string(to.join("img/b.txt")).unwrap(), "b");
            std::fs::remove_dir_all(&root).unwrap();
        }

        #[test]
        fn write_page_reports_the_failing_path() {
            let err = write_page("/definitely/not/here/x.html".into(), "x".into()).unwrap_err();
            assert!(err.to_string().contains("/definitely/not/here/x.html"), "got {err}");
        }
    }
}
