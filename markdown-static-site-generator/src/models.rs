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
        #[serde(default)]
        pub content: String,
        pub date: String,
        pub description: String,
        pub tags: Vec<String>,
        pub title: String,
        #[serde(default)]
        pub path: String,
    }
}
