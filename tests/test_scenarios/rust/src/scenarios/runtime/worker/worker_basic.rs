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
use crate::internals::execution_barrier::RuntimeJoiner;
use crate::internals::runtime_helper::Runtime;
use test_scenarios_rust::scenario::Scenario;

use kyron::futures::yield_now::yield_now;
use kyron::spawn;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tracing::info;

#[derive(Serialize, Deserialize, Debug)]
struct TestInput {
    tasks: Vec<String>,
}

impl TestInput {
    pub fn new(input: &str) -> Self {
        let v: Value = serde_json::from_str(input).expect("Failed to parse input string");
        serde_json::from_value(v["test"].clone()).expect("Failed to parse \"test\" field")
    }
}

fn checkpoint(id: &str) {
    info!(id = id);
}

async fn simple_task(name: String) {
    checkpoint(name.as_str());
}

pub struct BasicWorker;

impl Scenario for BasicWorker {
    fn name(&self) -> &str {
        "basic"
    }

    ///
    /// Spawns just logging tasks
    ///
    fn run(&self, input: &str) -> Result<(), String> {
        let logic = TestInput::new(input);
        let mut rt = Runtime::from_json(input)?.build();

        let mut joiner = RuntimeJoiner::new();
        rt.block_on(async move {
            for name in logic.tasks.as_slice() {
                joiner.add_handle(spawn(simple_task(name.to_string())));
            }

            joiner.wait_for_all().await;
        });

        Ok(())
    }
}

#[derive(Deserialize, Debug)]
struct YieldingTestInput {
    tasks: Vec<String>,
    yields: usize,
}

/// Logs one step per poll and returns `Pending` `yields` times before it completes.
async fn yielding_task(name: String, yields: usize) {
    for step in 0..yields {
        info!(id = name.as_str(), step);
        yield_now().await;
    }
    info!(id = name.as_str(), step = yields);
}

pub struct YieldingTasks;

impl Scenario for YieldingTasks {
    fn name(&self) -> &str {
        "yielding_tasks"
    }

    ///
    /// Spawns tasks that yield several times before they complete
    ///
    fn run(&self, input: &str) -> Result<(), String> {
        let v: Value = serde_json::from_str(input).expect("Failed to parse input string");
        let logic: YieldingTestInput =
            serde_json::from_value(v["test"].clone()).expect("Failed to parse \"test\" field");
        let mut rt = Runtime::from_json(input)?.build();

        // Thread that calls `block_on`, for comparison with the worker threads.
        info!(id = "main");

        let mut joiner = RuntimeJoiner::new();
        rt.block_on(async move {
            for name in logic.tasks {
                joiner.add_handle(spawn(yielding_task(name, logic.yields)));
            }

            joiner.wait_for_all().await;
        });

        Ok(())
    }
}
