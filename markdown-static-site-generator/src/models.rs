pub mod models {
    use std::collections::HashMap;

    #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
    pub struct Config {
        pub menu: HashMap<String, String>,
        #[serde(default)]
        pub pages: Vec<Page>,
        pub theme: String,
        pub footer: String,
        pub content: String,
        pub title: String,
    }

    #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
    pub struct Page {
        pub author: String,
        pub content: String,
        pub date: String,
        pub description: String,
        pub tags: Vec<String>,
        pub title: String,
        pub path: String,
    }

    impl Page {
        pub const FIELD_COUNT: usize = 8;
        pub fn default() -> Page {
            Page {
                author: String::new(),
                content: String::new(),
                date: String::new(),
                description: String::new(),
                title: String::new(),
                tags: Vec::new(),
                path: String::new(),
            }
        }
    }
}
