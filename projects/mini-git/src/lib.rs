use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::io;
use std::path::{Path, PathBuf};

use crate::DiffKind::{FileAdded, FileDeleted, FileModified};

fn hash<T: Hash + ?Sized>(value: &T) -> u64 {
    let mut hasher = std::hash::DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub struct CommitId(pub u64);

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct BranchName(pub String);

impl std::borrow::Borrow<str> for BranchName {
    fn borrow(&self) -> &str {
        &self.0
    }
}

pub struct Commit {
    pub parent: Option<CommitId>,
    pub message: String,
    pub files: HashMap<PathBuf, String>,
}

#[derive(Debug)]
pub struct Branch {
    pub name: BranchName,
    pub head: CommitId,
}

#[derive(Debug, Eq, PartialEq)]
pub struct DiffEntry<'a> {
    pub path: PathBuf,
    pub kind: DiffKind,
    pub lines: Vec<DiffLine<'a>>,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum DiffKind {
    FileAdded,
    FileDeleted,
    FileModified,
}

#[derive(Debug, PartialEq, Eq)]
pub enum DiffLine<'a> {
    Added(&'a str),
    Removed(&'a str),
    Unchanged(&'a str),
}

// no need for created, cuz created = modified("")
#[derive(PartialEq, Eq)]
enum FileChange {
    Deleted,
    Modified(String), // new content
}

pub struct Repository {
    pub commits: HashMap<CommitId, Commit>,
    pub branches: HashMap<BranchName, CommitId>,
    pub current_branch: BranchName,
    pub changes: HashMap<PathBuf, FileChange>,
}

/// Calculates longest common subsequence between A and B.
///
/// Returns a vector of tuples (index in A, index in B) of the common elements.
fn longest_common_subsequence(seq_a: &[u64], seq_b: &[u64]) -> Vec<(usize, usize)> {
    let width = seq_b.len() + 1;
    let height = seq_a.len() + 1;
    let mut table = vec![0; width * height];

    for i in 0..seq_a.len() {
        for j in 0..seq_b.len() {
            table[(i + 1) * width + (j + 1)] = if seq_a[i] == seq_b[j] {
                table[i * width + j] + 1
            } else {
                std::cmp::max(table[(i + 1) * width + j], table[i * width + j + 1])
            }
        }
    }

    //  reconstruct
    let mut i = seq_a.len();
    let mut j = seq_b.len();
    let mut result = Vec::new();

    while i > 0 && j > 0 {
        if seq_a[i - 1] == seq_b[j - 1] {
            result.push((i - 1, j - 1));
            i -= 1;
            j -= 1;
        } else if table[(i - 1) * width + j] >= table[i * width + (j - 1)] {
            i -= 1;
        } else {
            j -= 1;
        }
    }

    result.reverse();
    result
}

pub trait FileSystem {
    /// Отваря файл за четене.
    /// Ако файлът не съществува, връща IО грешка с `kind() == io::ErrorKind::NotFound`
    fn open_read<'a>(&'a self, path: &Path) -> Result<Box<dyn io::Read + 'a>, io::Error>;

    /// Отваря файл за писане.
    /// Ако файлът не съществува го създава, ако съществува изтрива текущото му съдържание (truncate).
    fn open_write<'a>(&'a mut self, path: &Path) -> Result<Box<dyn io::Write + 'a>, io::Error>;

    /// Изтрива файл.
    fn unlink(&mut self, path: &Path) -> Result<(), io::Error>;
}

#[derive(Debug)]
pub struct StageError {
    reason: String,
}

#[derive(Debug)]
pub struct CommitError {
    reason: String,
}

#[derive(Debug)]
pub struct CheckoutError {
    reason: String,
}

#[derive(Debug)]
pub struct InvalidCommit {
    reason: String,
}

#[derive(Debug, Eq, PartialEq)]
pub struct DuplicateBranchError;

//  ------- convert errors automaticaly-------

impl From<std::io::Error> for StageError {
    fn from(err: std::io::Error) -> Self {
        Self {
            reason: err.to_string(),
        }
    }
}

impl From<std::io::Error> for CommitError {
    fn from(err: std::io::Error) -> Self {
        Self {
            reason: err.to_string(),
        }
    }
}

impl From<std::io::Error> for CheckoutError {
    fn from(err: std::io::Error) -> Self {
        Self {
            reason: err.to_string(),
        }
    }
}

impl From<std::io::Error> for InvalidCommit {
    fn from(err: std::io::Error) -> Self {
        Self {
            reason: err.to_string(),
        }
    }
}

//  -------------------------------------------

impl Repository {
    const DEFAULT_CAP: usize = 8;

    pub fn init(main_branch: &str) -> Self {
        let initial_commit = Commit {
            parent: None,
            message: "initial commit".to_owned(),
            files: HashMap::new(),
        };

        let id = CommitId(0);

        let mut commits = HashMap::with_capacity(Repository::DEFAULT_CAP);
        let mut branches = HashMap::with_capacity(Repository::DEFAULT_CAP);

        commits.insert(id, initial_commit);
        branches.insert(BranchName(main_branch.to_owned()), id);

        Self {
            commits: commits,
            branches: branches,
            current_branch: BranchName(main_branch.to_owned()),
            changes: HashMap::with_capacity(Repository::DEFAULT_CAP),
        }
    }

    pub fn new_branch(&mut self, branch_name: &str) -> Result<BranchName, DuplicateBranchError> {
        if self.branches.contains_key(branch_name) {
            return Err(DuplicateBranchError);
        }

        let name = BranchName(branch_name.to_owned());
        let head = self.current_head();

        self.branches.insert(name.clone(), head);
        Ok(name)
    }

    pub fn branch(&self, name: &str) -> Option<Branch> {
        let &head = self.branches.get(name)?;

        Some(Branch {
            name: BranchName(name.to_owned()),
            head: head,
        })
    }

    // help function to get commitId of the current branch's head (which should always exist)
    fn current_head(&self) -> CommitId {
        *self
            .branches
            .get(&self.current_branch)
            .expect("Current branch doesn't point to a commit!")
    }

    // help function to get current files (which should always exist)
    fn current_files(&self) -> &HashMap<PathBuf, String> {
        let head = self.current_head();
        let commit = self.commits.get(&head).unwrap();
        &commit.files
    }

    pub fn current_branch(&self) -> Branch {
        Branch {
            name: self.current_branch.clone(),
            head: self.current_head(),
        }
    }

    pub fn stage_change(&mut self, path: &Path, fs: &dyn FileSystem) -> Result<(), StageError> {
        let mut contents = String::new();

        let change_type = match fs.open_read(path) {
            Ok(mut reader) => {
                reader.read_to_string(&mut contents)?;

                FileChange::Modified(contents)
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => FileChange::Deleted,
            Err(err) => {
                return Err(StageError {
                    reason: err.to_string(),
                });
            }
        };

        self.changes.insert(path.to_owned(), change_type);

        Ok(())
    }

    // helper to get a commit by id\
    fn get_commit(&self, id: CommitId) -> Result<&Commit, InvalidCommit> {
        self.commits.get(&id).ok_or(InvalidCommit {
            reason: format!("Commit id {:?} doesn't exist.", id.0),
        })
    }

    pub fn commit(&mut self, message: &str) -> Result<CommitId, CommitError> {
        if message.is_empty() {
            return Err(CommitError {
                reason: "Commit message is empty.".to_string(),
            });
        }

        if self.changes.is_empty() {
            return Err(CommitError {
                reason: "No staged changes.".to_string(),
            });
        }

        let branch = self.current_branch();

        let mut files = self.current_files().clone();

        for (path, change) in std::mem::take(&mut self.changes) {
            match change {
                FileChange::Modified(content) => {
                    files.insert(path, content);
                }
                FileChange::Deleted => {
                    files.remove(&path);
                }
            }
        }

        let commit = Commit {
            parent: Some(branch.head),
            message: message.to_owned(),
            files: files,
        };

        // понеже няма изтриване на commit-и, това би трябвало да работи
        let id = CommitId(self.commits.len() as u64);

        self.commits.insert(id, commit);
        self.branches.insert(branch.name.to_owned(), id);

        Ok(id)
    }

    pub fn checkout(
        &mut self,
        branch_name: &BranchName,
        fs: &mut dyn FileSystem,
    ) -> Result<(), CheckoutError> {
        if !self.changes.is_empty() {
            return Err(CheckoutError {
                reason: "There is uncommited changes.".to_string(),
            });
        }

        let files = self.current_files();

        let &head = self.branches.get(branch_name).ok_or(CheckoutError {
            reason: "This branch doesn't exist.".to_string(),
        })?;

        let commit = self
            .get_commit(head)
            .map_err(|e| CheckoutError { reason: e.reason })?;

        // delete
        for path in files.keys() {
            if !commit.files.contains_key(path) {
                fs.unlink(path)?;
            }
        }

        // create/update
        for (path, contents) in &commit.files {
            if files.get(path) == Some(contents) {
                continue;
            }

            let mut writer = fs.open_write(path)?;
            writer.write_all(contents.as_bytes())?;
        }

        self.current_branch = branch_name.clone();

        Ok(())
    }

    pub fn diff(
        &self,
        left_id: CommitId,
        right_id: CommitId,
    ) -> Result<Vec<DiffEntry<'_>>, InvalidCommit> {
        let commit_left = self.get_commit(left_id)?;
        let commit_right = self.get_commit(right_id)?;

        let files_left = &commit_left.files;
        let files_right = &commit_right.files;

        let mut diffs = Vec::new();

        // iterator to all path
        let paths = files_left
            .keys()
            .chain(files_right.keys().filter(|&p| !files_left.contains_key(p)));

        for path in paths.into_iter() {
            if files_left.get(path) == files_right.get(path) {
                continue;
            }

            let mut entry = DiffEntry {
                path: path.to_owned(),
                kind: FileModified,
                lines: Vec::new(),
            };

            let (content_left, content_right): (&str, &str) =
                match (files_left.get(path), files_right.get(path)) {
                    (Some(left), Some(right)) => {
                        entry.kind = FileModified;
                        (left, right)
                    }
                    (Some(left), None) => {
                        entry.kind = FileDeleted;
                        (left, "")
                    }
                    (None, Some(right)) => {
                        entry.kind = FileAdded;
                        ("", right)
                    }
                    _ => unreachable!(),
                };

            let lines_left: Vec<_> = content_left.split_inclusive('\n').collect();
            let lines_right: Vec<_> = content_right.split_inclusive('\n').collect();
            let hashes_left = lines_left.iter().map(hash).collect::<Vec<_>>();
            let hashes_right = lines_right.iter().map(hash).collect::<Vec<_>>();

            let lcs = longest_common_subsequence(&hashes_left, &hashes_right);

            let (mut prev_left, mut prev_right) = (0, 0);
            for (curr_left, curr_right) in lcs {
                for line in &lines_left[prev_left..curr_left] {
                    entry.lines.push(DiffLine::Removed(line));
                }

                for line in &lines_right[prev_right..curr_right] {
                    entry.lines.push(DiffLine::Added(line));
                }

                entry.lines.push(DiffLine::Unchanged(lines_left[curr_left]));

                prev_left = curr_left + 1;
                prev_right = curr_right + 1;
            }

            // Process any remaining lines after the last LCS match.
            for line in &lines_left[prev_left..] {
                entry.lines.push(DiffLine::Removed(line));
            }

            for line in &lines_right[prev_right..] {
                entry.lines.push(DiffLine::Added(line));
            }

            diffs.push(entry);
        }

        Ok(diffs)
    }
}

#[cfg(test)]
mod tests {
    use super::longest_common_subsequence as lcs;
    use super::*;

    // --------------- longest_common_subsequence tests ---------------

    #[test]
    fn test_no_lcs() {
        let empty = Vec::new();

        assert_eq!(lcs(&[], &[]), empty);
        assert_eq!(lcs(&[], &[1, 1, 1]), empty);
        assert_eq!(lcs(&[1, 1, 1], &[]), empty);
        assert_eq!(lcs(&[1, 2], &[3, 4]), empty);
        assert_eq!(lcs(&[1, 1, 1], &[2, 2, 2]), empty);
    }

    #[test]
    fn test_lcs() {
        assert_eq!(lcs(&[1, 2, 3], &[1]), vec![(0, 0)]);
        assert_eq!(lcs(&[2], &[1, 2, 3]), vec![(0, 1)]);
        assert_eq!(
            lcs(&[1, 3, 4, 5, 7], &[1, 2, 3, 5, 6, 7]),
            vec![(0, 0), (1, 2), (3, 3), (4, 5)]
        );
    }

    // --------------- repository tests ---------------

    const MAIN: &str = "main";
    const NEW: &str = "new";

    #[test]
    fn test_init() {
        let repo = Repository::init(MAIN);

        assert_eq!(repo.commits.len(), 1);
        assert_eq!(repo.branches.len(), 1);

        let branch = repo.branches.get(MAIN).unwrap();
        let commit = repo.commits.get(branch).unwrap();

        assert_eq!(repo.current_branch, BranchName(MAIN.to_owned()));
        assert_eq!(commit.parent, None);
        assert!(commit.files.is_empty());
    }

    #[test]
    fn test_new_branch() {
        let mut repo = Repository::init(MAIN);
        let head = repo.current_head();

        let new_branch = repo.new_branch(NEW).unwrap();
        assert_eq!(new_branch, BranchName(NEW.to_owned()));
        assert_eq!(repo.branches.len(), 2);

        // new branch shouldnt checkout, so current branch should still be main
        assert_eq!(repo.current_branch, BranchName(MAIN.to_owned()));

        // both branches should point to the same commit
        assert_eq!(repo.branches.get(MAIN), Some(&head));
        assert_eq!(repo.branches.get(NEW), Some(&head));
    }

    #[test]
    fn test_new_branch_duplicate() {
        let mut repo = Repository::init(MAIN);
        let head = repo.current_head();

        assert_eq!(repo.new_branch(MAIN), Err(DuplicateBranchError));

        // check stuff is unchanged
        assert_eq!(repo.branches.get(MAIN), Some(&head));
        assert_eq!(repo.branches.len(), 1);
    }

    #[test]
    fn test_branch() {
        let repo = Repository::init(MAIN);

        let branch = repo.branch(MAIN).expect("Branch should exist");
        let head = repo.current_head();
        assert_eq!(branch.name, BranchName(MAIN.to_owned()));
        assert_eq!(branch.head, head);

        // shouldnt exist
        assert!(repo.branch(NEW).is_none());
    }

    #[test]
    fn test_current_branch() {
        let repo = Repository::init(MAIN);

        let branch = repo.current_branch();
        let head = repo.current_head();
        assert_eq!(branch.name, BranchName(MAIN.to_owned()));
        assert_eq!(branch.head, head);
    }
}
