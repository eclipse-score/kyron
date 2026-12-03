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

use ::core::future::Future;
use ::core::pin::Pin;
use ::core::task::{Context, Poll};

// req-Id: real_arc_int_op__kyron_runtime__yield_now
// req-Id: comp_req__kyron_runtime__yield_now
///
/// The calling async task gives up for other queued tasks to run and the self is immediately put into notifid state to run.
/// User shall not assume any order of scheduling based on yield.
///
pub async fn yield_now() {
    // Yield implementation
    struct Yield {
        yielded: bool,
    }

    // Future implementation for yield.
    impl Future for Yield {
        type Output = ();

        fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
            if self.yielded {
                return Poll::Ready(());
            }

            self.yielded = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }

    Yield { yielded: false }.await;
}
