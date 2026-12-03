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
from result_code import ResultCode
from testing_utils import ScenarioResult


class TestQueueOverflow(CitScenario):
    @pytest.fixture(scope="class")
    def scenario_name(self) -> str:
        return "runtime.worker.basic"

    @pytest.fixture(scope="class", params=[(2, 100), (128, 1000)])
    def test_params(self, request: pytest.FixtureRequest) -> tuple[int, int]:
        # Tuple contains queue size and number of tasks. The tasks exceed the local queue and the
        # global queue (32 tasks) together.
        return request.param

    @pytest.fixture(scope="class")
    def test_config(self, test_params: tuple[int, int]) -> dict[str, Any]:
        queue_size, num_tasks = test_params
        return {
            "runtime": {"workers": 1, "task_queue_size": queue_size},
            "test": {"tasks": [f"task_{i}" for i in range(num_tasks)]},
        }

    def capture_stderr(self) -> bool:
        return True

    def expect_command_failure(self) -> bool:
        return True

    @add_test_properties(
        partially_verifies=["comp_req__kyron_runtime__task_queue_overflow"],
        test_type="requirements-based",
        derivation_technique="requirements-analysis",
    )
    def test_queue_overflow(self, results: ScenarioResult) -> None:
        """Verify that spawning into full local and global task queues is reported with a panic."""
        # SIGKILL is raised intermittently.
        # Behavior to be clarified.
        assert results.return_code in (ResultCode.SIGABRT, ResultCode.SIGKILL)
        assert results.stderr
        assert "Cannot push to queue anymore, overflow!" in results.stderr
