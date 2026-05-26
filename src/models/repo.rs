#[derive(Debug)]
pub struct RepoInfo {
    pub language: String,
    pub entry_points: Vec<String>,
    pub important_files: Vec<String>,
    pub directories: Vec<DirectoryInfo>,
    pub git: Option<GitInfo>,
    pub features: Vec<String>,
    pub suggested_files: Vec<String>,
    pub architecture_kind: String,
    pub architecture_reasons: Vec<String>,
    pub stats: SummaryStats,
    pub version: String,
}

#[derive(Debug)]
pub struct DirectoryInfo {
    pub name: String,
    pub file_count: usize,
}

#[derive(Debug)]
pub struct GitInfo {
    pub branch: String,
    pub last_commit: String,
    pub contributors: usize,
}

#[derive(Debug)]
pub struct SummaryStats {
    pub files: usize,
    pub directories: usize,
    pub lines: usize,
    pub code_lines: usize,
    pub largest_directory: String,
}