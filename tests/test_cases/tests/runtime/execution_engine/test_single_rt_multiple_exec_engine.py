# *******************************************************************************
# Copyright (c) 2025 Contributors to the Eclipse Foundation
#
# See the NOTICE file(s) distributed with this work for additional
# information regarding copyright ownership.
#
# This program and the accompanying materials are made available under the
# terms of the Apache License Version 2.0 which is available at
# https://www.apache.org/licenses/LICENSE-2.0
#
# SPDX-License-Identifier: Apache-2.0
# *******************************************************************************
from functools import cached_property
from typing import Any

import pytest
from cit_properties import add_test_properties
from cit_scenario import CitScenario
from testing_utils import LogContainer


class TestSingleRuntimeMultipleExecEngine(CitScenario):
    @pytest.fixture(scope="class")
    def scenario_name(self) -> str:
        return "runtime.execution_engine.single_rt_multiple_exec_engine"

    @cached_property
    def _tasks(self) -> list[str]:
        return [f"task_{i}" for i in range(1, 10 + 1)]

    @pytest.fixture(scope="class")
    def test_config(self) -> dict[str, Any]:
        return {
            "runtime": [
                {
                    "workers": 4,
                    "task_queue_size": 256,
                },
                {
                    "workers": 4,
                    "task_queue_size": 256,
                },
            ],
            "tasks": [
                {"engine_id": 0, "task_ids": self._tasks[:3]},
                {"engine_id": 1, "task_ids": self._tasks[3:]},
            ],
        }

    @add_test_properties(
        partially_verifies=["comp_req__kyron_runtime__multi_engine"],
        test_type="requirements-based",
        derivation_technique="requirements-analysis",
    )
    def test_all_tasks_executed(self, logs_info_level: LogContainer) -> None:
        """Verify that tasks spawned into two execution engines of one runtime are all executed."""
        task_logs = logs_info_level.get_logs("task_id", pattern="task_*")
        act_tasks = {entry.task_id for entry in task_logs}
        exp_tasks = set(self._tasks)

        tasks_diff = act_tasks.symmetric_difference(exp_tasks)
        assert not tasks_diff, f"Mismatch between tasks assigned ({exp_tasks}) and executed ({act_tasks})"

    @add_test_properties(
        partially_verifies=["comp_req__kyron_runtime__multi_engine"],
        test_type="requirements-based",
        derivation_technique="requirements-analysis",
    )
    def test_tasks_assigned_to_exec_engine(self, test_config: dict[str, Any], logs_info_level: LogContainer) -> None:
        """Verify that each task runs only on the workers of the engine it was spawned into."""
        engine_threads = []
        for tasks_data in test_config["tasks"]:
            engine_id = tasks_data["engine_id"]
            task_ids = tasks_data["task_ids"]

            engine_logs = logs_info_level.get_logs("engine_id", value=engine_id)
            task_logs = engine_logs.get_logs("task_id", pattern="task_*")
            act_tasks = {entry.task_id for entry in task_logs}
            exp_tasks = set(task_ids)

            tasks_diff = act_tasks.symmetric_difference(exp_tasks)
            assert not tasks_diff, (
                f"Mismatch between tasks assigned ({exp_tasks}) and executed ({act_tasks}) for execution engine {engine_id}"
            )

            # 'engine_id' is the value passed to the task, so only the thread IDs show where the task ran.
            threads = {entry.thread_id for entry in task_logs}
            num_workers = test_config["runtime"][engine_id]["workers"]
            assert len(threads) <= num_workers, (
                f"Tasks of execution engine {engine_id} ran on {len(threads)} threads, engine has {num_workers} workers"
            )
            engine_threads.append(threads)

        # No thread runs tasks of both execution engines.
        shared_threads = engine_threads[0] & engine_threads[1]
        assert not shared_threads, f"Execution engines share worker threads: {shared_threads}"
