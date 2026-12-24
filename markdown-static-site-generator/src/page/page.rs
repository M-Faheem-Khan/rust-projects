pub mod page {
    use crate::models::models::Page;
    use std::path::PathBuf;

    pub fn parse(path: PathBuf) -> Page {
        return read_properties(path.to_string_lossy().into_owned());
    }

    fn read_properties(path: String) -> Page {
        let mut page_properties = Page::default();
        let mut line_break = Page::FIELD_COUNT;
        page_properties.path = path.clone();
        let lines = std::fs::read_to_string(path).unwrap();
        for (i, line) in lines.lines().enumerate() {
            if line.starts_with("------") || i == Page::FIELD_COUNT {
                line_break = i;
                break;
            }

            if line.starts_with("@author:") {
                page_properties.author = line.replace("@author:", "").trim().to_string();
            } else if line.starts_with("@description:") {
                page_properties.description = line.replace("@description:", "").trim().to_string();
            } else if line.starts_with("@date:") {
                page_properties.date = line.replace("@date:", "").trim().to_string();
            } else if line.starts_with("@title:") {
                page_properties.title = line.replace("@title:", "").trim().to_string();
            } else if line.starts_with("@tags:") {
                page_properties.tags = line
                    .replace("@tags:", "")
                    .trim()
                    .to_string()
                    .split(",")
                    .map(str::to_string)
                    .collect();
            }
        }

        page_properties.content = markdown::to_html_with_options(
            lines
                .lines()
                .skip(line_break)
                .collect::<Vec<_>>()
                .join("\n")
                .as_str(),
            &markdown::Options::gfm(),
        ).unwrap();

        page_properties
    }
}
