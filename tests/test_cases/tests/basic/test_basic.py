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


class TestOnlyShutdown1W2Q(CitScenario):
    @pytest.fixture(scope="class")
    def scenario_name(self) -> str:
        return "basic.only_shutdown"

    @pytest.fixture(scope="class")
    def test_config(self) -> dict[str, Any]:
        return {"runtime": {"task_queue_size": 2, "workers": 1}}

    @add_test_properties(
        partially_verifies=["comp_req__kyron_runtime__async_task_exec"],
        test_type="requirements-based",
        derivation_technique="requirements-analysis",
    )
    def test_engine_start_executed(self, logs_info_level: LogContainer):
        """Verify that the main task is entered on the engine."""
        assert logs_info_level.contains_log(field="message", value="Program entered engine"), (
            "Program did not start as expected, no kyron::Runtime created"
        )

    @add_test_properties(
        partially_verifies=["comp_req__kyron_runtime__async_task_exec"],
        test_type="requirements-based",
        derivation_technique="requirements-analysis",
    )
    def test_shutdown_action_executed(self, logs_info_level: LogContainer):
        """Verify that the main task runs to completion."""
        assert logs_info_level.contains_log(field="message", value="Program execution finished"), (
            "Program did not start as expected, no kyron::Runtime created"
        )

    @add_test_properties(
        partially_verifies=["comp_req__kyron_runtime__async_task_exec"],
        test_type="requirements-based",
        derivation_technique="requirements-analysis",
    )
    def test_no_actions_executed(self, logs_info_level: LogContainer):
        """Verify that only the expected main task messages are logged."""
        expected_messages = [
            "Program entered engine",
            "Program execution finished",
        ]
        assert len(logs_info_level) == len(expected_messages), "Test case executed actions that were not expected."


class TestOnlyShutdown2W2Q(TestOnlyShutdown1W2Q):
    @pytest.fixture(scope="class")
    def test_config(self):
        return {"runtime": {"task_queue_size": 2, "workers": 2}}
