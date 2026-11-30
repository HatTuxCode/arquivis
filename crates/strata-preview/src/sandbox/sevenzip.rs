// SPDX-License-Identifier: MIT

//! External 7-Zip extraction, with only archive volumes and staging exposed.

use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::Stdio,
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
    thread,
    time::Duration,
};

#[cfg(test)]
mod tests;

pub struct Request<'a> {
    pub archive: &'a Path,
    pub output: &'a Path,
    pub password: Option<&'a str>,
    pub progress: &'a AtomicUsize,
    pub cancelled: &'a AtomicBool,
}

#[derive(Debug)]
pub enum Failure {
    Cancelled,
    Password,
    Other(String),
}

fn io_error(error: std::io::Error) -> Failure {
    Failure::Other(crate::error_text::io_error_message(&error))
}

/// The prefix includes punctuation so distinct volume sets cannot get mixed.
fn part(name: &str) -> Option<(&str, u64)> {
    let lower = name.to_ascii_lowercase();
    let end = name.len().checked_sub(4)?;
    if !lower.ends_with(".rar") {
        return None;
    }
    let start = lower[..end].rfind(".part")? + 5;
    let digits = name[start..end].trim_start_matches('.');
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let prefix_end = end - digits.len();
    Some((&name[..prefix_end], digits.parse().ok()?))
}

fn volumes(archive: &Path) -> Result<(PathBuf, Vec<PathBuf>), Failure> {
    let mut first = archive.to_path_buf();
    let Some((prefix, _)) = archive
        .file_name()
        .and_then(|name| name.to_str())
        .and_then(part)
    else {
        return Ok((first.clone(), vec![first]));
    };
    let mut found = Vec::new();
    for item in fs::read_dir(archive.parent().unwrap_or(Path::new("/"))).map_err(io_error)? {
        let item = item.map_err(io_error)?;
        let name = item.file_name();
        let Some((candidate, number)) = name.to_str().and_then(part) else {
            continue;
        };
        if candidate == prefix && item.file_type().map_err(io_error)?.is_file() {
            if number == 1 {
                first = item.path();
            }
            found.push(item.path());
        }
    }
    Ok((first, found))
}

fn command(request: &Request<'_>) -> Result<std::process::Command, Failure> {
    let bwrap = crate::trusted_command::resolve("bwrap").map_err(Failure::Other)?;
    let tool = super::sandbox_tool("7z")
        .ok_or_else(|| io_error(std::io::Error::from(std::io::ErrorKind::NotFound)))?;
    let archive = request.archive.canonicalize().map_err(io_error)?;
    let (first, volumes) = volumes(&archive)?;
    let template = super::command::runtime_command(&bwrap, false);
    // The preview template reserves fd 2 for bwrap's startup report and
    // closes it before exec. Here fd 2 must remain the tool's progress pipe.
    let mut command = std::process::Command::new(template.get_program());
    command.args(template.get_args().skip(2));
    command.args([
        "--ro-bind-try",
        "/bin",
        "/bin",
        "--ro-bind-try",
        "/etc/localtime",
        "/etc/localtime",
        "--dir",
        "/input",
        "--dir",
        "/output",
        "--setenv",
        "LANG",
        "C.UTF-8",
    ]);
    for volume in volumes {
        let name = volume
            .file_name()
            .ok_or_else(|| io_error(std::io::Error::from(std::io::ErrorKind::InvalidInput)))?;
        command
            .arg("--ro-bind")
            .arg(&volume)
            .arg(Path::new("/input").join(name));
    }
    // Pass the pinned directory on fd 1: Yama forbids bwrap from reopening
    // its parent's procfs descriptors. The shell then sends tool stdout to
    // the progress pipe on fd 2, without putting filenames into shell code.
    command.args(["--bind-fd", "1", "/output", "--chdir", "/output", "--"]);
    command
        .args(["/usr/bin/sh", "-c", "exec \"$@\" 1>&2", "strata-7z"])
        .arg(tool);
    command.args([
        "x",
        "-y",
        "-aou",
        "-bsp1",
        "-bso1",
        "-bse2",
        "-o/output",
        "--",
    ]);
    command.arg(Path::new("/input").join(first.file_name().unwrap_or_default()));
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::from(
            fs::File::open(request.output).map_err(io_error)?,
        ))
        .stderr(Stdio::piped());
    Ok(command)
}

/// Incremental terminal output parser; percent tokens can span pipe reads.
#[derive(Default)]
struct Percent {
    digits: String,
}

impl Percent {
    fn feed(&mut self, bytes: &[u8], progress: &AtomicUsize) {
        for &byte in bytes {
            if byte.is_ascii_digit() {
                self.digits.push(byte as char);
                if self.digits.len() > 3 {
                    self.digits.clear();
                }
            } else {
                if byte == b'%'
                    && let Ok(value) = self.digits.parse::<usize>()
                    && value <= 100
                {
                    // Publication still has to finish after the decoder reaches 100%.
                    progress.fetch_max(value.min(99), Ordering::Relaxed);
                }
                self.digits.clear();
            }
        }
    }
}

fn capture(mut input: impl Read, progress: Option<&AtomicUsize>) -> Result<String, Failure> {
    let mut tail = Vec::new();
    let mut parser = Percent::default();
    let mut buffer = [0; 4096];
    loop {
        let size = input.read(&mut buffer).map_err(io_error)?;
        if size == 0 {
            break;
        }
        if let Some(progress) = progress {
            parser.feed(&buffer[..size], progress);
        }
        tail.extend_from_slice(&buffer[..size]);
        if tail.len() > 65536 {
            tail.drain(..tail.len() - 65536);
        }
    }
    Ok(String::from_utf8_lossy(&tail).into_owned())
}

pub fn extract(request: Request<'_>) -> Result<(), Failure> {
    if request.cancelled.load(Ordering::Relaxed) {
        return Err(Failure::Cancelled);
    }
    let mut child = command(&request)?.spawn().map_err(io_error)?;
    let mut input = child.stdin.take();
    // Let 7z read a prompt response from the pipe; secrets never enter argv.
    if let (Some(password), Some(input)) = (request.password, input.as_mut()) {
        if let Err(error) = writeln!(input, "{password}") {
            let _ = child.kill();
            let _ = child.wait();
            return Err(io_error(error));
        }
    }
    drop(input);
    let stderr = child.stderr.take().expect("piped stderr");
    thread::scope(|scope| {
        let output = scope.spawn(|| capture(stderr, Some(request.progress)));
        let status = loop {
            if request.cancelled.load(Ordering::Relaxed) {
                let _ = child.kill();
                let _ = child.wait();
                break Err(Failure::Cancelled);
            }
            match child.try_wait() {
                Ok(Some(status)) => break Ok(status),
                Ok(None) => thread::sleep(Duration::from_millis(40)),
                Err(error) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    break Err(io_error(error));
                }
            }
        };
        let output = output
            .join()
            .map_err(|_| Failure::Other(crate::i18n::tr("Extraction stopped unexpectedly")))??;
        let status = status?;
        if status.success() {
            return Ok(());
        }
        let password_error = output.lines().any(|line| {
            line.starts_with("ERROR: Data Error in encrypted file. Wrong password?")
                || line == "Cannot open encrypted archive. Wrong password?"
                || (request.password.is_none() && line == "Enter password:")
        });
        if password_error {
            return Err(Failure::Password);
        }
        let errors = output
            .lines()
            .filter(|line| line.starts_with("ERROR:") || line.starts_with("Cannot "))
            .collect::<Vec<_>>()
            .join("\n");
        let detail = if errors.is_empty() { output } else { errors };
        Err(Failure::Other(
            detail
                .chars()
                .filter(|c| !c.is_control() || *c == '\n')
                .collect(),
        ))
    })
}
