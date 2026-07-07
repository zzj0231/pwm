use crate::model::{EntryId, PasswordEntry};
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Deserialize, Serialize)]
pub struct Vault {
    entries: Vec<PasswordEntry>,
}

impl Vault {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_entry(&mut self, entry: PasswordEntry) {
        self.entries.push(entry);
    }

    pub fn entries(&self) -> &[PasswordEntry] {
        &self.entries
    }

    pub fn find_by_id(&self, id: &EntryId) -> Option<&PasswordEntry> {
        self.entries.iter().find(|entry| &entry.id == id)
    }

    pub fn search(&self, keyword: &str) -> Vec<&PasswordEntry> {
        self.entries
            .iter()
            .filter(|entry| entry.matches_keyword(keyword))
            .collect()
    }

    pub fn match_location(&self, keyword: &str) -> Vec<&PasswordEntry> {
        self.entries
            .iter()
            .filter(|entry| entry.matches_location(keyword))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Location, Secret};

    // 创建 Github 私人账号
    fn github_private_entry() -> PasswordEntry {
        PasswordEntry::new(
            "GitHub 私人账号",
            Secret::new("private-secret"),
            vec![Location::Domain("github.com".to_string())],
            vec!["私人".to_string()],
            None,
        )
    }

    // 创建 Github 公司账号
    fn github_work_entry() -> PasswordEntry {
        PasswordEntry::new(
            "GitHub 公司账号",
            Secret::new("private-secret"),
            vec![Location::Domain("github.com".to_string())],
            vec!["私人".to_string()],
            None,
        )
    }

    // 增加条目
    #[test]
    fn can_add_entries() {
        let mut vault = Vault::new();

        vault.add_entry(github_private_entry());
        vault.add_entry(github_work_entry());

        assert_eq!(vault.entries().len(), 2);
    }

    // 相同位置可以匹配多个条目
    #[test]
    fn same_location_can_match_multiple_entries() {
        let mut vault = Vault::new();

        vault.add_entry(github_private_entry());
        vault.add_entry(github_work_entry());
        let matches = vault.match_location("github.com");

        assert_eq!(matches.len(), 2);
    }

    // 可以搜索标题、标签和位置
    #[test]
    fn can_search_by_title_tag_and_location() {
        let mut vault = Vault::new();
        vault.add_entry(github_private_entry());
        let matches = vault.search("GitHub");
        assert_eq!(matches.len(), 1);
    }

    // 可以按 ID 查找
    #[test]
    fn can_search_by_id() {
        let mut vault = Vault::new();
        let private_entry = github_private_entry();
        vault.add_entry(private_entry.clone());
        let matches = vault.find_by_id(&private_entry.id);

        assert_eq!(matches.is_some(), true);
    }
}
