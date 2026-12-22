//! Booster Command Palette (`Ctrl+K`) engine.
//!
//! Architecture:
//! - `dsl`: Zero-LLM compiled metadata predicate DSL
//! - `scanner`: Bounded-thread `ignore` + 3-stage `xxhash-rust` (XXH3) duplicate & cache scanner
//! - `organize`: Conflict-checked extension/date/regex batch rename preview & undo engine
//! - `CancelToken`: Lock-free generation + atomic cancellation flag so typing aborts stale scans immediately

pub mod dsl;
pub mod organize;
pub mod scanner;

use crossbeam_channel::{bounded, Receiver, Sender};
use dsl::{compile_query, format_bytes, quick_commands, BoosterMode};
use organize::{
    apply_organize_plan, build_organize_plan, plan_to_rows, undo_organize_plan, OrganizePlanItem,
    OrganizeRule,
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

/// Lock-free cancellation token combining a monotonic generation counter with a per-scan flag.
///
/// Checking `is_cancelled()` is a single relaxed atomic load (~1 ns) on hot walker/hasher loops.
#[derive(Clone)]
pub struct CancelToken {
    active_gen: Arc<AtomicU64>,
    my_gen: u64,
    cancelled: Arc<AtomicBool>,
}

impl CancelToken {
    #[inline]
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Relaxed)
            || self.active_gen.load(Ordering::Relaxed) != self.my_gen
    }

    #[inline]
    pub fn is_current(&self) -> bool {
        !self.cancelled.load(Ordering::Acquire)
            && self.active_gen.load(Ordering::Acquire) == self.my_gen
    }

    #[inline]
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }

    #[inline]
    pub fn generation(&self) -> u64 {
        self.my_gen
    }
}

#[derive(Debug, Clone)]
pub struct BoosterRow {
    pub kind: String,
    pub badge: String,
    pub title: String,
    pub subtitle: String,
    pub path: String,
    pub target_path: String,
    pub size_text: String,
    pub action_id: String,
    pub group_label: String,
    pub size_bytes: i64,
    pub is_conflict: bool,
}

#[derive(Debug, Clone)]
pub struct BoosterSnapshot {
    pub generation: u64,
    pub mode: String,
    pub query_summary: String,
    pub status_text: String,
    pub elapsed_ms: u64,
    pub rows: Vec<BoosterRow>,
    pub has_applyable_plan: bool,
    pub plan_count: usize,
    pub plan_conflicts: usize,
}

struct BoosterJob {
    root: PathBuf,
    raw_query: String,
    explicit_mode: String,
    regex_pattern: String,
    regex_replacement: String,
    token: CancelToken,
}

/// Manages a single bounded background dispatcher thread for Booster scans.
///
/// Old queued jobs are dropped whenever a newer keystroke arrives, and running scans
/// abort via `CancelToken` before touching the UI-facing snapshot.
pub struct BoosterEngine {
    tx: Sender<BoosterJob>,
    active_gen: Arc<AtomicU64>,
    active_token: Mutex<Option<CancelToken>>,
    scanning: Arc<AtomicBool>,
    latest_snapshot: Arc<Mutex<Option<BoosterSnapshot>>>,
    last_plan: Arc<Mutex<Vec<OrganizePlanItem>>>,
    last_undo: Mutex<Vec<(PathBuf, PathBuf)>>,
}

impl BoosterEngine {
    pub fn new() -> Self {
        let (tx, rx): (Sender<BoosterJob>, Receiver<BoosterJob>) = bounded(4);
        let active_gen = Arc::new(AtomicU64::new(0));
        let scanning = Arc::new(AtomicBool::new(false));
        let latest_snapshot = Arc::new(Mutex::new(None));
        let last_plan = Arc::new(Mutex::new(Vec::new()));

        let scanning_bg = scanning.clone();
        let snap_bg = latest_snapshot.clone();
        let plan_bg = last_plan.clone();

        thread::Builder::new()
            .name("kaal-booster".to_string())
            .spawn(move || {
                while let Ok(mut job) = rx.recv() {
                    // Coalesce any newer queued jobs immediately
                    while let Ok(newer) = rx.try_recv() {
                        job.token.cancel();
                        job = newer;
                    }
                    if job.token.is_cancelled() {
                        if !job.token.is_current() {
                            continue;
                        }
                    }

                    let t0 = Instant::now();
                    let snapshot = execute_job(&job, &plan_bg, t0);

                    if job.token.is_current() {
                        if let Ok(mut guard) = snap_bg.lock() {
                            *guard = Some(snapshot);
                        }
                        scanning_bg.store(false, Ordering::Release);
                    }
                }
            })
            .expect("failed to spawn booster worker thread");

        Self {
            tx,
            active_gen,
            active_token: Mutex::new(None),
            scanning,
            latest_snapshot,
            last_plan,
            last_undo: Mutex::new(Vec::new()),
        }
    }

    /// Cancels any in-flight scan immediately and schedules the new query.
    pub fn submit_query(
        &self,
        root: PathBuf,
        raw_query: String,
        explicit_mode: String,
        regex_pattern: String,
        regex_replacement: String,
    ) -> u64 {
        let next_gen = self.active_gen.fetch_add(1, Ordering::AcqRel) + 1;
        let new_token = CancelToken {
            active_gen: self.active_gen.clone(),
            my_gen: next_gen,
            cancelled: Arc::new(AtomicBool::new(false)),
        };

        if let Ok(mut guard) = self.active_token.lock() {
            if let Some(prev) = guard.replace(new_token.clone()) {
                prev.cancel();
            }
        }

        self.scanning.store(true, Ordering::Release);
        let job = BoosterJob {
            root,
            raw_query,
            explicit_mode,
            regex_pattern,
            regex_replacement,
            token: new_token,
        };

        // Never block the Qt UI thread even if a scan is winding down
        if let Err(crossbeam_channel::TrySendError::Full(j)) = self.tx.try_send(job) {
            let _ = self.tx.send(j);
        }
        next_gen
    }

    pub fn cancel(&self) {
        self.active_gen.fetch_add(1, Ordering::AcqRel);
        if let Ok(mut guard) = self.active_token.lock() {
            if let Some(prev) = guard.take() {
                prev.cancel();
            }
        }
        self.scanning.store(false, Ordering::Release);
    }

    pub fn is_scanning(&self) -> bool {
        self.scanning.load(Ordering::Acquire)
    }

    /// Takes the latest snapshot only if it matches the active generation.
    pub fn take_ready_snapshot(&self) -> Option<BoosterSnapshot> {
        let current = self.active_gen.load(Ordering::Acquire);
        let mut guard = self.latest_snapshot.lock().ok()?;
        let snap = guard.take()?;
        if snap.generation == current {
            Some(snap)
        } else {
            None
        }
    }

    pub fn apply_last_plan(&self) -> String {
        let plan = match self.last_plan.lock() {
            Ok(mut guard) => std::mem::take(&mut *guard),
            Err(_) => return "Internal lock error".to_string(),
        };
        if plan.is_empty() {
            return "No organize/rename plan to apply".to_string();
        }
        let (applied, _skipped, undo_pairs, msg) = apply_organize_plan(&plan);
        if applied > 0 {
            if let Ok(mut u) = self.last_undo.lock() {
                *u = undo_pairs;
            }
        }
        msg
    }

    pub fn undo_last_plan(&self) -> String {
        let pairs = match self.last_undo.lock() {
            Ok(mut guard) => std::mem::take(&mut *guard),
            Err(_) => return "Internal lock error".to_string(),
        };
        if pairs.is_empty() {
            return "Nothing to undo".to_string();
        }
        let (_restored, msg) = undo_organize_plan(&pairs);
        msg
    }

    pub fn can_undo(&self) -> bool {
        self.last_undo
            .lock()
            .map(|u| !u.is_empty())
            .unwrap_or(false)
    }
}

impl Default for BoosterEngine {
    fn default() -> Self {
        Self::new()
    }
}

fn execute_job(
    job: &BoosterJob,
    plan_store: &Arc<Mutex<Vec<OrganizePlanItem>>>,
    t0: Instant,
) -> BoosterSnapshot {
    let compiled = compile_query(&job.raw_query, &job.explicit_mode);

    let mut has_applyable_plan = false;
    let mut plan_count = 0usize;
    let mut plan_conflicts = 0usize;

    let (rows, status_text) = match compiled.mode {
        BoosterMode::Commands => {
            if let Ok(mut p) = plan_store.lock() {
                p.clear();
            }
            let cmds = quick_commands(&job.raw_query);
            let count = cmds.len();
            let rows = cmds
                .into_iter()
                .map(|c| BoosterRow {
                    kind: "command".to_string(),
                    badge: c.badge.to_string(),
                    title: c.title.to_string(),
                    subtitle: c.subtitle.to_string(),
                    path: String::new(),
                    target_path: String::new(),
                    size_text: c.shortcut.to_string(),
                    action_id: c.id.to_string(),
                    group_label: "command".to_string(),
                    size_bytes: 0,
                    is_conflict: false,
                })
                .collect();
            (rows, format!("{} quick command(s)", count))
        }
        BoosterMode::Search => {
            if let Ok(mut p) = plan_store.lock() {
                p.clear();
            }
            if job.raw_query.trim().is_empty() {
                // Show helpful quick commands on empty search box instead of scanning disk needlessly
                let cmds = quick_commands("");
                let rows = cmds
                    .into_iter()
                    .map(|c| BoosterRow {
                        kind: "command".to_string(),
                        badge: c.badge.to_string(),
                        title: c.title.to_string(),
                        subtitle: c.subtitle.to_string(),
                        path: String::new(),
                        target_path: String::new(),
                        size_text: c.shortcut.to_string(),
                        action_id: c.id.to_string(),
                        group_label: "command".to_string(),
                        size_bytes: 0,
                        is_conflict: false,
                    })
                    .collect();
                (
                    rows,
                    "Ready — type a DSL query or pick a Booster action".to_string(),
                )
            } else {
                let rows = scanner::scan_smart_search(&job.root, &compiled, &job.token);
                let msg = format!(
                    "{} match(es) • {} ms",
                    rows.len(),
                    t0.elapsed().as_millis()
                );
                (rows, msg)
            }
        }
        BoosterMode::Duplicates => {
            if let Ok(mut p) = plan_store.lock() {
                p.clear();
            }
            let (rows, wasted, groups) = scanner::scan_duplicates(&job.root, &compiled, &job.token);
            let msg = format!(
                "{} duplicate group(s) • {} reclaimable • {} ms",
                groups,
                format_bytes(wasted),
                t0.elapsed().as_millis()
            );
            (rows, msg)
        }
        BoosterMode::Caches => {
            if let Ok(mut p) = plan_store.lock() {
                p.clear();
            }
            let (rows, total) = scanner::scan_caches(&job.root, &job.token);
            let msg = format!(
                "{} cache/build folder(s) • {} total • {} ms",
                rows.len(),
                format_bytes(total),
                t0.elapsed().as_millis()
            );
            (rows, msg)
        }
        BoosterMode::OrganizeExt | BoosterMode::OrganizeDate | BoosterMode::OrganizeRegex => {
            let rule = match compiled.mode {
                BoosterMode::OrganizeExt => OrganizeRule::ByExtension,
                BoosterMode::OrganizeDate => OrganizeRule::ByDate,
                _ => OrganizeRule::Regex {
                    pattern: job.regex_pattern.clone(),
                    replacement: job.regex_replacement.clone(),
                },
            };
            match build_organize_plan(&job.root, &rule) {
                Ok(plan) => {
                    plan_count = plan.iter().filter(|p| !p.conflict).count();
                    plan_conflicts = plan.iter().filter(|p| p.conflict).count();
                    has_applyable_plan = plan_count > 0;
                    let rows = plan_to_rows(&plan);
                    if let Ok(mut p) = plan_store.lock() {
                        *p = plan;
                    }
                    let msg = format!(
                        "{} safe move(s), {} conflict(s) • {} ms",
                        plan_count,
                        plan_conflicts,
                        t0.elapsed().as_millis()
                    );
                    (rows, msg)
                }
                Err(e) => {
                    if let Ok(mut p) = plan_store.lock() {
                        p.clear();
                    }
                    (Vec::new(), e)
                }
            }
        }
    };

    BoosterSnapshot {
        generation: job.token.generation(),
        mode: compiled.mode.as_str().to_string(),
        query_summary: compiled.summary,
        status_text,
        elapsed_ms: t0.elapsed().as_millis() as u64,
        rows,
        has_applyable_plan,
        plan_count,
        plan_conflicts,
    }
}
