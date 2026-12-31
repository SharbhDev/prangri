//! Live tests of the SBC kiosk on the `vkms` virtual DRM device, a real VT, and `uinput`.
//!
//! Each test is ignored by default, because it needs root, `modprobe vkms uinput`,
//! `chvt`, `kbd_mode`, `strace`, and the free terminals `tty7` and `tty8`.
//! `.github/workflows/ci-kms.yml` runs them on one thread.
//!
//! The tests read the kernel state from `debugfs` and `/proc`, not from the kiosk.
//! `vkms` is a software device, so no result is hardware evidence. No test writes
//! into `.srx/evidence/`, and no value is `Measured`.

#![cfg(target_os = "linux")]

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Output, Stdio};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread::sleep;
use std::time::{Duration, Instant};

use pn_ffi::sbc_evidence::ProcSample;
use pn_ffi::sbc_kiosk::{KioskFrame, KioskOptions, KioskScreen, KioskSurface, run_kiosk};
use pn_ffi::sbc_kms::{KmsDisplay, KmsError};
use pn_ffi::sbc_uinput::{FLOOD_KEY, FloodPlan, UinputDevice};
use pn_sbc::{
    C8Palette, KeyEvent, SbcFormat, SbcFormatPreference, SbcThemeId, build_theme_palette,
};

const KIOSK_VT: &str = "7";
const OTHER_VT: &str = "8";
const KIOSK_TTY: &str = "/dev/tty7";
const KIOSK_BINARY: &str = env!("CARGO_BIN_EXE_srx-sbc-kms");
const SUPERVISOR_BINARY: &str = env!("CARGO_BIN_EXE_srx-sbc-supervise");
/// Kernel task name of the kiosk. `vkms` reports it for each buffer of the kiosk.
const KIOSK_COMM: &str = "srx-sbc-kms";
const PANIC_INPUT_ENV: &str = "SRX_VKMS_PANIC_INPUT";
const PANIC_MESSAGE: &str = "vkms panic probe";
const TIMEOUT: Duration = Duration::from_secs(30);
/// Time for the kiosk to consume the last event before a sample.
const SETTLE: Duration = Duration::from_secs(1);

type TestResult = Result<(), String>;

/// Serialises the tests: they share one CRTC and the active VT.
static DEVICE: Mutex<()> = Mutex::new(());

fn text(path: impl AsRef<Path>) -> Result<String, String> {
    let path = path.as_ref();
    fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))
}

/// Polls `probe` until it returns a value.
fn wait_for<T>(
    what: &str,
    mut probe: impl FnMut() -> Result<Option<T>, String>,
) -> Result<T, String> {
    let start = Instant::now();
    loop {
        if let Some(value) = probe()? {
            return Ok(value);
        }
        if start.elapsed() > TIMEOUT {
            return Err(format!("timed out waiting for {what}"));
        }
        sleep(Duration::from_millis(20));
    }
}

fn wait_exit(child: &mut Child, what: &str) -> Result<ExitStatus, String> {
    wait_for(what, || {
        child.try_wait().map_err(|e| format!("wait {what}: {e}"))
    })
}

fn run(program: &str, args: &[&str]) -> Result<String, String> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot start {program}: {e}"))?;
    // A kiosk that does not acknowledge a VT switch makes `chvt` block.
    let status = wait_exit(&mut child, program)?;
    let mut out = String::new();
    if let Some(mut pipe) = child.stdout.take() {
        pipe.read_to_string(&mut out)
            .map_err(|e| format!("{program}: {e}"))?;
    }
    if !status.success() {
        return Err(format!("{program} {args:?} failed: {status}"));
    }
    Ok(out)
}

fn switch_vt(vt: &str) -> TestResult {
    run("chvt", &[vt])?;
    let want = format!("tty{vt}");
    wait_for(&format!("active VT {want}"), || {
        Ok((text("/sys/class/tty/tty0/active")?.trim() == want).then_some(()))
    })
}

fn keyboard_mode() -> Result<String, String> {
    run("kbd_mode", &["-C", KIOSK_TTY])
}

/// What the CRTC scans out, as `debugfs` reports it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Scanout {
    /// Framebuffer id of the primary plane. `0` is no framebuffer.
    fb: u32,
    /// Task name that allocated the framebuffer.
    owner: String,
    mode: String,
}

struct Card {
    node: PathBuf,
    debug: PathBuf,
}

impl Card {
    /// Finds the `vkms` card. A runner can also have its own display card.
    fn vkms() -> Result<Self, String> {
        for minor in 0..64 {
            let debug = PathBuf::from(format!("/sys/kernel/debug/dri/{minor}"));
            let is_vkms = text(debug.join("name")).is_ok_and(|n| n.starts_with("vkms"));
            let node = PathBuf::from(format!("/dev/dri/card{minor}"));
            if is_vkms && node.exists() {
                return Ok(Self { node, debug });
            }
        }
        Err("no vkms card: run `modprobe vkms` and mount debugfs".to_owned())
    }

    fn scanout(&self) -> Result<Scanout, String> {
        let state = text(self.debug.join("state"))?;
        let mut scanout = Scanout {
            fb: 0,
            owner: String::new(),
            mode: String::new(),
        };
        let mut primary = false;
        for line in state.lines() {
            if !line.starts_with(char::is_whitespace) {
                // `plane[34]: plane-0` is the first plane, which is the primary plane.
                primary = line.starts_with("plane[") && line.ends_with("plane-0");
            }
            let line = line.trim();
            if primary {
                if let Some(id) = line.strip_prefix("fb=") {
                    scanout.fb = id.parse().map_err(|e| format!("bad fb line: {e}"))?;
                } else if let Some(owner) = line.strip_prefix("allocated by = ") {
                    scanout.owner = owner.to_owned();
                }
            }
            if let Some(mode) = line.strip_prefix("mode: \"") {
                scanout.mode = mode.split('"').next().unwrap_or("").to_owned();
            }
        }
        Ok(scanout)
    }

    /// Returns the DRM master flag of the client `pid`. `None` is no client.
    fn master(&self, pid: u32) -> Result<Option<bool>, String> {
        let pid = pid.to_string();
        Ok(text(self.debug.join("clients"))?.lines().find_map(|line| {
            // command tgid dev master authenticated uid magic
            let fields: Vec<&str> = line.split_whitespace().collect();
            (fields.get(1) == Some(&pid.as_str())).then(|| fields.get(3) == Some(&"y"))
        }))
    }

    fn wait_master(&self, pid: u32, want: bool) -> TestResult {
        wait_for(&format!("DRM master={want}"), || {
            Ok((self.master(pid)? == Some(want)).then_some(()))
        })
    }

    /// Waits for the next framebuffer, which is one repaint on the CRTC.
    fn wait_repaint(&self, before: u32) -> Result<u32, String> {
        wait_for("a new framebuffer", || {
            let fb = self.scanout()?.fb;
            Ok((fb != before && fb != 0).then_some(fb))
        })
    }
}

/// A program that set a mode before the kiosk, and then released DRM master.
///
/// The kiosk must put this framebuffer and mode back. Only its own restore can do
/// that: when the kiosk closes, the kernel removes the kiosk framebuffers.
struct PriorOwner {
    _kms: KmsDisplay,
}

impl PriorOwner {
    fn take(card: &Card) -> Result<Self, String> {
        let err = |e| format!("prior owner: {e}");
        let mut kms =
            KmsDisplay::open_with_format(800, 600, Some(&card.node), Some(SbcFormat::Rgb565))
                .map_err(err)?;
        let stride = kms.width() * 2;
        let black = vec![0u8; (stride * kms.height()) as usize];
        kms.present_async(&black, stride, None).map_err(err)?;
        kms.drop_master().map_err(err)?;
        Ok(Self { _kms: kms })
    }
}

/// Exit counters that `srx-sbc-kms --run` prints.
#[derive(Debug)]
struct Stats {
    wakeups: u64,
    repaints: u64,
    modesets: u64,
    flips: u64,
    keys: u64,
}

fn json_u64(json: &str, key: &str) -> Result<u64, String> {
    let marker = format!("\"{key}\":");
    json.split_once(&marker)
        .map(|(_, rest)| rest.chars().take_while(char::is_ascii_digit).collect())
        .and_then(|digits: String| digits.parse().ok())
        .ok_or_else(|| format!("no integer '{key}' in {json}"))
}

/// A running child that dies with the test.
struct Proc(Option<Child>);

impl Proc {
    fn spawn(command: &mut Command) -> Result<Self, String> {
        command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map(|child| Self(Some(child)))
            .map_err(|e| format!("cannot start {command:?}: {e}"))
    }

    fn id(&self) -> u32 {
        self.0.as_ref().map_or(0, Child::id)
    }

    fn exited(&mut self) -> bool {
        self.0
            .as_mut()
            .is_some_and(|c| !matches!(c.try_wait(), Ok(None)))
    }

    fn output(mut self) -> Result<Output, String> {
        let mut child = self.0.take().ok_or("child already collected")?;
        if let Err(err) = wait_exit(&mut child, "child exit") {
            let _ = child.kill();
            let _ = child.wait();
            return Err(err);
        }
        child
            .wait_with_output()
            .map_err(|e| format!("cannot collect output: {e}"))
    }

    fn signal(&self, name: &str) -> TestResult {
        run("kill", &["-s", name, &self.id().to_string()]).map(|_| ())
    }

    /// Sends `signal` and requires a clean exit with the counters line.
    fn stop(self, signal: &str) -> Result<Stats, String> {
        self.signal(signal)?;
        let out = self.output()?;
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        if !out.status.success() {
            return Err(format!("SIG{signal}: {} {stderr}", out.status));
        }
        eprintln!("kiosk after SIG{signal}: {}", stdout.trim());
        Ok(Stats {
            wakeups: json_u64(&stdout, "wakeups")?,
            repaints: json_u64(&stdout, "repaints")?,
            modesets: json_u64(&stdout, "modesets")?,
            flips: json_u64(&stdout, "flips")?,
            keys: json_u64(&stdout, "keys")?,
        })
    }

    /// Waits until this process is DRM master and scans out its own buffer.
    fn wait_scanout(&mut self, card: &Card, owner: Option<&str>) -> Result<Scanout, String> {
        let pid = self.id();
        let found = wait_for("the kiosk on the CRTC", || {
            if self.exited() {
                return Ok(Some(None));
            }
            let scanout = card.scanout()?;
            let ours = owner.is_none_or(|name| scanout.owner == name);
            Ok((card.master(pid)? == Some(true) && ours).then_some(Some(scanout)))
        })?;
        match found {
            Some(scanout) => Ok(scanout),
            None => {
                let child = self.0.take().ok_or("child already collected")?;
                let out = child.wait_with_output().map_err(|e| e.to_string())?;
                Err(format!(
                    "kiosk exited early: {} {}",
                    out.status,
                    String::from_utf8_lossy(&out.stderr)
                ))
            }
        }
    }
}

impl Drop for Proc {
    fn drop(&mut self) {
        if let Some(child) = &mut self.0 {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

struct Rig {
    card: Card,
    keyboard: UinputDevice,
    input: PathBuf,
    _lock: MutexGuard<'static, ()>,
}

impl Rig {
    fn new() -> Result<Self, String> {
        let lock = DEVICE.lock().unwrap_or_else(PoisonError::into_inner);
        let card = Card::vkms()?;
        switch_vt(KIOSK_VT)?;
        let keyboard = UinputDevice::create().map_err(|e| e.to_string())?;
        let input = keyboard.event_node(5_000).map_err(|e| e.to_string())?;
        Ok(Self {
            card,
            keyboard,
            input,
            _lock: lock,
        })
    }

    /// Starts `srx-sbc-kms --run` and returns it with its settled start frame.
    ///
    /// The kiosk presents twice at start (the format proof, then the session
    /// modeset), so the frame is read after [`SETTLE`].
    fn kiosk(&self) -> Result<(Proc, Scanout), String> {
        let mut kiosk = Proc::spawn(
            Command::new(KIOSK_BINARY)
                .args(["--run", "--input"])
                .arg(&self.input)
                .env("SRX_DRM_DEVICE", &self.card.node)
                .env("SRX_VT_DEVICE", KIOSK_TTY),
        )?;
        kiosk.wait_scanout(&self.card, Some(KIOSK_COMM))?;
        sleep(SETTLE);
        let scanout = self.card.scanout()?;
        Ok((kiosk, scanout))
    }

    fn tap(&mut self) -> TestResult {
        self.keyboard.tap(FLOOD_KEY).map_err(|e| e.to_string())
    }
}

/// Asserts that `pid` sleeps for `window`: no context switch and no CPU tick.
fn assert_dormant(pid: u32, window: Duration) -> TestResult {
    let start = ProcSample::read(pid)?;
    sleep(window);
    let end = ProcSample::read(pid)?;
    assert_eq!(
        end.voluntary_switches_since(&start),
        0,
        "a periodic timer wakes the process"
    );
    assert_eq!(end.cpu_ticks_since(&start), 0, "a dormant process used CPU");
    Ok(())
}

/// #309: the kiosk has no timer, and it wakes for nothing while no event arrives.
#[test]
#[ignore = "needs root, vkms, uinput, and a VT; run by ci-kms.yml"]
fn dormant_kiosk_has_no_timer_and_never_wakes() -> TestResult {
    let rig = Rig::new()?;
    let (kiosk, _) = rig.kiosk()?;
    let proc_dir = format!("/proc/{}", kiosk.id());

    assert_eq!(text(format!("{proc_dir}/timers"))?, "", "POSIX timers");
    let mut descriptors = Vec::new();
    for entry in fs::read_dir(format!("{proc_dir}/fd")).map_err(|e| e.to_string())? {
        let link = fs::read_link(entry.map_err(|e| e.to_string())?.path());
        descriptors.push(link.map_err(|e| e.to_string())?.display().to_string());
    }
    assert!(
        !descriptors.iter().any(|d| d.contains("timerfd")),
        "{descriptors:?}"
    );
    let threads = fs::read_dir(format!("{proc_dir}/task")).map_err(|e| e.to_string())?;
    assert_eq!(threads.count(), 1, "a second thread could hold a timer");

    assert_dormant(kiosk.id(), Duration::from_secs(10))?;

    let stats = kiosk.stop("TERM")?;
    assert_eq!(stats.wakeups, 1, "only SIGTERM may end the poll");
    assert_eq!(
        (stats.repaints, stats.flips, stats.modesets, stats.keys),
        (0, 0, 1, 0)
    );
    Ok(())
}

/// #309: one key gives one repaint and one flip, and a flip alone repaints nothing.
#[test]
#[ignore = "needs root, vkms, uinput, and a VT; run by ci-kms.yml"]
fn kiosk_repaints_only_for_input_and_flip_complete() -> TestResult {
    const KEYS: u64 = 5;
    let mut rig = Rig::new()?;
    let (kiosk, first) = rig.kiosk()?;

    let mut fb = first.fb;
    for _ in 0..KEYS {
        rig.tap()?;
        fb = rig.card.wait_repaint(fb)?;
    }
    sleep(SETTLE);
    assert_dormant(kiosk.id(), Duration::from_secs(5))?;
    assert_eq!(rig.card.scanout()?.fb, fb, "a repaint without input");

    let stats = kiosk.stop("INT")?;
    assert_eq!(
        (stats.keys, stats.repaints, stats.flips, stats.modesets),
        (KEYS, KEYS, KEYS, 1)
    );
    Ok(())
}

/// #310: switch-away releases DRM master, and switch-back takes it and sets the mode.
#[test]
#[ignore = "needs root, vkms, uinput, and a VT; run by ci-kms.yml"]
fn vt_switch_releases_and_retakes_drm_master() -> TestResult {
    let mut rig = Rig::new()?;
    let (kiosk, first) = rig.kiosk()?;
    let pid = kiosk.id();
    let second = KmsDisplay::open(0, 0, Some(&rig.card.node));
    assert!(
        matches!(
            second,
            Err(KmsError::Drm {
                op: "set_master",
                ..
            })
        ),
        "a second client got DRM master while the kiosk owns the VT"
    );

    switch_vt(OTHER_VT)?;
    rig.card.wait_master(pid, false)?;
    rig.tap()?;
    rig.tap()?;
    sleep(SETTLE);
    assert_eq!(rig.card.scanout()?, first, "a repaint on another VT");

    // The program on the other VT takes the display, which needs a released master.
    let other = PriorOwner::take(&rig.card)?;
    let foreign = rig.card.scanout()?;
    assert_ne!(foreign.fb, first.fb);
    assert_eq!(foreign.mode, "800x600");

    switch_vt(KIOSK_VT)?;
    rig.card.wait_master(pid, true)?;
    let back = wait_for("the kiosk framebuffer after switch-back", || {
        let scanout = rig.card.scanout()?;
        Ok((scanout.owner == first.owner && scanout.mode == first.mode).then_some(scanout))
    })?;
    sleep(SETTLE);
    rig.tap()?;
    rig.card.wait_repaint(back.fb)?;
    sleep(SETTLE);

    let stats = kiosk.stop("TERM")?;
    assert_eq!(stats.modesets, 2, "start and switch-back");
    assert_eq!(
        (stats.keys, stats.repaints, stats.flips),
        (3, 1, 1),
        "keys from the other VT must not repaint"
    );
    drop(other);
    Ok(())
}

/// #309 and #310: both signals put back the CRTC and the keyboard mode.
#[test]
#[ignore = "needs root, vkms, uinput, and a VT; run by ci-kms.yml"]
fn sigterm_and_sigint_restore_the_prior_crtc_and_console() -> TestResult {
    let rig = Rig::new()?;
    for signal in ["TERM", "INT"] {
        let prior = PriorOwner::take(&rig.card)?;
        let before = rig.card.scanout()?;
        let keyboard_before = keyboard_mode()?;

        let (kiosk, during) = rig.kiosk()?;
        let pid = kiosk.id();
        assert_ne!(during.fb, before.fb);
        assert_ne!(during.mode, before.mode);
        assert_ne!(keyboard_mode()?, keyboard_before, "keyboard stays on");

        kiosk.stop(signal)?;
        assert_eq!(rig.card.scanout()?, before, "CRTC after SIG{signal}");
        assert_eq!(keyboard_mode()?, keyboard_before, "SIG{signal}");
        assert_eq!(rig.card.master(pid)?, None);
        drop(prior);
    }
    Ok(())
}

/// Control for the restore tests: without its exit path the CRTC is not restored.
#[test]
#[ignore = "needs root, vkms, uinput, and a VT; run by ci-kms.yml"]
fn sigkill_does_not_restore_the_crtc() -> TestResult {
    let rig = Rig::new()?;
    let prior = PriorOwner::take(&rig.card)?;
    let before = rig.card.scanout()?;
    let keyboard_before = keyboard_mode()?;

    let (kiosk, _) = rig.kiosk()?;
    kiosk.signal("KILL")?;
    assert!(!kiosk.output()?.status.success());
    assert_ne!(
        rig.card.scanout()?,
        before,
        "the restore assertion cannot fail, so it proves nothing"
    );
    // The dead kiosk left the VT in graphics mode with the keyboard off.
    run("kbd_mode", &["-f", "-u", "-C", KIOSK_TTY])?;
    assert_eq!(keyboard_mode()?, keyboard_before);
    drop(prior);
    Ok(())
}

/// #309 and #310: on both signals the exit path restores the CRTC, then drops master,
/// then restores the VT. The kiosk polls with no timeout.
#[test]
#[ignore = "needs root, vkms, uinput, and a VT; run by ci-kms.yml"]
fn exit_path_restores_then_drops_master_and_poll_has_no_timeout() -> TestResult {
    let mut rig = Rig::new()?;
    for signal in ["TERM", "INT"] {
        assert_exit_order(&mut rig, signal)?;
    }
    Ok(())
}

/// Traces one kiosk run that ends with `signal`.
fn assert_exit_order(rig: &mut Rig, signal: &str) -> TestResult {
    let (kiosk, first) = rig.kiosk()?;
    let log = std::env::temp_dir().join(format!("srx-vkms-strace-{}.log", std::process::id()));
    let status = format!("/proc/{}/status", kiosk.id());

    let tracer = Proc::spawn(
        Command::new("strace")
            .args(["-e", "trace=ioctl,?poll,?ppoll", "-o"])
            .arg(&log)
            .args(["-p", &kiosk.id().to_string()]),
    )?;
    wait_for("strace to attach", || {
        Ok((!text(&status)?.contains("TracerPid:\t0\n")).then_some(()))
    })?;
    rig.tap()?;
    rig.card.wait_repaint(first.fb)?;
    sleep(SETTLE);
    kiosk.stop(signal)?;
    tracer.output()?;
    let trace = text(&log)?;
    let _ = fs::remove_file(&log);
    eprintln!("strace of the kiosk, SIG{signal}:\n{trace}");

    // `poll(.., 3, -1)` on x86-64 and `ppoll(.., 3, NULL, ..)` on arm64.
    let blocking = trace.lines().any(|l| {
        (l.starts_with("poll(") && l.contains("], 3, -1)"))
            || (l.starts_with("ppoll(") && l.contains("], 3, NULL,"))
    });
    assert!(
        blocking,
        "SIG{signal}: no poll on three descriptors with no timeout"
    );

    let mut rest = trace.as_str();
    for step in [
        "DRM_IOCTL_MODE_PAGE_FLIP",
        "DRM_IOCTL_MODE_SETCRTC",
        "DRM_IOCTL_DROP_MASTER",
        "KDSKBMODE",
        "KDSETMODE",
        "VT_SETMODE",
    ] {
        let Some((_, after)) = rest.split_once(step) else {
            return Err(format!("SIG{signal}: '{step}' is missing or out of order"));
        };
        rest = after;
    }
    Ok(())
}

/// A screen that panics on the first key, for `panic_restores_the_prior_crtc_and_console`.
struct PanicScreen {
    bytes: Vec<u8>,
    stride_bytes: u32,
    palette: C8Palette,
}

impl KioskScreen for PanicScreen {
    fn on_keys(&mut self, _keys: &[KeyEvent]) -> Result<usize, String> {
        panic!("{PANIC_MESSAGE}");
    }

    fn frame(&mut self) -> Result<KioskFrame<'_>, String> {
        Ok(KioskFrame {
            bytes: &self.bytes,
            stride_bytes: self.stride_bytes,
            palette: &self.palette,
        })
    }
}

/// Child process of the panic test. It does nothing without its environment.
#[test]
#[ignore = "helper process of panic_restores_the_prior_crtc_and_console"]
fn panic_child() -> TestResult {
    let Some(input) = std::env::var_os(PANIC_INPUT_ENV) else {
        return Ok(());
    };
    let options = KioskOptions {
        name: "panic-probe",
        drm_device: Card::vkms()?.node,
        width: 0,
        height: 0,
        format: SbcFormatPreference::Rgb565,
        inputs: vec![PathBuf::from(input)],
        require_vt: true,
    };
    let stats = run_kiosk(&options, |surface: KioskSurface| {
        Ok(PanicScreen {
            bytes: vec![0; (surface.width * surface.height * 2) as usize],
            stride_bytes: surface.width * 2,
            palette: build_theme_palette(SbcThemeId::PrangriDark),
        })
    })
    .map_err(|e| e.to_string())?;
    Err(format!("the screen did not panic: {stats:?}"))
}

/// #310: a panic in the application puts back the CRTC and the keyboard mode.
#[test]
#[ignore = "needs root, vkms, uinput, and a VT; run by ci-kms.yml"]
fn panic_restores_the_prior_crtc_and_console() -> TestResult {
    let mut rig = Rig::new()?;
    let prior = PriorOwner::take(&rig.card)?;
    let before = rig.card.scanout()?;
    let keyboard_before = keyboard_mode()?;

    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut child = Proc::spawn(
        Command::new(exe)
            .args(["--ignored", "--exact", "panic_child", "--nocapture"])
            .env(PANIC_INPUT_ENV, &rig.input)
            .env("SRX_VT_DEVICE", KIOSK_TTY),
    )?;
    child.wait_scanout(&rig.card, None)?;
    // The probe takes the first connector mode, which is not the 800x600 prior mode.
    wait_for("the panic probe mode", || {
        Ok((rig.card.scanout()?.mode != before.mode).then_some(()))
    })?;
    sleep(SETTLE);
    rig.tap()?;
    let out = child.output()?;
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "{stderr}");
    assert!(stderr.contains(PANIC_MESSAGE), "{stderr}");

    assert_eq!(rig.card.scanout()?, before, "CRTC after a panic");
    assert_eq!(keyboard_mode()?, keyboard_before);
    drop(prior);
    Ok(())
}

/// #314: the injector reaches the kiosk through evdev at 30 Hz for the whole plan.
#[test]
#[ignore = "needs root, vkms, uinput, and a VT; run by ci-kms.yml"]
fn uinput_flood_reaches_the_kiosk_at_30_hz() -> TestResult {
    let mut rig = Rig::new()?;
    let (kiosk, _) = rig.kiosk()?;
    let plan = FloodPlan::new(30, 10).map_err(|e| e.to_string())?;

    let start = Instant::now();
    assert_eq!(rig.keyboard.flood(plan).map_err(|e| e.to_string())?, 300);
    assert!(start.elapsed() >= Duration::from_secs(10));
    sleep(SETTLE);

    let stats = kiosk.stop("TERM")?;
    assert_eq!(stats.keys, 300, "a tap was lost on the evdev path");
    assert_eq!(stats.repaints, stats.flips, "a flip did not complete");
    assert!((1..=300).contains(&stats.repaints));
    Ok(())
}

/// #312 and #314: the supervisor measures the kiosk from outside and prints a record.
///
/// The `G14` limits apply to a Raspberry Pi Zero 2 W, so `passed` is not asserted.
#[test]
#[ignore = "needs root, vkms, uinput, and a VT; run by ci-kms.yml"]
fn supervisor_prints_one_target_record() -> TestResult {
    const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";
    let lock = DEVICE.lock().unwrap_or_else(PoisonError::into_inner);
    let card = Card::vkms()?;
    switch_vt(KIOSK_VT)?;

    let out = Command::new(SUPERVISOR_BINARY)
        .args(["--commit", COMMIT])
        .env("SRX_DRM_DEVICE", &card.node)
        .env("SRX_VT_DEVICE", KIOSK_TTY)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("cannot start the supervisor: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    eprintln!("vkms record, not hardware evidence: {stdout}{stderr}");

    assert_eq!(stdout.lines().count(), 1, "one record: {stdout}{stderr}");
    let record = stdout.trim();
    let kernel = text("/proc/sys/kernel/osrelease")?;
    for part in [
        "{\"schema\":\"pn-measured-evidence/1\"",
        "\"gate_id\":\"G14-HW-PI-ZERO\"",
        "\"tag\":\"Target\"",
        "\"hardware\":{\"model\":\"",
        &format!("\"kernel\":\"{}\"", kernel.trim()),
        &format!("\"commit\":\"{COMMIT}\""),
        "srx-sbc-kms --run --input /dev/input/event",
        "\"flood_source\":\"uinput\"",
    ] {
        assert!(record.contains(part), "missing {part}: {record}");
    }
    assert!(!record.contains("\"model\":\"\""), "{record}");
    assert!(json_u64(record, "idle_secs")? >= 60);
    assert!(json_u64(record, "idle_rss_bytes")? > 0);
    assert_eq!(json_u64(record, "idle_voluntary_ctxt_switches")?, 0);
    assert_eq!(json_u64(record, "dormant_cpu_millipct")?, 0);
    assert_eq!(json_u64(record, "flood_hz")?, 30);
    assert_eq!(json_u64(record, "flood_secs")?, 10);
    assert!(json_u64(record, "flood_cpu_millipct")? > 0, "{record}");
    assert_eq!(
        out.status.success(),
        record.contains("\"passed\":true"),
        "exit status and verdict differ"
    );
    drop(lock);
    Ok(())
}
