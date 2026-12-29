//! Tests a program: the request goes to its standard input, the answer comes from its output.

use super::Signer;
use crate::{Answer, BadAnswer, Request};
use process_wrap::std::{ChildWrapper, CommandWrap};
use std::{
    io::{Read, Write},
    process::{ExitStatus, Stdio},
    sync::{
        mpsc::{channel, Receiver},
        Arc, Mutex, MutexGuard, PoisonError,
    },
    thread,
    time::{Duration, Instant},
};

/// Holds the throwaway secret key, for programs that sign themselves.
const KEY_VARIABLE: &str = "SIGNBAIT_SECRET_KEY";

/// The most that is read from a program. An answer is a few lines.
const MAX_OUTPUT: u64 = 1_000_000;

/// Starts a program once for each request, so that no request can influence the next.
///
/// When the answer is there, or the time is up, the program is stopped together with everything it
/// started. On Unix, a process that moves to a process group of its own gets away.
///
/// The program runs with your rights and sees your environment variables. Test only programs that
/// you would run anyway.
pub struct Program {
    command: Vec<String>,
    timeout: Duration,
}

impl Program {
    /// `command` is the program and its arguments. It gets `timeout` for each request.
    pub fn new(command: Vec<String>, timeout: Duration) -> Self {
        Self { command, timeout }
    }

    /// Stop every program that runs now, with everything it started, and start no more.
    ///
    /// Call it before the process ends early, for example on Ctrl-C. On Unix the programs are in process
    /// groups of their own, so the terminal does not interrupt them.
    pub fn stop_all() {
        let mut running = lock(&RUNNING);
        running.stopped = true;
        for child in &running.children {
            let _ = lock(child).start_kill();
        }
    }

    fn talk(&self, request: &str, secret_key: &str) -> Result<String, String> {
        let start = Instant::now();
        let (program, args) = self.command.split_first().ok_or("no program was given")?;
        let command = CommandWrap::with_new(program, |command| {
            command
                .args(args)
                .env(KEY_VARIABLE, secret_key)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
        });
        // Dropping this stops whatever is left, on every way out of this function.
        let family =
            Family::start(command).map_err(|error| format!("cannot start `{program}`: {error}"))?;
        let mut child = family.child();
        // Reading and writing on threads of their own, because either side may block.
        let input = child.stdin().take();
        let text = request.to_string();
        thread::spawn(move || {
            // A program that answers without reading everything is fine.
            let _ = input.map(|mut input| input.write_all(text.as_bytes()));
        });
        let output = child.stdout().take().map(collect);
        let errors = child.stderr().take().map(collect);
        drop(child);
        let status = family.wait(self.timeout)?;
        // The output stays open as long as anything the program started still holds it.
        let received = |stream: Option<Receiver<String>>| {
            let left = self.timeout.saturating_sub(start.elapsed());
            stream
                .and_then(|stream| stream.recv_timeout(left).ok())
                .ok_or("the program ended, and something it started keeps its output open")
        };
        let errors = received(errors)?;
        if !status.success() {
            let last = errors
                .trim()
                .lines()
                .last()
                .unwrap_or("it printed no error");
            return Err(format!("the program failed ({status}): {last}"));
        }
        Ok(received(output)?)
    }
}

fn collect(stream: impl Read + Send + 'static) -> Receiver<String> {
    let (sender, receiver) = channel();
    thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = stream.take(MAX_OUTPUT).read_to_end(&mut bytes);
        // Nobody listens any more when the time is up.
        let _ = sender.send(String::from_utf8_lossy(&bytes).into_owned());
    });
    receiver
}

type SharedChild = Arc<Mutex<Box<dyn ChildWrapper>>>;

/// A program and everything it started: a process group on Unix, a job object on Windows.
struct Family(SharedChild);

/// The programs that run now, for [`Program::stop_all`].
static RUNNING: Mutex<Running> = Mutex::new(Running {
    stopped: false,
    children: Vec::new(),
});

struct Running {
    stopped: bool,
    children: Vec<SharedChild>,
}

impl Family {
    fn start(mut command: CommandWrap) -> std::io::Result<Self> {
        #[cfg(unix)]
        command.wrap(process_wrap::std::ProcessGroup::leader());
        #[cfg(windows)]
        command.wrap(process_wrap::std::JobObject);
        // Held while the program starts, so that `stop_all` cannot miss it.
        let mut running = lock(&RUNNING);
        if running.stopped {
            return Err(std::io::Error::other("the run was stopped"));
        }
        let child = Arc::new(Mutex::new(command.spawn()?));
        running.children.push(child.clone());
        Ok(Self(child))
    }

    fn child(&self) -> MutexGuard<'_, Box<dyn ChildWrapper>> {
        lock(&self.0)
    }

    /// Wait until the program itself ends. What it started may still run.
    fn wait(&self, timeout: Duration) -> Result<ExitStatus, String> {
        let start = Instant::now();
        loop {
            // The inner child is the program. The outer one would wait for the whole job on Windows.
            let status = self.child().inner_mut().try_wait();
            match status {
                Ok(Some(status)) => return Ok(status),
                Ok(None) if start.elapsed() < timeout => thread::sleep(Duration::from_millis(5)),
                Ok(None) => {
                    return Err(format!(
                        "no answer within {} seconds",
                        timeout.as_secs_f32()
                    ));
                }
                Err(error) => return Err(error.to_string()),
            }
        }
    }
}

impl Drop for Family {
    fn drop(&mut self) {
        lock(&RUNNING)
            .children
            .retain(|child| !Arc::ptr_eq(child, &self.0));
        let mut child = self.child();
        // An error means that nothing is left to stop.
        let _ = child.start_kill();
        let _ = child.inner_mut().wait();
    }
}

/// A panic elsewhere must not keep programs from being stopped.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Signer for Program {
    fn name(&self) -> String {
        self.command.join(" ")
    }

    fn answer(&mut self, request: &Request) -> Result<Answer, BadAnswer> {
        let json = serde_json::to_string(request).map_err(|error| BadAnswer(error.to_string()))?;
        let text = self.talk(&json, &request.secret_key).map_err(BadAnswer)?;
        Answer::parse(&text, request.entries.len())
    }
}
