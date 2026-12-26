mod models;
mod page;

pub mod lib {
    use std::{
        collections::HashMap,
        fs::{create_dir, write},
        path::{PathBuf},
    };

    use crate::{
        models::models::{Config, Page},
        page::page::page::parse,
    };

    pub fn build(config_path: &String) {
        create_public_dir_if_not_exist();
        let to = std::path::PathBuf::new().join("public/assets");
        let from = std::path::PathBuf::new().join("content/assets");
        copy_assets_dir_if_exists(&to, &from);

        let config_str = std::fs::read_to_string(config_path).unwrap();
        let mut config: Config = yaml_serde::from_str(&config_str).unwrap();
        let theme: String = std::fs::read_to_string(&config.theme).unwrap();

        let headers: String = build_headers(&config.menu);

        for entry in std::fs::read_dir(&config.content).unwrap() {
            let path = entry.unwrap().path();
            if !path.starts_with(&config.theme.replace("theme.html", "")) {
                if path.is_dir() {
                    for md in std::fs::read_dir(path).unwrap() {
                        let md_path = md.unwrap().path();
                        if md_path.extension().unwrap().to_string_lossy() == "md" {
                            let mut page = parse(md_path.clone());
                            if page.title == String::new() {
                                page.title = config.title.clone();
                            }

                            let public_path = format!(
                                "public/{}.html",
                                md_path
                                    .clone()
                                    .parent()
                                    .unwrap()
                                    .to_string_lossy()
                                    .replace("content/", "")
                            );
                            let _ = &config.pages.push(page.clone());
                            let page_body = build_post(&theme, &headers, config.clone(), page);
                            write_page(public_path, page_body);
                        }
                    }
                } else if path.extension().unwrap() == "md" {
                    let mut page = parse(path.clone());
                    let public_path = format!(
                        "public/{}.html",
                        path.clone()
                            .file_stem()
                            .unwrap()
                            .to_string_lossy()
                            .replace(" ", "_")
                    );
                    if page.title == String::new() {
                        page.title = config.title.clone();
                    }
                    let _ = &config.pages.push(page.clone());
                    let page_body = build_post(&theme, &headers, config.clone(), page);
                    write_page(public_path, page_body);
                }
            }
        }
        println!("{:?} pages were written.", config.pages.len());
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

    fn build_post(theme: &String, header: &String, config: Config, page: Page) -> String {
        let page_theme = theme.clone();

        return page_theme
            .replace("{{site_title}}", &config.title)
            .replace("{{title}}", &page.title)
            .replace("{{author}}", &page.author)
            .replace("{{date}}", &page.date)
            .replace("{{description}}", &page.description)
            .replace("{{tags}}", &page.tags.join(", "))
            .replace("{{menu}}", &header)
            .replace("{{body}}", &page.content)
            .replace("{{footer}}", &config.footer);
    }

    fn write_page(path: String, content: String) {
        match write(&path, content) {
            Ok(_) => {
                println!("Written {}.", &path);
            }
            Err(e) => {
                println!("Error: unable to create write to {}. - {}", &path, e);
            }
        }
    }

    fn create_public_dir_if_not_exist() {
        let path = std::path::Path::new("public");
        if !path.is_dir() {
            match create_dir(path) {
                Ok(_) => {
                    println!("Successfully created {}", path.to_string_lossy());
                }
                Err(e) => {
                    println!("Error: unable to create public directory. - {}", e)
                }
            }
        }
    }

    fn copy_assets_dir_if_exists(to: &PathBuf, from: &PathBuf) {
        std::fs::create_dir_all(to).unwrap();
        for item in std::fs::read_dir(from).unwrap() {
            let entry = item.unwrap();
            let target = to.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy_assets_dir_if_exists(&entry.path(), &target);
            } else {
                std::fs::copy(entry.path(), target).unwrap();
            }
        }
    }
}
