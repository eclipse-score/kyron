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

mod runtime_impl;

pub use runtime_impl::*;

// Re-export scheduler component for runtime configuration purposes
pub use crate::scheduler::execution_engine::*;

// Real threads: not under Miri (unsupported foreign functions) or Loom.
#[cfg(all(test, not(miri), not(loom)))]
mod api_tests;
