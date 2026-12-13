use super::*;

// `AUTH_TIMEOUT` is production behavior — how long `authorize` waits for
// the browser callback — but `authorize` is its only reader and the tests
// that drive `authorize_with_timeout` supply their own deadline, so a changed
// constant would clear the suite. Pin the documented five minutes.
#[test]
fn auth_timeout_is_the_documented_five_minutes() {
    assert_eq!(AUTH_TIMEOUT, Duration::from_secs(300));
}

// A missing opener is the most likely spawn failure on a minimal Linux
// box, and a bare "No such file or directory" does not say which command
// is missing. `spawn_opener` names the program in the error, so the
// `authorize` message ("could not open the sign-in page: ...") says what
// to install. The probe program cannot exist, so this fails without
// starting a process on every platform.
#[test]
fn spawn_opener_names_the_missing_program_in_its_error() {
    let error = spawn_opener("nostalgia-no-such-opener", &[]).unwrap_err();
    assert!(
        error.to_string().contains("nostalgia-no-such-opener"),
        "the error should name the program, got {error:?}"
    );
}

// The bootstrap page lives under the platform temp directory, whose name can
// carry cmd.exe syntax: a user profile named `a&b`, or a `%TEMP%` value
// containing `%`. Handing that path to `cmd /C start` would let the path run a
// second command (or expand an environment variable) instead of opening the
// page. The Windows invocation must therefore be a normal program with the
// path as one argument, never a command line a shell parses.
#[test]
fn the_windows_opener_passes_the_page_path_without_a_shell() {
    let path = r"C:\Users\a&b\AppData\Local\Temp\nostalgia-auth-1\page.html";
    let (program, argument) = windows_opener(path);
    assert_eq!(program, "explorer.exe");
    assert_eq!(argument, path);
    assert!(!program.eq_ignore_ascii_case("cmd"));
}

// The success path of `spawn_opener` is what every real sign-in takes, yet the
// tests above only reach its failure branch. It must run the program with the
// arguments exactly as given — the bootstrap path can contain spaces, so it
// must arrive as one argument, never split by a shell — and return Ok. A `sh`
// stand-in writes the arguments it received to a file, which the test polls
// for. (That it does not wait on the child is not observable here and no test
// covers it; `reap_in_background_reaps_the_child` only covers the reaping.)
#[cfg(unix)]
#[test]
fn spawn_opener_runs_the_program_with_each_argument_intact() {
    let dir = env::temp_dir().join(format!("nostalgia-opener-{}", random_nonce()));
    std::fs::create_dir(&dir).unwrap();
    let out = dir.join("args.txt");
    let out_arg = out.to_str().unwrap();

    spawn_opener(
        "sh",
        &[
            "-c",
            "printf '%s|%s' \"$1\" \"$2\" > \"$0\"",
            out_arg,
            "a path with spaces.html",
            "second",
        ],
    )
    .expect("a runnable opener must spawn");

    let deadline = Instant::now() + Duration::from_secs(5);
    let written = loop {
        if let Ok(text) = std::fs::read_to_string(&out)
            && !text.is_empty()
        {
            break text;
        }
        assert!(
            Instant::now() < deadline,
            "the opener never wrote its arguments"
        );
        thread::sleep(Duration::from_millis(10));
    };
    std::fs::remove_dir_all(&dir).unwrap();

    assert_eq!(written, "a path with spaces.html|second");
}
