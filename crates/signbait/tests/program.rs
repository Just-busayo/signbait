use signbait::{find, Program, Signer};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread::sleep,
    time::{Duration, Instant},
};

/// Package runners and test servers do this. Without a limit the run would never end.
#[test]
fn a_program_that_leaves_something_running_does_not_block_the_run() {
    let leaves: &[&str] = match cfg!(windows) {
        true => &["cmd", "/c", "start /b ping -n 30 127.0.0.1"],
        false => &["sh", "-c", "sleep 30 & exit 0"],
    };
    let command = leaves.iter().map(ToString::to_string).collect();
    let mut program = Program::new(command, Duration::from_secs(2));
    let request = find("raised-price").unwrap().request(0);
    let start = Instant::now();
    let error = program.answer(&request).unwrap_err();
    assert!(error.0.contains("keeps its output open"), "{error}");
    assert!(start.elapsed().as_secs() < 15);
}

/// This file's own test program plays the tested program and the one that it starts, so that the test
/// is the same on every system. The test runner takes the words after the name for more names, and the
/// roles find their file there.
fn role(name: &str, file: &Path) -> Vec<String> {
    let this = std::env::current_exe().unwrap();
    let (this, file) = (this.to_str().unwrap(), file.to_str().unwrap());
    [this, "--ignored", "--exact", name, file]
        .map(ToString::to_string)
        .to_vec()
}

fn given_file() -> PathBuf {
    PathBuf::from(std::env::args().next_back().unwrap())
}

/// Shows that it is alive by writing to a file. It ends by itself, in case nobody stops it.
fn beat(file: &Path) {
    let start = Instant::now();
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(file)
        .unwrap();
    while start.elapsed().as_secs() < 30 {
        file.write_all(b".").unwrap();
        sleep(Duration::from_millis(20));
    }
}

/// Leaves it running, as a careless program would.
#[allow(clippy::zombie_processes)]
fn start_another(file: &Path) {
    let words = role("the_other_program", file);
    Command::new(&words[0])
        .args(&words[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    while size(file) == 0 {
        sleep(Duration::from_millis(5));
    }
}

#[test]
#[ignore = "a role, started by the tests below"]
fn the_other_program() {
    beat(&given_file());
}

#[test]
#[ignore = "a role, started by the tests below"]
fn starts_another_and_hangs() {
    start_another(&given_file());
    beat(&given_file().with_extension("first"));
}

#[test]
#[ignore = "a role, started by the tests below"]
fn starts_another_and_ends() {
    start_another(&given_file());
}

fn size(file: &Path) -> u64 {
    fs::metadata(file).map_or(0, |data| data.len())
}

/// Whether the program behind this file was alive and is not any more.
fn is_gone(file: &Path) -> bool {
    // Being stopped takes the system a moment.
    sleep(Duration::from_millis(500));
    let before = size(file);
    sleep(Duration::from_millis(500));
    before > 0 && size(file) == before
}

/// An empty place for the files of one test.
fn folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    folder
}

fn ask(role_name: &str, file: &Path) -> String {
    let mut program = Program::new(role(role_name, file), Duration::from_secs(5));
    let request = find("raised-price").unwrap().request(0);
    program.answer(&request).unwrap_err().0
}

#[test]
fn a_timeout_stops_the_program_and_what_it_started() {
    let file = folder("timeout").join("other");
    let error = ask("starts_another_and_hangs", &file);
    assert!(error.contains("no answer within 5 seconds"), "{error}");
    assert!(is_gone(&file.with_extension("first")), "the program runs");
    assert!(is_gone(&file), "what it started still runs");
}

#[test]
fn what_a_program_started_ends_with_it() {
    let file = folder("end").join("other");
    let error = ask("starts_another_and_ends", &file);
    // The program ended well, and what it printed are the test runner's own words. On Windows the other
    // one inherits the output even though it was given none, so there the output stays open.
    let expected = match cfg!(windows) {
        true => "keeps its output open",
        false => "not JSON",
    };
    assert!(error.contains(expected), "{error}");
    assert!(is_gone(&file), "what it started still runs");
}
