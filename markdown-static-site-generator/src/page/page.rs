pub mod page {
    use crate::models::models::Page;
    use std::{fs::read_to_string, path::PathBuf};

    pub fn parse(path: PathBuf) -> Page {
        let raw_content = read_to_string(&path).unwrap();
        let (mut page_properties, idx) = split_frontmatter(&raw_content);
        page_properties.path = path.to_string_lossy().into_owned();
        page_properties.content =
            markdown::to_html_with_options(&raw_content[idx..], &markdown::Options::gfm()).unwrap();
        return page_properties;
    }

    fn split_frontmatter(raw_content: &String) -> (Page, usize) {
        let rest = raw_content
            .strip_prefix("---\n")
            .or_else(|| raw_content.strip_prefix("---\r\n"))
            .ok_or("missing opening --- fence")
            .unwrap();

        // get the index of the second prefix
        let idx = rest.find("---").unwrap();
        let page: Page = yaml_serde::from_str(&rest[..idx]).unwrap();
        return (page, idx + 3);
    }
}
