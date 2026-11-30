# *******************************************************************************
# Copyright (c) 2026 Contributors to the Eclipse Foundation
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
"""Complexity report of the Kyron product crates.

Runs lizard on the product crates and reports every exceedance of the complexity limits of
gd_req__impl_complexity_analysis, for both ASIL B and QM. The report is informative: the
script exits with 0 unless lizard itself fails.

Usage: python3 tools/complexity/complexity_report.py --output-dir <dir>
Writes <dir>/complexity_report.md and <dir>/lizard.csv.
"""

import argparse
import csv
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

SOURCE_DIRS = ["src/kyron/src", "src/kyron-foundation/src", "src/kyron-macros/src"]


@dataclass(frozen=True)
class Limits:
    function_lines: int
    file_lines: int
    cyclomatic_complexity: int
    parameters: int


LIMITS = {
    "ASIL_B": Limits(function_lines=100, file_lines=2000, cyclomatic_complexity=10, parameters=5),
    "QM": Limits(function_lines=200, file_lines=4000, cyclomatic_complexity=20, parameters=7),
}


@dataclass(frozen=True)
class Function:
    file: str
    name: str
    line: int
    lines: int
    cyclomatic_complexity: int
    parameters: int


def run_lizard(output_csv: Path) -> list[Function]:
    result = subprocess.run(
        [sys.executable, "-m", "lizard", "-l", "rust", "--csv", *SOURCE_DIRS],
        check=True,
        capture_output=True,
        text=True,
    )
    output_csv.write_text(result.stdout)
    functions = []
    # lizard CSV columns: nloc, ccn, tokens, parameters, length, location, file, name, long name, start, end
    for row in csv.reader(result.stdout.splitlines()):
        functions.append(
            Function(
                file=row[6],
                name=row[7],
                line=int(row[9]),
                lines=int(row[4]),
                cyclomatic_complexity=int(row[1]),
                parameters=int(row[3]),
            )
        )
    return functions


def file_lengths() -> dict[str, int]:
    lengths = {}
    for directory in SOURCE_DIRS:
        for path in sorted(Path(directory).rglob("*.rs")):
            with path.open(encoding="utf-8") as source:
                lengths[str(path)] = sum(1 for _ in source)
    return lengths


def function_exceedances(function: Function, limits: Limits) -> list[str]:
    exceeded = []
    if function.lines > limits.function_lines:
        exceeded.append(f"lines {function.lines} > {limits.function_lines}")
    if function.cyclomatic_complexity > limits.cyclomatic_complexity:
        exceeded.append(f"CCN {function.cyclomatic_complexity} > {limits.cyclomatic_complexity}")
    if function.parameters > limits.parameters:
        exceeded.append(f"parameters {function.parameters} > {limits.parameters}")
    return exceeded


def render(functions: list[Function], files: dict[str, int]) -> str:
    out = [
        "# Kyron Complexity Report",
        "",
        f"Analysed {len(functions)} functions in {len(files)} files of {', '.join(SOURCE_DIRS)}.",
        "Limits from gd_req__impl_complexity_analysis. The number of public interfaces per component is not measured.",
        "",
        "| Level | Function exceedances | File exceedances |",
        "| --- | --- | --- |",
    ]
    details = []
    for level, limits in LIMITS.items():
        over_functions = [(f, function_exceedances(f, limits)) for f in functions]
        over_functions = [(f, e) for f, e in over_functions if e]
        over_files = [(name, n) for name, n in files.items() if n > limits.file_lines]
        out.append(f"| {level} | {len(over_functions)} | {len(over_files)} |")
        details += ["", f"## {level} exceedances", ""]
        if not over_functions and not over_files:
            details.append("None.")
            continue
        details += ["| Location | Function | Exceeded |", "| --- | --- | --- |"]
        for function, exceeded in sorted(over_functions, key=lambda item: (item[0].file, item[0].line)):
            details.append(f"| {function.file}:{function.line} | `{function.name}` | {', '.join(exceeded)} |")
        for name, length in over_files:
            details.append(f"| {name} | (file) | lines {length} > {limits.file_lines} |")
    return "\n".join(out + details) + "\n"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--output-dir", type=Path, required=True)
    args = parser.parse_args()
    args.output_dir.mkdir(parents=True, exist_ok=True)
    functions = run_lizard(args.output_dir / "lizard.csv")
    report = render(functions, file_lengths())
    (args.output_dir / "complexity_report.md").write_text(report)
    print(report)
    return 0


if __name__ == "__main__":
    sys.exit(main())
