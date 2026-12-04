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
use kyron_foundation::sync::foundation_atomic::FoundationAtomicU32;

/// TODO: For now no use-case for IDLE, I keep it.
const TASK_STATE_IDLE: u32 = 0b0000_0001;

/// Currently executed
const TASK_STATE_RUNNING: u32 = 0b0000_0010;

/// Task returned Ready() from poll and it's done
const TASK_STATE_COMPLETED: u32 = 0b0000_0100;

/// Task has been canceled
const TASK_STATE_CANCELED: u32 = 0b0000_1000;

/// The join handle attached waker to a task
const TASK_JOIN_HANDLE_ATTACHED: u32 = 0b0001_0000;

/// The task was already notified and waiting for processing `somewhere`
const TASK_NOTIFIED: u32 = 0b0010_0000;

/// The task was already notified into safety
const TASK_NOTIFIED_SAFETY: u32 = 0b0100_0000;

//
// Below transitions model small state machine in TaskState to assure correct behavior for callers
//

pub enum TransitionToIdle {
    Done,
    Notified,
    Aborted,
}

pub enum TransitionToRunning {
    Done,
    Aborted,
    AlreadyRunning,
}

pub enum TransitionToCompleted {
    Done,
    HadConnectedJoinHandle,
    Aborted,
}

pub enum TransitionToNotified {
    Done,
    AlreadyNotified,
    Running,
}

pub enum TransitionToSafetyNotified {
    Done,
    AlreadyNotified,
    Running,
}

pub enum TransitionToCanceled {
    Done,
    AlreadyDone,
    DoneWhileRunning,
}

///
/// Depict state of task. All states are only set from within Task itself, except `TASK_STATE_CANCELED`. This one is set by connected JoinHandle is requested by user.
///
pub(crate) struct TaskState {
    s: FoundationAtomicU32,
}

///
/// TaskState snapshot helper to not spread bitwise operations across real logic
///
#[derive(Clone, Copy)]
pub(crate) struct TaskStateSnapshot(u32);

impl TaskStateSnapshot {
    #[inline(always)]
    pub(crate) fn is_completed(&self) -> bool {
        (self.0 & TASK_STATE_COMPLETED) == TASK_STATE_COMPLETED
    }

    #[inline(always)]
    pub(crate) fn is_running(&self) -> bool {
        (self.0 & TASK_STATE_RUNNING) == TASK_STATE_RUNNING
    }

    #[inline(always)]
    pub(crate) fn is_idle(&self) -> bool {
        (self.0 & TASK_STATE_IDLE) == TASK_STATE_IDLE
    }

    #[inline(always)]
    pub(crate) fn is_canceled(&self) -> bool {
        (self.0 & TASK_STATE_CANCELED) == TASK_STATE_CANCELED
    }

    #[inline(always)]
    pub(crate) fn is_notified(&self) -> bool {
        (self.0 & (TASK_NOTIFIED | TASK_NOTIFIED_SAFETY)) != 0
    }

    #[inline(always)]
    pub(crate) fn is_safety_notified(&self) -> bool {
        (self.0 & (TASK_NOTIFIED_SAFETY)) != 0
    }

    #[inline(always)]
    pub(crate) fn has_join_handle(&self) -> bool {
        (self.0 & TASK_JOIN_HANDLE_ATTACHED) == TASK_JOIN_HANDLE_ATTACHED
    }

    #[inline(always)]
    pub(crate) fn set_join_handle(&mut self) {
        self.0 |= TASK_JOIN_HANDLE_ATTACHED;
    }

    #[inline(always)]
    pub(crate) fn unset_join_handle(&mut self) {
        self.0 &= !TASK_JOIN_HANDLE_ATTACHED;
    }

    #[inline(always)]
    pub(crate) fn set_running(&mut self) {
        let mask = TASK_STATE_RUNNING | TASK_STATE_IDLE;
        self.0 ^= mask;
    }

    #[inline(always)]
    pub(crate) fn set_idle(&mut self) {
        let mask: u32 = TASK_STATE_RUNNING | TASK_STATE_IDLE;
        self.0 ^= mask;
    }

    #[inline(always)]
    pub(crate) fn set_notified(&mut self) {
        self.0 |= TASK_NOTIFIED;
    }

    #[inline(always)]
    pub(crate) fn set_safety_notified(&mut self) {
        self.0 |= TASK_NOTIFIED_SAFETY;
    }

    #[inline(always)]
    pub(crate) fn set_canceled(&mut self) {
        self.0 |= TASK_STATE_CANCELED;
    }

    #[inline(always)]
    pub(crate) fn unset_notified(&mut self) {
        let mask = !(TASK_NOTIFIED | TASK_NOTIFIED_SAFETY);

        self.0 &= mask;
    }
}

impl TaskState {
    pub(crate) fn new() -> Self {
        Self {
            s: FoundationAtomicU32::new(TASK_STATE_IDLE),
        }
    }

    ///
    /// Return current TaskState wrapped into convenience type. This provides also memory barrier so all threads observes memory correctly
    ///
    pub(crate) fn get(&self) -> TaskStateSnapshot {
        TaskStateSnapshot(self.s.load(::core::sync::atomic::Ordering::SeqCst))
    }

    ///
    /// Returns result of transition
    ///
    pub(crate) fn transition_to_completed(&self) -> TransitionToCompleted {
        self.fetch_update_with_return(|prev| {
            assert!(prev.is_running());
            assert!(!prev.is_completed());

            if prev.is_canceled() {
                return (None, TransitionToCompleted::Aborted);
            }

            let mut res = TransitionToCompleted::Done;

            if prev.has_join_handle() {
                res = TransitionToCompleted::HadConnectedJoinHandle;
            }

            (Some(TaskStateSnapshot(TASK_STATE_COMPLETED)), res)
        })
    }

    ///
    /// Returns result of transition
    ///
    pub(crate) fn transition_to_running(&self) -> TransitionToRunning {
        self.fetch_update_with_return(|prev| {
            if prev.is_running() {
                return (None, TransitionToRunning::AlreadyRunning);
            }

            assert!(prev.is_idle());

            if prev.is_completed() {
                return (None, TransitionToRunning::Done);
            }

            if prev.is_canceled() {
                return (None, TransitionToRunning::Aborted);
            }

            let mut next = prev;

            next.unset_notified(); // we clear notification bit so we can be again notified from this moment as this weights on reschedule action
            next.set_running();

            (Some(next), TransitionToRunning::Done)
        })
    }

    ///
    /// Returns result of transition
    ///
    pub(crate) fn transition_to_idle(&self) -> TransitionToIdle {
        self.fetch_update_with_return(|prev| {
            assert!(prev.is_running()); // TODO add error handling
            assert!(!prev.is_idle()); // TODO add error handling

            let mut next = prev;

            if prev.is_canceled() {
                return (None, TransitionToIdle::Aborted);
            }

            let mut state = TransitionToIdle::Done;

            if prev.is_notified() {
                // If notified once we want to go into idle, we need to reschedule on our own since the notifier did not rescheduled it
                state = TransitionToIdle::Notified;
            }

            next.set_idle();

            (Some(next), state)
        })
    }

    pub(crate) fn transition_to_canceled(&self) -> TransitionToCanceled {
        self.fetch_update_with_return(|old: TaskStateSnapshot| {
            if old.is_completed() || old.is_canceled() {
                return (None, TransitionToCanceled::AlreadyDone);
            }

            let mut state = TransitionToCanceled::Done;

            if old.is_running() {
                state = TransitionToCanceled::DoneWhileRunning;
            }

            let mut new = old;
            new.set_canceled();
            (Some(new), state)
        })
    }

    ///
    /// Returns result of transition
    ///
    pub(crate) fn set_waker(&self) -> bool {
        self.fetch_update_with_return(|old: TaskStateSnapshot| {
            if old.is_completed() || old.is_canceled() {
                return (None, false);
            }

            let mut new = old;
            new.set_join_handle();
            (Some(new), true)
        })
    }

    ///
    /// Detaches the join handle waker so the caller gets exclusive access to it again, ie. to replace it.
    /// While the waker is attached, the task may take it on completion at any time.
    ///
    /// Returns false if the task is already completed or canceled. The waker must not be touched then.
    ///
    pub(crate) fn unset_waker(&self) -> bool {
        self.fetch_update_with_return(|old: TaskStateSnapshot| {
            if old.is_completed() || old.is_canceled() {
                return (None, false);
            }

            if !old.has_join_handle() {
                return (None, true);
            }

            let mut new = old;
            new.unset_join_handle();
            (Some(new), true)
        })
    }

    ///
    /// Return true if task was notified before, otherwise false
    ///
    pub(crate) fn set_notified(&self) -> TransitionToNotified {
        self.fetch_update_with_return(|old: TaskStateSnapshot| {
            let mut res = TransitionToNotified::Done;

            if old.is_completed() || old.is_notified() || old.is_canceled() {
                return (None, TransitionToNotified::AlreadyNotified);
            }

            if old.is_running() {
                res = TransitionToNotified::Running;
            }

            let mut new = old;
            new.set_notified();
            (Some(new), res)
        })
    }

    ///
    /// Return true if task was notified before, otherwise false
    ///
    pub(crate) fn set_safety_notified(&self) -> TransitionToSafetyNotified {
        self.fetch_update_with_return(|old: TaskStateSnapshot| {
            let mut res = TransitionToSafetyNotified::Done;

            if old.is_completed() || old.is_safety_notified() || old.is_canceled() {
                return (None, TransitionToSafetyNotified::AlreadyNotified);
            }

            if old.is_running() {
                res = TransitionToSafetyNotified::Running;
            }

            let mut new = old;
            new.set_safety_notified();
            (Some(new), res)
        })
    }

    ///
    /// Apply value from action and returns value from action
    ///
    fn fetch_update_with_return<T: FnMut(TaskStateSnapshot) -> (Option<TaskStateSnapshot>, U), U>(
        &self,
        mut f: T,
    ) -> U {
        let mut val = self.s.load(::core::sync::atomic::Ordering::Acquire);
        loop {
            let (state, ret) = f(TaskStateSnapshot(val));
            match state {
                Some(s) => {
                    let res = self.s.compare_exchange(
                        val,
                        s.0,
                        ::core::sync::atomic::Ordering::AcqRel,
                        ::core::sync::atomic::Ordering::Acquire,
                    );

                    match res {
                        Ok(_) => break ret,
                        Err(actual) => val = actual,
                    }
                },
                None => break ret,
            }
        }
    }
}
