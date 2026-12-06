//! A host for the unit tests: files, folders and variables as given, programs that answer as
//! scripted (matched by the command as the gate prints it), and every call and line recorded.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::host::{Entry, Host, Output, Program, Ran, RunError};

#[derive(Default)]
pub struct Scripted {
    pub files: HashMap<PathBuf, Vec<u8>>,
    pub folders: Vec<PathBuf>,
    /// Files that are file-system links.
    pub links: Vec<PathBuf>,
    pub vars: Vec<String>,
    /// Answers by the command as `Program::shown` writes it; the first match answers.
    pub answers: Vec<(String, Result<Ran, RunError>)>,
    pub calls: RefCell<Vec<Program>>,
    pub lines: RefCell<Vec<String>>,
    pub written: RefCell<Vec<(PathBuf, Vec<u8>)>>,
}

impl Scripted {
    pub fn folder(mut self, path: &str) -> Scripted {
        self.folders.push(PathBuf::from(path));
        self
    }

    pub fn file(mut self, path: &str, bytes: &[u8]) -> Scripted {
        self.files.insert(PathBuf::from(path), bytes.to_vec());
        self
    }

    pub fn link(mut self, path: &str) -> Scripted {
        self.links.push(PathBuf::from(path));
        self.file(path, b"")
    }

    pub fn set(mut self, variable: &str) -> Scripted {
        self.vars.push(variable.to_string());
        self
    }

    pub fn answer(mut self, command: &str, code: i32, stdout: &str) -> Scripted {
        let ran = Ran {
            code: Some(code),
            stdout: stdout.as_bytes().to_vec(),
            stderr: Vec::new(),
        };
        self.answers.push((command.to_string(), Ok(ran)));
        self
    }

    pub fn answer_err(mut self, command: &str, code: i32, stdout: &str, stderr: &str) -> Scripted {
        let ran = Ran {
            code: Some(code),
            stdout: stdout.as_bytes().to_vec(),
            stderr: stderr.as_bytes().to_vec(),
        };
        self.answers.push((command.to_string(), Ok(ran)));
        self
    }

    pub fn absent(mut self, command: &str) -> Scripted {
        self.answers
            .push((command.to_string(), Err(RunError::NotFound)));
        self
    }

    pub fn shown_calls(&self) -> Vec<String> {
        self.calls.borrow().iter().map(Program::shown).collect()
    }

    pub fn printed(&self) -> Vec<String> {
        self.lines.borrow().clone()
    }
}

impl Host for Scripted {
    fn read(&self, path: &Path) -> std::io::Result<Vec<u8>> {
        self.files.get(path).cloned().ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::NotFound, "no such file in the script")
        })
    }

    fn entry(&self, path: &Path) -> Entry {
        if self.folders.iter().any(|folder| folder == path) {
            Entry::Folder
        } else if self.files.contains_key(path) {
            Entry::File {
                link: self.links.iter().any(|link| link == path),
            }
        } else {
            Entry::Missing
        }
    }

    fn is_set(&self, variable: &str) -> bool {
        self.vars.iter().any(|set| set == variable)
    }

    fn run(&self, program: &Program) -> Result<Ran, RunError> {
        self.calls.borrow_mut().push(program.clone());
        let shown = program.shown();
        let Some((_, answer)) = self.answers.iter().find(|(command, _)| *command == shown) else {
            panic!("no answer scripted for: {shown}");
        };
        if program.output == Output::Pass
            && let Ok(ran) = answer
        {
            for line in String::from_utf8_lossy(&ran.stdout).lines() {
                self.lines.borrow_mut().push(line.to_string());
            }
        }
        answer.clone()
    }

    fn write(&self, path: &Path, bytes: &[u8]) -> std::io::Result<()> {
        self.written
            .borrow_mut()
            .push((path.to_path_buf(), bytes.to_vec()));
        Ok(())
    }

    fn line(&self, text: &str) {
        self.lines.borrow_mut().push(text.to_string());
    }
}
