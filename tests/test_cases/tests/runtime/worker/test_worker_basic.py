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
from typing import Any

import pytest
from cit_properties import add_test_properties
from cit_scenario import CitScenario
from testing_utils import LogContainer


class TestRuntimeOneWorkerOneTask(CitScenario):
    @pytest.fixture(scope="class")
    def scenario_name(self) -> str:
        return "runtime.worker.basic"

    @pytest.fixture(scope="class")
    def test_config(self) -> dict[str, Any]:
        return {
            "runtime": {"workers": 1, "task_queue_size": 256},
            "test": {"tasks": ["task_1"]},
        }

    @add_test_properties(
        partially_verifies=["comp_req__kyron_runtime__async_task_exec"],
        test_type="requirements-based",
        derivation_technique="requirements-analysis",
    )
    def test_if_task_executed(self, test_config: dict[str, Any], logs_info_level: LogContainer):
        """Verify that a task spawned into the runtime is executed by an async worker."""
        task_name = test_config["test"]["tasks"][0]
        assert logs_info_level.contains_log("id", value=task_name), f"Task {task_name} was not executed"


class TestRuntimeTwoWorkersOneTask(TestRuntimeOneWorkerOneTask):
    @pytest.fixture(scope="class")
    def test_config(self) -> dict[str, Any]:
        return {
            "runtime": {"workers": 2, "task_queue_size": 256},
            "test": {"tasks": ["task_1"]},
        }


class TestRuntimeOneWorkerManyTasks(CitScenario):
    @pytest.fixture(scope="class")
    def scenario_name(self) -> str:
        return "runtime.worker.basic"

    @pytest.fixture(scope="class")
    def test_config(self) -> dict[str, Any]:
        return {
            "runtime": {"workers": 1, "task_queue_size": 256},
            "test": {"tasks": [f"task_{ndx}" for ndx in range(1, 101)]},
        }

    @add_test_properties(
        partially_verifies=["comp_req__kyron_runtime__async_task_exec"],
        test_type="requirements-based",
        derivation_technique="equivalence-classes",
    )
    def test_if_all_tasks_executed(self, test_config: dict[str, Any], logs_info_level: LogContainer):
        """Verify that all spawned tasks are executed, for different worker and task counts."""
        all_expected_set = set(test_config["test"]["tasks"])
        expected_len = len(all_expected_set)

        all_executed_set = set(result.id for result in logs_info_level)
        executed_len = len(all_executed_set)

        assert expected_len == executed_len, (
            f"Expected {expected_len} and executed {executed_len} task count should match."
        )
        assert all_expected_set == all_executed_set, "Some expected tasks did not execute."


class TestRuntimeTwoWorkersEvenTasks(TestRuntimeOneWorkerManyTasks):
    @pytest.fixture(scope="class")
    def test_config(self) -> dict[str, Any]:
        return {
            "runtime": {"workers": 2, "task_queue_size": 256},
            "test": {"tasks": [f"task_{ndx}" for ndx in range(1, 11)]},
        }


class TestRuntimeTwoWorkersOddTasks(TestRuntimeOneWorkerManyTasks):
    @pytest.fixture(scope="class")
    def test_config(self) -> dict[str, Any]:
        return {
            "runtime": {"workers": 2, "task_queue_size": 256},
            "test": {"tasks": [f"task_{ndx}" for ndx in range(1, 10)]},
        }


class TestRuntimeThreeWorkersEvenTasks(TestRuntimeOneWorkerManyTasks):
    @pytest.fixture(scope="class")
    def test_config(self) -> dict[str, Any]:
        return {
            "runtime": {"workers": 3, "task_queue_size": 256},
            "test": {"tasks": [f"task_{ndx}" for ndx in range(1, 11)]},
        }


class TestRuntimeThreeWorkersOddTasks(TestRuntimeOneWorkerManyTasks):
    @pytest.fixture(scope="class")
    def test_config(self) -> dict[str, Any]:
        return {
            "runtime": {"workers": 3, "task_queue_size": 256},
            "test": {"tasks": [f"task_{ndx}" for ndx in range(1, 10)]},
        }


class TestRuntimeYieldingTasks(CitScenario):
    @pytest.fixture(scope="class")
    def scenario_name(self) -> str:
        return "runtime.worker.yielding_tasks"

    @pytest.fixture(scope="class")
    def test_config(self) -> dict[str, Any]:
        return {
            "runtime": {"workers": 2, "task_queue_size": 256},
            "test": {"tasks": [f"task_{ndx}" for ndx in range(1, 11)], "yields": 5},
        }

    @add_test_properties(
        partially_verifies=["comp_req__kyron_runtime__async_task_exec"],
        test_type="requirements-based",
        derivation_technique="requirements-analysis",
    )
    def test_tasks_polled_until_complete(self, test_config: dict[str, Any], logs_info_level: LogContainer):
        """Verify that a task that yields is polled again until it completes, on the async worker threads."""
        yields = test_config["test"]["yields"]
        main_log = logs_info_level.find_log("id", value="main")
        assert main_log is not None, "Main thread log is missing"

        worker_thread_ids = set()
        for task_name in test_config["test"]["tasks"]:
            task_logs = logs_info_level.get_logs("id", value=task_name)
            act_steps = [log.step for log in task_logs]
            assert act_steps == list(range(yields + 1)), f"Task {task_name} did not run to completion: {act_steps}"
            worker_thread_ids |= {log.thread_id for log in task_logs}

        assert main_log.thread_id not in worker_thread_ids, "Tasks must run on worker threads, not on the main thread"
        num_workers = test_config["runtime"]["workers"]
        assert len(worker_thread_ids) <= num_workers, (
            f"Tasks ran on {len(worker_thread_ids)} threads, engine has {num_workers} workers"
        )
