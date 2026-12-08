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

use super::task::async_task::*;
use super::waker::is_task_waker;
use core::task::{RawWaker, RawWakerVTable, Waker};

fn clone_waker(data: *const ()) -> RawWaker {
    let task_header_ptr = data as *const TaskHeader;
    let task_ref = unsafe { TaskRef::from_raw(task_header_ptr) };

    let new_waker = task_ref.clone();

    ::core::mem::forget(task_ref); // We need to make sure the instance from which we clone, is forgotten since we did not consumed it, it was only bring back for a moment to clone

    let raw = TaskRef::into_raw(new_waker);
    RawWaker::new(raw as *const (), &VTABLE)
}

fn wake(data: *const ()) {
    let task_header_ptr = data as *const TaskHeader;
    let task_ref = unsafe { TaskRef::from_raw(task_header_ptr) };

    task_ref.schedule_safety();
}

fn wake_by_ref(data: *const ()) {
    let task_header_ptr = data as *const TaskHeader;
    let task_ref = unsafe { TaskRef::from_raw(task_header_ptr) };

    task_ref.schedule_safety_by_ref();

    ::core::mem::forget(task_ref); // don't touch refcount from our data since this is done by drop_waker
}

fn drop_waker(data: *const ()) {
    let task_header_ptr = data as *const TaskHeader;
    let task_ref = unsafe { TaskRef::from_raw(task_header_ptr) };

    drop(task_ref); // We get rid of instance, so ref count will be decremented
}

// Define the RawWakerVTable
static VTABLE: RawWakerVTable = RawWakerVTable::new(clone_waker, wake, wake_by_ref, drop_waker);

///
/// Turns the waker of a kyron task into a waker that schedules the task into the safety worker. The returned waker takes
/// over the reference to the task.
///
/// Returns `waker` unchanged as `Err` if it does not belong to a kyron task, ie. it comes from another executor. Only a
/// kyron task can be scheduled into the safety worker.
///
pub(crate) fn into_safety_waker(waker: Waker) -> Result<Waker, Waker> {
    let is_kyron_task = is_task_waker(&waker) || ::core::ptr::eq(waker.vtable(), &VTABLE);
    if !is_kyron_task {
        return Err(waker);
    }

    let raw_waker = RawWaker::new(waker.data(), &VTABLE);

    // Forget original as we took over the ownership, so ref count
    ::core::mem::forget(waker);

    // SAFETY: the data of a task waker and of a safety waker is a reference counted TaskHeader, as VTABLE expects
    Ok(unsafe { Waker::from_raw(raw_waker) })
}

#[cfg(test)]
#[cfg(not(loom))]
mod tests {
    use super::*;
    use crate::common::types::box_future;
    use crate::scheduler::waker::create_waker;
    use crate::testing::*;
    use std::sync::Arc;

    #[test]
    fn safety_waker_reschedules_the_task_into_the_safety_worker_once() {
        let scheduler = create_mock_scheduler();
        let task = Arc::new(AsyncTask::new(
            box_future(async {}),
            &create_mock_worker_id(0, 0),
            scheduler.clone(),
        ));
        let safety_waker = into_safety_waker(create_waker(TaskRef::new(task.clone()))).expect("kyron task waker");

        let cloned = safety_waker.clone();
        assert_eq!(cloned.data(), safety_waker.data());
        cloned.wake_by_ref();
        assert_eq!(scheduler.safety_spawn_count(), 1);
        assert_eq!(scheduler.spawn_count(), 0);

        // The task is already marked as safety notified: later wakes do not schedule it again.
        cloned.wake_by_ref();
        drop(cloned);
        safety_waker.wake();
        assert_eq!(scheduler.safety_spawn_count(), 1);
        assert_eq!(scheduler.spawn_count(), 0);
    }
}
