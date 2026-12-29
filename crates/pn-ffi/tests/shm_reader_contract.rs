//! Contract tests for the `PROT_READ` shared-memory viewport leaf in `pn_ffi::shm_reader`.
//!
//! A writer thread or a writer child process publishes `PackedViewportFrameV1`
//! snapshots. The reader maps the segment read-only and feeds
//! `pn_platform::PackedViewportReader`, which must reject torn writes.

#![cfg(any(target_os = "linux", target_os = "macos"))]
#![deny(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::thread;

use pn_ffi::SrxPackedViewportHeaderPod;
use pn_ffi::shm_reader::{
    MAX_SHM_NAME_BYTES, MAX_SHM_SEGMENT_BYTES, SHM_HEADER_BYTES, ShmMapError, ShmViewportReader,
    ShmViewportWriter, validate_shm_name,
};
use pn_platform::{
    MAX_SEQLOCK_RETRIES, MAX_VIEWPORT_PAYLOAD_BYTES, PACKED_VIEWPORT_MAGIC,
    PACKED_VIEWPORT_VERSION, ShmError, viewport_fnv1a64,
};

const CHILD_NAME_ENV: &str = "PN_SHM_CHILD_NAME";
const STAGE_PREFIX: &str = "PN_SHM_STAGE ";

static NAME_COUNTER: AtomicU32 = AtomicU32::new(0);

fn unique_name(tag: &str) -> String {
    let n = NAME_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("/pn-{}-{tag}{n}", std::process::id())
}

#[test]
fn name_validation_rejects_unsafe_shm_names() {
    assert!(validate_shm_name("/pn-ok_1.2").is_ok());
    for bad in [
        "",
        "/",
        "pn-no-slash",
        "/a/b",
        "/bad name",
        "/nul\0x",
        "/ünicode",
    ] {
        assert_eq!(
            validate_shm_name(bad).err(),
            Some(ShmMapError::InvalidName),
            "{bad:?}"
        );
    }
    let longest = format!("/{}", "a".repeat(MAX_SHM_NAME_BYTES - 1));
    assert!(validate_shm_name(&longest).is_ok());
    let too_long = format!("/{}", "a".repeat(MAX_SHM_NAME_BYTES));
    assert_eq!(
        validate_shm_name(&too_long).err(),
        Some(ShmMapError::InvalidName)
    );
}

#[test]
fn open_missing_segment_fails_closed_with_os_error() {
    let err = ShmViewportReader::open(&unique_name("miss")).err();
    assert!(matches!(err, Some(ShmMapError::Os { op: "shm_open", .. })));
}

#[test]
fn writer_rejects_zero_or_oversized_payload_capacity() {
    assert_eq!(
        ShmViewportWriter::create(&unique_name("cap"), 0).err(),
        Some(ShmMapError::SizeMismatch)
    );
    assert_eq!(
        ShmViewportWriter::create(&unique_name("cap"), MAX_VIEWPORT_PAYLOAD_BYTES + 1).err(),
        Some(ShmMapError::SizeMismatch)
    );
}

#[test]
fn reader_rejects_segments_outside_bounded_sizes() -> Result<(), ShmMapError> {
    let tiny = unique_name("tiny");
    let _w = ShmViewportWriter::create_segment_unchecked(&tiny, 0)?;
    assert_eq!(
        ShmViewportReader::open(&tiny).err(),
        Some(ShmMapError::SizeMismatch)
    );

    let huge = unique_name("huge");
    let _w = ShmViewportWriter::create_segment_unchecked(&huge, MAX_SHM_SEGMENT_BYTES + 1)?;
    assert_eq!(
        ShmViewportReader::open(&huge).err(),
        Some(ShmMapError::SizeMismatch)
    );
    Ok(())
}

#[test]
fn reads_published_frame_through_read_only_mapping() -> Result<(), ShmMapError> {
    let name = unique_name("rd");
    let mut writer = ShmViewportWriter::create(&name, 256)?;
    let mut reader = ShmViewportReader::open(&name)?;
    // macOS rounds shared-memory objects up to the page size.
    assert!(reader.payload_capacity() >= 256);
    assert_eq!(
        reader.segment_bytes(),
        SHM_HEADER_BYTES + reader.payload_capacity()
    );

    // An uninitialized segment (generation 0) never yields a frame.
    assert_eq!(
        reader.read_frame().err(),
        Some(ShmMapError::Read(ShmError::SeqlockExhausted {
            retries: MAX_SEQLOCK_RETRIES
        }))
    );

    let generation = writer.publish(80, 24, b"hello viewport")?;
    assert_eq!(generation, 2);
    let frame = reader.read_frame()?;
    assert_eq!(frame.generation, 2);
    assert_eq!((frame.cols, frame.rows), (80, 24));
    assert_eq!(frame.payload, b"hello viewport");
    assert_eq!(frame.fnv1a64, viewport_fnv1a64(80, 24, b"hello viewport"));

    assert_eq!(writer.publish(100, 30, b"next")?, 4);
    let frame = reader.read_frame()?;
    assert_eq!(
        (frame.generation, frame.payload.as_slice()),
        (4, &b"next"[..])
    );

    // Payload larger than the segment capacity is refused by the writer.
    assert_eq!(
        writer
            .publish(1, 1, &vec![0u8; reader.payload_capacity() + 1])
            .err(),
        Some(ShmMapError::SizeMismatch)
    );
    Ok(())
}

#[test]
fn stable_forged_oversized_payload_len_is_a_size_mismatch() -> Result<(), ShmMapError> {
    let name = unique_name("forge");
    let mut writer = ShmViewportWriter::create(&name, 64)?;
    let mut reader = ShmViewportReader::open(&name)?;
    writer.publish_raw_header(SrxPackedViewportHeaderPod {
        magic: PACKED_VIEWPORT_MAGIC,
        version: PACKED_VIEWPORT_VERSION,
        cols: 80,
        rows: 24,
        pad0: 0,
        pad1: 0,
        generation: 2,
        payload_len: u64::MAX,
        fnv1a64: 0,
    });
    assert_eq!(reader.read_frame().err(), Some(ShmMapError::SizeMismatch));
    Ok(())
}

#[test]
fn torn_write_in_progress_keeps_last_verified_frame() -> Result<(), ShmMapError> {
    let name = unique_name("torn");
    let mut writer = ShmViewportWriter::create(&name, 64)?;
    let mut reader = ShmViewportReader::open(&name)?;
    writer.publish(80, 24, &[1u8; 64])?;
    assert_eq!(reader.read_frame()?.generation, 2);

    writer.begin_torn_write(80, 24, &[2u8; 64], 32)?;
    assert_eq!(
        reader.read_frame().err(),
        Some(ShmMapError::Read(ShmError::SeqlockExhausted {
            retries: MAX_SEQLOCK_RETRIES
        }))
    );
    assert_eq!(reader.inner().dropped_stale_frames(), 1);
    let last = reader
        .inner()
        .last_good()
        .map(|f| (f.generation, f.payload[0]));
    assert_eq!(last, Some((2, 1)));
    Ok(())
}

#[test]
fn concurrent_writer_thread_never_yields_a_torn_frame() -> Result<(), ShmMapError> {
    let name = unique_name("race");
    let mut writer = ShmViewportWriter::create(&name, 4096)?;
    let mut reader = ShmViewportReader::open(&name)?;
    writer.publish(80, 24, &[0u8; 1024])?;

    let stop = Arc::new(AtomicBool::new(false));
    let stop_w = Arc::clone(&stop);
    let handle = thread::spawn(move || -> Result<u64, ShmMapError> {
        let mut k = 0u8;
        let mut published = 0u64;
        while !stop_w.load(Ordering::Relaxed) {
            k = k.wrapping_add(1);
            let len = 1024 + usize::from(k) * 8;
            writer.publish(80, 24, &vec![k; len])?;
            published += 1;
        }
        Ok(published)
    });

    let mut ok_reads = 0u32;
    let mut last_generation = 0u64;
    for _ in 0..20_000 {
        match reader.read_frame() {
            Ok(frame) => {
                let first = frame.payload.first().copied().unwrap_or(0);
                assert!(frame.payload.iter().all(|&b| b == first), "torn payload");
                assert_eq!(frame.payload.len(), 1024 + usize::from(first) * 8);
                assert!(frame.generation >= last_generation);
                last_generation = frame.generation;
                ok_reads += 1;
            }
            Err(ShmMapError::Read(ShmError::SeqlockExhausted { .. })) => {}
            Err(other) => panic!("unexpected read error under contention: {other:?}"),
        }
    }
    stop.store(true, Ordering::Relaxed);
    let published = handle.join().map_err(|_| ShmMapError::InvalidName)??;
    assert!(published > 0);
    assert!(ok_reads > 0);
    Ok(())
}

/// Child-process entry point. It runs only when the parent test sets `PN_SHM_CHILD_NAME`.
#[test]
fn child_writer_process_entry() -> Result<(), ShmMapError> {
    let Ok(name) = std::env::var(CHILD_NAME_ENV) else {
        return Ok(());
    };
    let mut writer = ShmViewportWriter::create(&name, 128)?;
    let stdin = std::io::stdin();
    let mut line = String::new();

    // `println!` is captured by libtest; direct `io::stdout()` writes reach the pipe.
    let mut out = std::io::stdout();
    writer.publish(80, 24, &[7u8; 128])?;
    let _ = writeln!(out, "{STAGE_PREFIX}good");
    let _ = out.flush();
    let _ = stdin.lock().read_line(&mut line);

    writer.begin_torn_write(80, 24, &[9u8; 128], 64)?;
    let _ = writeln!(out, "{STAGE_PREFIX}torn");
    let _ = out.flush();
    line.clear();
    let _ = stdin.lock().read_line(&mut line);
    Ok(())
}

fn wait_stage(lines: &mut impl Iterator<Item = std::io::Result<String>>, stage: &str) -> bool {
    lines
        .by_ref()
        .map_while(Result::ok)
        // libtest may print `test <name> ... ` on the same line before the marker.
        .any(|l| l.trim_end().ends_with(&format!("{STAGE_PREFIX}{stage}")))
}

#[test]
fn writer_child_process_torn_write_is_rejected_by_seqlock() -> Result<(), String> {
    let name = unique_name("proc");
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut child = Command::new(exe)
        .args([
            "--exact",
            "child_writer_process_entry",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(CHILD_NAME_ENV, &name)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let stdout = child.stdout.take().ok_or("child stdout")?;
    let mut stdin = child.stdin.take().ok_or("child stdin")?;
    let mut lines = BufReader::new(stdout).lines();

    assert!(wait_stage(&mut lines, "good"), "child never published");
    let mut reader = ShmViewportReader::open(&name).map_err(|e| e.to_string())?;
    let frame = reader.read_frame().map_err(|e| e.to_string())?;
    assert_eq!((frame.generation, frame.payload[0]), (2, 7));

    writeln!(stdin).map_err(|e| e.to_string())?;
    assert!(wait_stage(&mut lines, "torn"), "child never tore");
    assert_eq!(
        reader.read_frame().err(),
        Some(ShmMapError::Read(ShmError::SeqlockExhausted {
            retries: MAX_SEQLOCK_RETRIES
        }))
    );
    assert_eq!(
        reader
            .inner()
            .last_good()
            .map(|f| (f.generation, f.payload[0])),
        Some((2, 7))
    );

    writeln!(stdin).map_err(|e| e.to_string())?;
    drop(stdin);
    let status = child.wait().map_err(|e| e.to_string())?;
    assert!(status.success());

    // The writer process exited and unlinked the name; the read-only mapping stays valid.
    assert!(matches!(
        ShmViewportReader::open(&name).err(),
        Some(ShmMapError::Os { op: "shm_open", .. })
    ));
    assert_eq!(reader.inner().last_good().map(|f| f.generation), Some(2));
    assert!(reader.read_frame().is_err());
    Ok(())
}
