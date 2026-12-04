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
use kyron_foundation::prelude::*;
use kyron_foundation::{not_recoverable_error, prelude::CommonErrors};

use crate::{
    futures::{FutureInternalReturn, FutureState},
    TaskRef,
};
use ::core::{future::Future, marker::PhantomData};
use core::task::{Poll, Waker};

pub type JoinResult<T> = Result<T, CommonErrors>;

pub struct JoinHandle<T: Send + 'static> {
    state: FutureState,
    for_task: TaskRef,
    registered_waker: Option<Waker>, // Waker last registered in the task, to skip re-registering the same one
    _phantom: PhantomData<T>,
}

impl<T: Send + 'static> JoinHandle<T> {
    pub(crate) fn new(task: TaskRef) -> Self {
        Self {
            state: FutureState::New,
            for_task: task,
            registered_waker: None,
            _phantom: PhantomData,
        }
    }

    fn take_return_val(&self) -> JoinResult<T> {
        let mut ret: JoinResult<T> = Err(CommonErrors::NoData);
        let ret_as_ptr = &mut ret as *mut _;
        self.for_task.get_return_val(ret_as_ptr as *mut u8);
        ret
    }
}

impl<T: Send + 'static> JoinHandle<T> {
    // req-Id: real_arc_int_op__kyron_runtime__jh_abort
    ///
    /// Aborts the task. This does `cooperative` abort, meaning that if running task does not return control to runtime, it cannot be aborted.
    /// Currently we don't support `remote` aborts.
    ///
    /// Returns
    ///     - true when the connected future was dropped in place and user can consider task as done
    ///     - false when the connected future was not YET dropped and drop will be done ASAP (ie. task is running yet)
    ///
    pub fn abort(&self) -> bool {
        self.for_task.abort()
    }
}

impl<T: Send + 'static> Future for JoinHandle<T> {
    type Output = JoinResult<T>;

    // req-Id: real_arc_int_op__kyron_runtime__jh_poll
    ///
    /// Pools a future.
    ///
    /// Returns
    ///     - T if there is a result available
    ///     - `CommonErrors::OperationAborted` when abort() was called
    ///     - `CommonErrors::Panicked` if future panicked. Currently not yet supported!
    ///
    /// The waker of the latest poll is the one woken on completion. The handle is `Unpin`, so it may be moved to and awaited
    /// in another task after it was polled.
    ///
    fn poll(self: ::core::pin::Pin<&mut Self>, cx: &mut ::core::task::Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();

        if matches!(this.state, FutureState::Finished) {
            not_recoverable_error!("Future polled after it finished!");
        }

        let waker = cx.waker();
        let is_registered = this.registered_waker.as_ref().is_some_and(|w| w.will_wake(waker));

        if !is_registered {
            // Set the waker, return value informs what has happened and takes care about proper synchronization
            if this.for_task.set_join_handle_waker(waker.clone()) {
                this.registered_waker = Some(waker.clone());
                return this.state.assign_and_propagate(FutureInternalReturn::polled());
            }

            // Task is completed or aborted, the result is available below
        }

        let res: FutureInternalReturn<JoinResult<T>> = match this.take_return_val() {
            Ok(v) => FutureInternalReturn::ready(Ok(v)),
            Err(CommonErrors::NoData) => FutureInternalReturn::polled(),
            Err(CommonErrors::OperationAborted) => FutureInternalReturn::ready(Err(CommonErrors::OperationAborted)),
            Err(e) => {
                not_recoverable_error!(with e, "There has been an error in a task that is not recoverable ({})!");
            },
        };

        this.state.assign_and_propagate(res)
    }
}

// We don't depend on any states that cannot be unpinned since we keep all inside itself
impl<T: Send + 'static> Unpin for JoinHandle<T> {}

#[cfg(test)]
#[cfg(not(loom))]
mod tests {
    use ::core::task::Context;

    use crate::{
        common::types::{box_future, ArcInternal},
        AsyncTask,
    };

    use super::*;
    use crate::testing::*;

    use kyron_testing::prelude::*;

    #[test]
    fn test_join_handler_ready_task_get_correct_result_to_handle() {
        let scheduler = create_mock_scheduler();

        {
            // Data is present after first poll of join handle
            let worker_id = create_mock_worker_id(0, 1);
            let task = ArcInternal::new(AsyncTask::new(
                box_future(test_function::<u32>()),
                &worker_id,
                scheduler.clone(),
            ));

            let handle = JoinHandle::<u32>::new(TaskRef::new(task.clone()));

            let mut poller = TestingFuturePoller::new(handle);

            let mut res = poller.poll();
            assert_eq!(res, ::core::task::Poll::Pending);

            {
                let waker = noop_waker();

                let mut cx = Context::from_waker(&waker);
                task.poll(&mut cx);
            }

            res = poller.poll();
            assert_eq!(res, ::core::task::Poll::Ready(Ok(0)));
        }

        {
            // Data is present before first poll of join handle
            let worker_id = create_mock_worker_id(0, 1);
            let task = ArcInternal::new(AsyncTask::new(
                box_future(test_function_ret::<u32>(1234)),
                &worker_id,
                scheduler.clone(),
            ));

            let handle = JoinHandle::<u32>::new(TaskRef::new(task.clone()));

            let mut poller = TestingFuturePoller::new(handle);

            {
                let waker = noop_waker();

                let mut cx = Context::from_waker(&waker);
                task.poll(&mut cx);
            }

            assert_eq!(poller.poll(), ::core::task::Poll::Ready(Ok(1234)));
        }
    }

    #[test]
    fn test_join_handler_aborted_task_produce_handle_abort_result() {
        let scheduler = create_mock_scheduler();

        {
            let worker_id = create_mock_worker_id(0, 1);
            let task = ArcInternal::new(AsyncTask::new(
                box_future(test_function_ret::<u32>(1234)),
                &worker_id,
                scheduler.clone(),
            ));

            let handle = JoinHandle::<u32>::new(TaskRef::new(task.clone()));

            let mut poller = TestingFuturePoller::new(handle);

            let mut res = poller.poll();
            assert_eq!(res, ::core::task::Poll::Pending);

            assert!(task.abort());

            res = poller.poll();
            assert_eq!(res, ::core::task::Poll::Ready(Err(CommonErrors::OperationAborted)));
        }

        {
            let worker_id = create_mock_worker_id(0, 1);
            let task = ArcInternal::new(AsyncTask::new(
                box_future(test_function::<u32>()),
                &worker_id,
                scheduler.clone(),
            ));
            let handle = JoinHandle::<u32>::new(TaskRef::new(task.clone()));
            let mut poller = TestingFuturePoller::new(handle);

            assert!(task.abort());
            assert_eq!(
                poller.poll(),
                ::core::task::Poll::Ready(Err(CommonErrors::OperationAborted))
            );
        }
    }

    #[test]
    #[should_panic]
    fn test_join_handler_panics_when_fetched_data_and_repolled() {
        let scheduler = create_mock_scheduler();

        {
            // Data is present before first poll of join handle
            let worker_id = create_mock_worker_id(0, 1);
            let task = ArcInternal::new(AsyncTask::new(
                box_future(test_function::<u32>()),
                &worker_id,
                scheduler.clone(),
            ));

            let handle = JoinHandle::<u32>::new(TaskRef::new(task.clone()));

            let mut poller = TestingFuturePoller::new(handle);

            {
                let waker = noop_waker();

                let mut cx = Context::from_waker(&waker);
                task.poll(&mut cx);
            }

            assert_eq!(poller.poll(), ::core::task::Poll::Ready(Ok(0)));

            let _ = poller.poll(); // this shall fail
        }
    }

    #[test]
    fn test_join_handler_is_waked_when_task_done() {
        let scheduler = create_mock_scheduler();

        {
            // Data is present before first poll of join handle
            let worker_id = create_mock_worker_id(0, 1);
            let task = ArcInternal::new(AsyncTask::new(
                box_future(test_function::<u32>()),
                &worker_id,
                scheduler.clone(),
            ));

            let handle = JoinHandle::<u32>::new(TaskRef::new(task.clone()));

            let mut poller = TestingFuturePoller::new(handle);

            let waker_mock = TrackableWaker::new();
            let waker = waker_mock.get_waker();
            let _ = poller.poll_with_waker(&waker);

            {
                let waker = noop_waker();
                let mut cx = Context::from_waker(&waker);
                task.poll(&mut cx); // task done
            }

            assert!(waker_mock.was_waked());
            assert_eq!(poller.poll(), ::core::task::Poll::Ready(Ok(0)));
        }
    }

    // JoinHandle is Unpin, so after a first Pending poll it can be moved into another task and awaited there.
    // The waker of the last poll must be the one woken on completion, otherwise the new owner is never woken.
    #[test]
    fn test_join_handle_wakes_waker_from_latest_poll() {
        let scheduler = create_mock_scheduler();

        let worker_id = create_mock_worker_id(0, 1);
        let task = ArcInternal::new(AsyncTask::new(
            box_future(test_function::<u32>()),
            &worker_id,
            scheduler.clone(),
        ));

        let handle = JoinHandle::<u32>::new(TaskRef::new(task.clone()));
        let mut poller = TestingFuturePoller::new(handle);

        let first_owner = TrackableWaker::new();
        let second_owner = TrackableWaker::new();

        assert_eq!(poller.poll_with_waker(&first_owner.get_waker()), Poll::Pending);
        assert_eq!(poller.poll_with_waker(&second_owner.get_waker()), Poll::Pending);

        {
            let waker = noop_waker();
            let mut cx = Context::from_waker(&waker);
            task.poll(&mut cx); // task done
        }

        assert!(!first_owner.was_waked(), "stale waker from the first poll was woken");
        assert!(second_owner.was_waked(), "waker from the latest poll was not woken");
        assert_eq!(poller.poll(), Poll::Ready(Ok(0)));
    }
}

#[cfg(test)]
#[cfg(loom)]
mod tests {
    use ::core::task::Context;

    use crate::{
        common::types::{box_future, ArcInternal},
        scheduler::workers::worker_types::{WorkerId, WorkerType},
        AsyncTask,
    };

    use super::*;
    use crate::testing::*;

    use kyron_testing::prelude::*;

    use loom::model::Builder;

    #[test]
    fn test_join_handler_mt_get_result() {
        let builder = Builder::new();

        builder.check(|| {
            let scheduler = create_mock_scheduler();

            {
                // Data is present after first poll of join handle
                let worker_id = create_mock_worker_id(0, 1);
                let task = ArcInternal::new(AsyncTask::new(
                    box_future(test_function_ret::<u32>(1234)),
                    &worker_id,
                    scheduler.clone(),
                ));

                let handle = JoinHandle::<u32>::new(TaskRef::new(task.clone()));

                let mut poller = TestingFuturePoller::new(handle);

                let handle = loom::thread::spawn(move || {
                    let waker = noop_waker();

                    let mut cx = Context::from_waker(&waker);
                    task.poll(&mut cx);
                });

                let waker_mock = TrackableWaker::new();
                let waker = waker_mock.get_waker();
                let mut was_pending = false;

                loop {
                    match poller.poll_with_waker(&waker) {
                        Poll::Ready(v) => {
                            assert_eq!(v, Ok(1234));

                            if was_pending {
                                assert!(waker_mock.was_waked());
                            }

                            break;
                        },
                        Poll::Pending => {
                            was_pending = true;
                        },
                    }
                    loom::hint::spin_loop();
                }

                let _ = handle.join();
            }
        });
    }

    #[test]
    fn test_join_handler_mt_moved_handle_wakes_latest_waker() {
        let builder = Builder::new();

        builder.check(|| {
            let scheduler = create_mock_scheduler();

            let worker_id = create_mock_worker_id(0, 1);
            let task = ArcInternal::new(AsyncTask::new(
                box_future(test_function_ret::<u32>(1234)),
                &worker_id,
                scheduler.clone(),
            ));

            let handle = JoinHandle::<u32>::new(TaskRef::new(task.clone()));
            let mut poller = TestingFuturePoller::new(handle);

            let handle = loom::thread::spawn(move || {
                let waker = noop_waker();

                let mut cx = Context::from_waker(&waker);
                task.poll(&mut cx);
            });

            let first_owner = TrackableWaker::new();
            let second_owner = TrackableWaker::new();

            if let Poll::Ready(v) = poller.poll_with_waker(&first_owner.get_waker()) {
                assert_eq!(v, Ok(1234));
                let _ = handle.join();
                return;
            }

            // Handle moved to another owner
            match poller.poll_with_waker(&second_owner.get_waker()) {
                Poll::Ready(v) => assert_eq!(v, Ok(1234)),
                Poll::Pending => {
                    // Pending means the second waker is registered, so only it may be woken on completion
                    let _ = handle.join();
                    assert!(second_owner.was_waked());
                    assert!(!first_owner.was_waked());
                    assert_eq!(poller.poll_with_waker(&second_owner.get_waker()), Poll::Ready(Ok(1234)));
                    return;
                },
            }

            let _ = handle.join();
        });
    }

    // The child returns Pending once, so its running/idle transitions interleave with the waker re-registration
    #[test]
    fn test_join_handler_mt_moved_handle_with_pending_child() {
        let builder = Builder::new();

        builder.check(|| {
            let scheduler = create_mock_scheduler();

            let worker_id = create_mock_worker_id(0, 1);
            let mut polls = 0;
            let child = ::core::future::poll_fn(move |_| {
                polls += 1;
                if polls == 1 {
                    Poll::Pending
                } else {
                    Poll::Ready(1234u32)
                }
            });
            let task = ArcInternal::new(AsyncTask::new(box_future(child), &worker_id, scheduler.clone()));

            let handle = JoinHandle::<u32>::new(TaskRef::new(task.clone()));
            let mut poller = TestingFuturePoller::new(handle);

            let handle = loom::thread::spawn(move || {
                let waker = noop_waker();

                let mut cx = Context::from_waker(&waker);
                task.poll(&mut cx); // Pending
                task.poll(&mut cx); // Ready
            });

            let first_owner = TrackableWaker::new();
            let second_owner = TrackableWaker::new();

            if let Poll::Ready(v) = poller.poll_with_waker(&first_owner.get_waker()) {
                assert_eq!(v, Ok(1234));
                let _ = handle.join();
                return;
            }

            match poller.poll_with_waker(&second_owner.get_waker()) {
                Poll::Ready(v) => assert_eq!(v, Ok(1234)),
                Poll::Pending => {
                    let _ = handle.join();
                    assert!(second_owner.was_waked());
                    assert!(!first_owner.was_waked());
                    assert_eq!(poller.poll_with_waker(&second_owner.get_waker()), Poll::Ready(Ok(1234)));
                    return;
                },
            }

            let _ = handle.join();
        });
    }

    // The handle moves back to its first owner, the latest registration must win over the one in between
    #[test]
    fn test_join_handler_mt_handle_moved_back_wakes_latest_waker() {
        let builder = Builder::new();

        builder.check(|| {
            let scheduler = create_mock_scheduler();

            let worker_id = create_mock_worker_id(0, 1);
            let task = ArcInternal::new(AsyncTask::new(
                box_future(test_function_ret::<u32>(1234)),
                &worker_id,
                scheduler.clone(),
            ));

            let handle = JoinHandle::<u32>::new(TaskRef::new(task.clone()));
            let mut poller = TestingFuturePoller::new(handle);

            let handle = loom::thread::spawn(move || {
                let waker = noop_waker();

                let mut cx = Context::from_waker(&waker);
                task.poll(&mut cx);
            });

            let first_owner = TrackableWaker::new();
            let second_owner = TrackableWaker::new();

            for waker in [first_owner.get_waker(), second_owner.get_waker()] {
                if let Poll::Ready(v) = poller.poll_with_waker(&waker) {
                    assert_eq!(v, Ok(1234));
                    let _ = handle.join();
                    return;
                }
            }

            match poller.poll_with_waker(&first_owner.get_waker()) {
                Poll::Ready(v) => assert_eq!(v, Ok(1234)),
                Poll::Pending => {
                    let _ = handle.join();
                    assert!(first_owner.was_waked());
                    assert!(!second_owner.was_waked());
                    assert_eq!(poller.poll_with_waker(&first_owner.get_waker()), Poll::Ready(Ok(1234)));
                    return;
                },
            }

            let _ = handle.join();
        });
    }

    // Abort between the polls of two owners while the child may be running
    #[test]
    fn test_join_handler_mt_moved_handle_after_abort() {
        let builder = Builder::new();

        builder.check(|| {
            let scheduler = create_mock_scheduler();

            let worker_id = create_mock_worker_id(0, 1);
            let task = ArcInternal::new(AsyncTask::new(
                box_future(test_function_ret::<u32>(1234)),
                &worker_id,
                scheduler.clone(),
            ));

            let join_handle = JoinHandle::<u32>::new(TaskRef::new(task.clone()));
            let mut poller = TestingFuturePoller::new(join_handle);

            // The poller owns the JoinHandle, abort through another reference as JoinHandle::abort does
            let task_to_abort = task.clone();

            let handle = loom::thread::spawn(move || {
                let waker = noop_waker();

                let mut cx = Context::from_waker(&waker);
                task.poll(&mut cx);
            });

            let first_owner = TrackableWaker::new();
            let second_owner = TrackableWaker::new();

            if let Poll::Ready(v) = poller.poll_with_waker(&first_owner.get_waker()) {
                assert_eq!(v, Ok(1234));
                let _ = handle.join();
                return;
            }

            let abort_res = task_to_abort.abort();

            // The task is completed or canceled by now, so the new owner gets the result without registering a waker
            let res = poller.poll_with_waker(&second_owner.get_waker());

            let _ = handle.join();

            match res {
                Poll::Ready(Ok(v)) => {
                    assert!(!abort_res);
                    assert_eq!(v, 1234);
                },
                Poll::Ready(Err(e)) => {
                    assert_eq!(e, CommonErrors::OperationAborted);
                    // An aborted task never wakes the JoinHandle
                    assert!(!first_owner.was_waked());
                },
                Poll::Pending => panic!("JoinHandle must be ready after abort"),
            }

            assert!(!second_owner.was_waked());
        });
    }

    #[test]
    fn test_join_handler_mt_abort_and_poll() {
        let builder = Builder::new();

        builder.check(|| {
            let scheduler = create_mock_scheduler();

            {
                // Data is present after first poll of join handle
                let worker_id = create_mock_worker_id(0, 1);
                let task = ArcInternal::new(AsyncTask::new(
                    box_future(test_function_ret::<u32>(1234)),
                    &worker_id,
                    scheduler.clone(),
                ));

                let join_handle = JoinHandle::<u32>::new(TaskRef::new(task.clone()));

                let handle = loom::thread::spawn(move || {
                    let waker = noop_waker();

                    let mut cx = Context::from_waker(&waker);
                    task.poll(&mut cx);
                });

                let abort_res = join_handle.abort();

                let mut poller = TestingFuturePoller::new(join_handle);

                let waker_mock = TrackableWaker::new();
                let waker = waker_mock.get_waker();

                let res = loop {
                    match poller.poll_with_waker(&waker) {
                        Poll::Ready(v) => {
                            break v;
                        },
                        Poll::Pending => {},
                    }
                    loom::hint::spin_loop();
                };

                // Since loom permutate options on thread, if abort returned true, means there must be OperationAborted, otherwise it may be Ready or aborted depending on which stage was poll
                if abort_res {
                    assert_eq!(res, Err(CommonErrors::OperationAborted));
                    assert!(!waker_mock.was_waked());
                } else {
                    match res {
                        Ok(v) => {
                            assert_eq!(v, 1234);
                            assert!(!waker_mock.was_waked());
                        },
                        Err(err) => {
                            assert_eq!(err, CommonErrors::OperationAborted);
                            assert!(!waker_mock.was_waked());
                        },
                    }
                }

                let _ = handle.join();
            }
        });
    }
}
