//! Contract tests for `pn-seam` (`StranglerSeam`, retained arenas, `AtlasSlab`, and `SeamHost`).

use pn_sbc::{C8Palette, PaneId, PixelColor, PlaneCaps, RiskTier, SbcFramebuffer, WorkspaceKind};
use pn_seam::{
    AtlasSlab, DrainError, FrameArena, IntentQueue, MAX_INTENT_QUEUE, PaneEpochArena, SeamError,
    SeamHost, UiIntent,
};

#[test]
fn intent_queue_blocks_reentrant_drain_and_enforces_cap() -> Result<(), SeamError> {
    let mut queue = IntentQueue::new();
    for _ in 0..MAX_INTENT_QUEUE {
        queue.push(UiIntent::FocusPane(PaneId::Editor))?;
    }
    assert_eq!(queue.len(), MAX_INTENT_QUEUE);
    assert_eq!(
        queue.push(UiIntent::FocusPane(PaneId::Terminal)),
        Err(SeamError::QueueFull)
    );

    let drained = queue.drain_with(|intent| {
        assert_eq!(intent, UiIntent::FocusPane(PaneId::Editor));
        Ok(())
    })?;
    assert_eq!(drained, MAX_INTENT_QUEUE);
    assert!(queue.is_empty());
    assert!(!queue.is_draining());

    // True recursive re-entrant drain call via shared reference.
    let q2 = IntentQueue::new();
    q2.push_shared(UiIntent::FocusPane(PaneId::Rail))?;
    let mut saw_recursive = false;
    let res = q2.drain_with_shared(|_| {
        saw_recursive = true;
        q2.drain_with_shared(|_| Ok(()))
            .map(|_| ())
            .map_err(|err| err.cause)
    });
    assert!(saw_recursive);
    assert_eq!(
        res,
        Err(DrainError {
            failed_index: 0,
            intent: Some(UiIntent::FocusPane(PaneId::Rail)),
            cause: SeamError::ReentrantDrain,
            remaining: 0,
        })
    );
    assert!(!q2.is_draining());

    // DrainError preserves failed_index, intent, cause, and remaining count.
    let mut q3 = IntentQueue::new();
    q3.push(UiIntent::FocusPane(PaneId::Rail))?;
    q3.push(UiIntent::FocusPane(PaneId::Editor))?;
    q3.push(UiIntent::FocusPane(PaneId::Diff))?;
    let err = q3.drain_with(|intent| {
        if intent == UiIntent::FocusPane(PaneId::Editor) {
            Err(SeamError::OutOfMemory)
        } else {
            Ok(())
        }
    });
    assert_eq!(
        err,
        Err(DrainError {
            failed_index: 1,
            intent: Some(UiIntent::FocusPane(PaneId::Editor)),
            cause: SeamError::OutOfMemory,
            remaining: 1,
        })
    );
    assert_eq!(q3.len(), 1);
    assert!(!q3.is_draining());

    // Verify FrameArena bounds and reset.
    let mut frame = FrameArena::new(8);
    assert_eq!(frame.capacity(), 8);
    let view = frame.alloc_bytes(&[1, 2, 3, 4])?;
    assert_eq!(view, &[1, 2, 3, 4]);
    assert_eq!(frame.used(), 4);
    assert_eq!(
        frame.alloc_bytes(&[5, 6, 7, 8, 9]),
        Err(SeamError::OutOfMemory)
    );
    frame.reset();
    assert_eq!(frame.used(), 0);
    Ok(())
}

#[test]
fn pane_epoch_arena_50_morphs_zero_leaked_observers() {
    let mut arena = PaneEpochArena::new(WorkspaceKind::ThreadFirst);
    let mut mode = WorkspaceKind::ThreadFirst;
    let mut total_registered = 0u64;

    for _ in 0..50 {
        let h_rail = arena.register_observer(PaneId::Rail);
        let h_editor = arena.register_observer(PaneId::Editor);
        let h_diff = arena.register_observer(PaneId::Diff);
        let h_term = arena.register_observer(PaneId::Terminal);
        total_registered += 4;
        assert!(arena.is_live(h_rail));
        assert!(arena.is_live(h_editor));
        assert!(arena.is_live(h_diff));
        assert!(arena.is_live(h_term));
        assert_eq!(arena.active_observer_count(), 4);

        mode = if mode == WorkspaceKind::ThreadFirst {
            WorkspaceKind::IdeFull
        } else {
            WorkspaceKind::ThreadFirst
        };
        let reclaimed = arena.morph_workspace(mode);
        assert_eq!(reclaimed, 4);
        assert_eq!(arena.active_observer_count(), 0);
        assert!(!arena.is_live(h_rail));
        assert!(!arena.is_live(h_editor));
        assert!(!arena.is_live(h_diff));
        assert!(!arena.is_live(h_term));
    }
    assert_eq!(arena.total_reclaimed(), total_registered);
    assert_eq!(arena.active_observer_count(), 0);
}

#[test]
fn atlas_slab_10000_frames_bounded_lru_no_leak() -> Result<(), SeamError> {
    assert!(matches!(
        AtlasSlab::new(0),
        Err(SeamError::AtlasCapacityZero)
    ));
    let mut atlas = AtlasSlab::new(16)?;
    let script_pool = [
        'A', 'B', 'C', '─', '│', '┌', '┘', '┼', '█', '▓', 'α', 'β', 'Ω', 'अ', 'श', '漢', '字', '0',
        '1', 'Z',
    ];
    for i in 0..10_000usize {
        let ch = script_pool[i % script_pool.len()];
        let dpi = if i % 3 == 0 { 1 } else { 2 };
        let bmp = atlas.get_or_rasterize(ch, dpi);
        assert!(bmp.iter().any(|&row| row != 0));
        assert!(atlas.stats().len <= 16);
    }
    let stats = atlas.stats();
    assert_eq!(stats.capacity, 16);
    assert_eq!(stats.len, 16);
    assert_eq!(stats.hits + stats.misses, 10_000);
    assert!(stats.evictions > 0);
    Ok(())
}

#[test]
fn seam_host_w2_keystroke_isolation_ime_preedit_and_zero_hz_idle() -> Result<(), SeamError> {
    let mut palette = C8Palette::new(0xFF0A_0B0Eu32);
    for idx in 1..32u32 {
        let _ = palette.push(0xFF00_0000 | (idx * 7) << 16 | (idx * 5) << 8 | (idx * 3));
    }
    let fg = PixelColor::Indexed(15);
    let bg = PixelColor::Indexed(0);
    let mut fb = SbcFramebuffer::new(800, 240, PlaneCaps::new(true, true))?;
    let mut host = SeamHost::new(
        800,
        240,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
        fg,
        bg,
        64,
        32,
    )?;

    // Register observers and run 2 initial sync frames.
    let _obs = host.epoch_arena_mut().register_observer(PaneId::Rail);
    for _ in 0..2 {
        let rep = host.step_frame(&mut fb, &palette)?;
        assert_eq!(rep.frame_arena_used_after_reset, 0);
        assert_eq!(rep.idle_timers, 0);
    }

    // IME preedit freezes buffer_rev until commit.
    let rev_before = host.guard().buffer_rev();
    host.begin_ime_preedit();
    assert!(host.guard().ime_preedit_active());
    host.enqueue(UiIntent::InsertChar {
        pane: PaneId::Editor,
        col: 0,
        row: 0,
        ch: 'p',
    })?;
    let pre_rep = host.step_frame(&mut fb, &palette)?;
    assert_eq!(pre_rep.buffer_rev, rev_before);
    assert_eq!(pre_rep.frame_stats.panes_repainted, 1);

    let committed = host.commit_ime_text(PaneId::Editor, 0, 0, "ok")?;
    assert!(committed > 0);
    assert!(!host.guard().ime_preedit_active());
    assert_eq!(host.guard().buffer_rev(), rev_before + 1);
    let _ = host.step_frame(&mut fb, &palette)?;
    // Flush one idle sync frame so both swapchain slots carry committed IME text.
    let _ = host.step_frame(&mut fb, &palette)?;

    // Dormant idle frame emits 0 repaints and 0 timers.
    let idle = host.step_frame(&mut fb, &palette)?;
    assert_eq!(idle.frame_stats.panes_repainted, 0);
    assert_eq!(idle.frame_stats.cells_repainted, 0);
    assert_eq!(idle.idle_timers, 0);
    assert!(host.guard().dormant_frames() >= 1);

    // 500 keystrokes into Editor repaint strictly 1 pane per frame.
    let mut prev_ch = ' ';
    for k in 0u32..500 {
        let ch = if prev_ch == 'x' { 'y' } else { 'x' };
        prev_ch = ch;
        host.enqueue(UiIntent::InsertChar {
            pane: PaneId::Editor,
            col: 1,
            row: 0,
            ch,
        })?;
        let rep = host.step_frame(&mut fb, &palette)?;
        assert_eq!(rep.intents_applied, 1);
        assert_eq!(rep.frame_stats.panes_repainted, 1, "frame {k}");
        assert_eq!(rep.frame_arena_used_after_reset, 0);
        assert_eq!(rep.idle_timers, 0);
        assert!(rep.atlas_len <= 32);
    }

    // Morph workspace reclaims observers with zero leaks.
    host.enqueue(UiIntent::MorphWorkspace(WorkspaceKind::ThreadFirst))?;
    let morph_rep = host.step_frame(&mut fb, &palette)?;
    assert_eq!(morph_rep.active_observers, 0);
    assert_eq!(host.epoch_arena().workspace(), WorkspaceKind::ThreadFirst);
    Ok(())
}
