// *******************************************************************************
// Copyright (c) 2026 Contributors to the Eclipse Foundation
//
// See the NOTICE file(s) distributed with this work for additional
// information regarding copyright ownership.
//
// This program and the accompanying materials are made available under the
// terms of the Apache License Version 2.0 which is available at
// <https://www.apache.org/licenses/LICENSE-2.0>
//
// SPDX-License-Identifier: Apache-2.0
// *******************************************************************************

//! Tests of the public runtime API (`kyron::spawn*`, `kyron::safety::*`) on a real runtime:
//! async workers, dedicated workers and the safety worker, with boxed and reusable futures.

use crate::common::types::{box_future, UniqueWorkerId};
use crate::futures::reusable_box_future::ReusableBoxFuturePool;
use crate::futures::sleep::sleep;
use crate::futures::yield_now::yield_now;
use crate::runtime::{Runtime, RuntimeBuilder};
use crate::safety;
use crate::scheduler::context::{ctx_get_worker_id, ctx_is_with_safety};
use crate::scheduler::execution_engine::ExecutionEngineBuilder;
use crate::scheduler::workers::worker_types::WorkerType;
use crate::scheduler::workers::ThreadParameters;
use core::time::Duration;

const DEDICATED: &str = "dedicated";

fn dedicated() -> UniqueWorkerId {
    DEDICATED.into()
}

fn runtime(with_safety: bool) -> Runtime {
    let mut engine = ExecutionEngineBuilder::new()
        .task_queue_size(16)
        .workers(2)
        .with_dedicated_worker(dedicated(), ThreadParameters::default());
    if with_safety {
        engine = engine
            .enable_safety_worker(ThreadParameters::default())
            .safety_worker_task_queue_size(16);
    }
    let (builder, _) = RuntimeBuilder::new().with_engine(engine);
    builder.build().expect("runtime builds")
}

// Runs on the worker that executes it and reports the worker type after a yield and a sleep,
// so the task is re-queued and woken by the timer on the same kind of worker.
async fn worker_type_after_wake(value: u32) -> (u32, WorkerType, WorkerType) {
    let before = ctx_get_worker_id().typ();
    yield_now().await;
    sleep(Duration::from_millis(2)).await;
    (value, before, ctx_get_worker_id().typ())
}

#[test]
fn spawn_variants_run_on_async_workers() {
    let mut rt = runtime(false);
    rt.block_on(async {
        let spawned = crate::spawn(worker_type_after_wake(1)).await.unwrap();
        let boxed = crate::spawn_from_boxed(box_future(worker_type_after_wake(2)))
            .await
            .unwrap();
        let mut pool = ReusableBoxFuturePool::for_value(2, worker_type_after_wake(0));
        let reusable = crate::spawn_from_reusable(pool.next(worker_type_after_wake(3)).unwrap())
            .await
            .unwrap();

        for (expected, (value, before, after)) in [(1, spawned), (2, boxed), (3, reusable)] {
            assert_eq!(value, expected);
            assert!(before == WorkerType::Async && after == WorkerType::Async);
        }
    });
}

#[test]
fn spawn_variants_run_on_the_dedicated_worker() {
    let mut rt = runtime(false);
    rt.block_on(async {
        let spawned = crate::spawn_on_dedicated(worker_type_after_wake(1), dedicated())
            .await
            .unwrap();
        let boxed = crate::spawn_from_boxed_on_dedicated(box_future(worker_type_after_wake(2)), dedicated())
            .await
            .unwrap();
        let mut pool = ReusableBoxFuturePool::for_value(2, worker_type_after_wake(0));
        let reusable =
            crate::spawn_from_reusable_on_dedicated(pool.next(worker_type_after_wake(3)).unwrap(), dedicated())
                .await
                .unwrap();

        for (expected, (value, before, after)) in [(1, spawned), (2, boxed), (3, reusable)] {
            assert_eq!(value, expected);
            assert!(before == WorkerType::Dedicated && after == WorkerType::Dedicated);
        }
    });
}

#[test]
fn spawn_from_dedicated_worker_runs_on_async_workers() {
    let mut rt = runtime(false);
    rt.block_on(async {
        let nested = crate::spawn_on_dedicated(
            async { crate::spawn(worker_type_after_wake(7)).await.unwrap() },
            dedicated(),
        )
        .await
        .unwrap();
        assert_eq!(nested, (7, WorkerType::Async, WorkerType::Async));
    });
}

async fn safety_result(ok: bool) -> Result<u32, String> {
    yield_now().await;
    if ok {
        Ok(1)
    } else {
        Err("failed".to_string())
    }
}

// Spawns `variant` of the safety API from its own parent task and returns what the safety task
// returned. A parent whose safety task fails is resumed on the safety worker, so each call gets a
// fresh parent on the async workers.
async fn spawn_safety_variant(variant: usize, ok: bool) -> Result<u32, String> {
    crate::spawn(async move {
        let handle = match variant {
            0 => safety::spawn(safety_result(ok)),
            1 => safety::spawn_from_boxed(box_future(safety_result(ok))),
            2 => {
                let mut pool = ReusableBoxFuturePool::for_value(1, safety_result(ok));
                safety::spawn_from_reusable(pool.next(safety_result(ok)).unwrap())
            },
            3 => safety::spawn_on_dedicated(safety_result(ok), dedicated()),
            4 => safety::spawn_from_boxed_on_dedicated(box_future(safety_result(ok)), dedicated()),
            _ => {
                let mut pool = ReusableBoxFuturePool::for_value(1, safety_result(ok));
                safety::spawn_from_reusable_on_dedicated(pool.next(safety_result(ok)).unwrap(), dedicated())
            },
        };
        handle.await.unwrap()
    })
    .await
    .unwrap()
}

#[test]
fn safety_spawn_variants_return_the_task_result() {
    let mut rt = runtime(true);
    rt.block_on(async {
        safety::ensure_safety_enabled();
        assert!(ctx_is_with_safety());

        for variant in 0..6 {
            assert_eq!(spawn_safety_variant(variant, true).await, Ok(1), "variant {variant}");
            assert_eq!(
                spawn_safety_variant(variant, false).await,
                Err("failed".to_string()),
                "variant {variant}"
            );
        }
    });
}

#[test]
fn safety_spawn_without_safety_worker_still_runs_the_task() {
    // Without a safety worker the safety API falls back to the plain spawn behaviour.
    let mut rt = runtime(false);
    rt.block_on(async {
        assert!(!ctx_is_with_safety());
        assert_eq!(
            safety::spawn(safety_result(false)).await.unwrap(),
            Err("failed".to_string())
        );
        assert_eq!(
            safety::spawn_on_dedicated(safety_result(true), dedicated())
                .await
                .unwrap(),
            Ok(1)
        );
    });
}

#[test]
fn sleeping_tasks_on_all_worker_types_wake_up() {
    let mut rt = runtime(true);
    rt.block_on(async {
        let mut handles = Vec::new();
        for i in 0..4u64 {
            handles.push(crate::spawn(async move {
                sleep(Duration::from_millis(1 + i)).await;
                i
            }));
        }
        let on_dedicated = crate::spawn_on_dedicated(
            async {
                sleep(Duration::from_millis(3)).await;
                10
            },
            dedicated(),
        );
        let mut sum = 0;
        for handle in handles {
            sum += handle.await.unwrap();
        }
        assert_eq!(sum, 6);
        assert_eq!(on_dedicated.await.unwrap(), 10);
    });
}

#[test]
#[should_panic(expected = "For now we don't allow runtime API to be called outside of runtime")]
fn spawn_from_boxed_outside_runtime_panics() {
    drop(crate::spawn_from_boxed(box_future(async {})));
}

#[test]
#[should_panic(expected = "For now we don't allow runtime API to be called outside of runtime")]
fn spawn_from_reusable_outside_runtime_panics() {
    let mut pool = ReusableBoxFuturePool::for_value(1, async {});
    drop(crate::spawn_from_reusable(pool.next(async {}).unwrap()));
}

#[test]
#[should_panic(expected = "For now we don't allow runtime API to be called outside of runtime")]
fn spawn_on_dedicated_outside_runtime_panics() {
    drop(crate::spawn_on_dedicated(async {}, dedicated()));
}

#[test]
#[should_panic(expected = "For now we don't allow runtime API to be called outside of runtime")]
fn spawn_from_reusable_on_dedicated_outside_runtime_panics() {
    let mut pool = ReusableBoxFuturePool::for_value(1, async {});
    drop(crate::spawn_from_reusable_on_dedicated(
        pool.next(async {}).unwrap(),
        dedicated(),
    ));
}

#[test]
#[should_panic(expected = "For now we don't allow runtime API to be called outside of runtime")]
fn ensure_safety_enabled_outside_runtime_panics() {
    safety::ensure_safety_enabled();
}

#[test]
#[should_panic(expected = "For now we don't allow runtime API to be called outside of runtime")]
fn safety_spawn_outside_runtime_panics() {
    drop(safety::spawn(async { Ok::<(), ()>(()) }));
}

#[test]
#[should_panic(expected = "For now we don't allow runtime API to be called outside of runtime")]
fn safety_spawn_from_reusable_outside_runtime_panics() {
    let mut pool = ReusableBoxFuturePool::for_value(1, async { Ok::<(), ()>(()) });
    drop(safety::spawn_from_reusable(
        pool.next(async { Ok::<(), ()>(()) }).unwrap(),
    ));
}

#[test]
#[should_panic(expected = "For now we don't allow runtime API to be called outside of runtime")]
fn safety_spawn_on_dedicated_outside_runtime_panics() {
    drop(safety::spawn_on_dedicated(async { Ok::<(), ()>(()) }, dedicated()));
}

#[test]
#[should_panic(expected = "For now we don't allow runtime API to be called outside of runtime")]
fn safety_spawn_from_reusable_on_dedicated_outside_runtime_panics() {
    let mut pool = ReusableBoxFuturePool::for_value(1, async { Ok::<(), ()>(()) });
    drop(safety::spawn_from_reusable_on_dedicated(
        pool.next(async { Ok::<(), ()>(()) }).unwrap(),
        dedicated(),
    ));
}

#[test]
fn spawn_from_reusable_on_a_dedicated_worker_runs_on_async_workers() {
    let mut rt = runtime(false);
    rt.block_on(async {
        let result = crate::spawn_on_dedicated(
            async {
                let mut pool = ReusableBoxFuturePool::for_value(1, worker_type_after_wake(0));
                crate::spawn_from_reusable(pool.next(worker_type_after_wake(4)).unwrap())
                    .await
                    .unwrap()
            },
            dedicated(),
        )
        .await
        .unwrap();
        assert_eq!(result, (4, WorkerType::Async, WorkerType::Async));
    });
}

#[test]
fn runtime_spawn_and_shutdown() {
    let (builder, engine_id) = RuntimeBuilder::default().with_engine(ExecutionEngineBuilder::default().workers(1));
    let mut rt = builder.build().expect("runtime builds");
    let handle = rt.spawn(async { 5 });
    let other = rt.spawn_in_engine(engine_id, async { 6 }).unwrap();
    let sum = handle.join() + other.join();
    assert_eq!(sum, 11);
    assert!(rt.spawn_in_engine(engine_id + 1, async {}).is_err());
    assert!(rt.block_on_engine(engine_id + 1, async {}).is_err());
    rt.shutdown();
}

// sched_getcpu is Linux only (not in QNX libc).
#[cfg(target_os = "linux")]
fn current_cpu() -> i32 {
    // SAFETY: sched_getcpu has no preconditions.
    unsafe { libc::sched_getcpu() }
}

// Linux only: the CPU check needs sched_getcpu, and priority 0 is valid for SCHED_OTHER on Linux.
#[cfg(target_os = "linux")]
#[test]
fn thread_parameters_apply_to_all_worker_types() {
    use crate::scheduler::SchedulerType;

    // SCHED_OTHER with priority 0 does not need privileges. Pinning to CPU 0 is observable.
    let params = || {
        ThreadParameters::new()
            .priority(0)
            .scheduler_type(SchedulerType::Other)
            .affinity(&[0])
            .stack_size(1024 * 1024)
    };
    let engine = ExecutionEngineBuilder::new()
        .workers(1)
        .thread_priority(0)
        .thread_scheduler(SchedulerType::Other)
        .thread_affinity(&[0])
        .thread_stack_size(1024 * 1024)
        .with_dedicated_worker(dedicated(), params())
        // Only the priority: the safety worker inherits both attributes (and a warning is logged).
        .enable_safety_worker(ThreadParameters::new().priority(0).affinity(&[0]));
    let (builder, _) = RuntimeBuilder::new().with_engine(engine);
    let mut rt = builder.build().expect("runtime builds");
    rt.block_on(async {
        assert_eq!(crate::spawn(async { current_cpu() }).await.unwrap(), 0);
        assert_eq!(
            crate::spawn_on_dedicated(async { current_cpu() }, dedicated())
                .await
                .unwrap(),
            0
        );
        // A failed safety task resumes its parent on the safety worker.
        let cpu = crate::spawn(async {
            drop(safety::spawn(safety_result(false)).await);
            current_cpu()
        })
        .await
        .unwrap();
        assert_eq!(cpu, 0);
    });
}

#[test]
#[should_panic(expected = "must be power of two")]
fn safety_worker_task_queue_size_must_be_a_power_of_two() {
    let _ = ExecutionEngineBuilder::new()
        .enable_safety_worker(ThreadParameters::default())
        .safety_worker_task_queue_size(12);
}

#[test]
#[should_panic(expected = "Enable safety worker prior to configuring its queue size.")]
fn safety_worker_task_queue_size_needs_the_safety_worker() {
    let _ = ExecutionEngineBuilder::new().safety_worker_task_queue_size(16);
}
